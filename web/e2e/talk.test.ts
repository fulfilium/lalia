// The whole way of a talk between two people whose phones stand side by side: an invite, the answer, a message each way,
// one of them without a network, and both back. It is played with a mouse and a keyboard at a phone's width, and pictured there and wide.

import assert from "node:assert/strict"
import { join } from "node:path"
import { PHONE, SHOTS, serveSite, suite } from "./harness"

type Who = "ada" | "bo"

const site = process.env["LALIA_SITE"]
if (site === undefined) throw new Error("LALIA_SITE names no built page: run scripts/scene.sh")
const address = await serveSite(site)
const { page, scene } = await suite("talk", PHONE)

// A press in a frame: the harness aims at the page's own elements only, so the point is found here.
const press = async (finder: string, frame: string | null): Promise<void> => {
  const at = await page.evaluate<[number, number]>(`(async () => {
    const frame = ${frame};
    frame?.scrollIntoView({ behavior: "instant", inline: "start" });
    const found = ${finder};
    if (frame === null) found.scrollIntoView({ behavior: "instant", inline: "nearest" });
    await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn)));
    const [outer, inner] = [frame?.getBoundingClientRect() ?? { x: 0, y: 0 }, found.getBoundingClientRect()];
    return [outer.x + inner.x + inner.width / 2, outer.y + inner.y + inner.height / 2];
  })()`)
  await page.pointer("Down", at, "Mouse")
  await page.pointer("Up", at, "Mouse")
}
const frame = (who: Who): string => `document.querySelector("#${who} iframe")`
const inside = (who: Who): string => `${frame(who)}.contentDocument`
const tap = (who: Who, selector: string): Promise<void> => press(`${inside(who)}.querySelector(${JSON.stringify(selector)})`, frame(who))
const network = (who: Who): Promise<void> => press(`document.querySelector("#${who} input")`, null)
const camera = (who: Who): Promise<void> => press(`document.querySelector("#${who} header button")`, null)
const code = (who: Who): Promise<void> => page.waitFor(`${inside(who)}?.querySelector(".code img")?.complete`)
const act = (who: Who, words: string): Promise<void> =>
  press(`[...${inside(who)}.querySelectorAll("button")].find((button) => button.textContent === ${JSON.stringify(words)})`, frame(who))
const type = async (who: Who, selector: string, words: string): Promise<void> => {
  await tap(who, selector)
  for (const letter of words) await page.press(letter)
}

const box = "textarea"
const send = ".write button"
const write = async (who: Who, words: string): Promise<void> => {
  await type(who, box, words)
  await tap(who, send)
}
// The messages as a person reads them: who wrote each, the words, and whether it says that it arrived.
const talk = (who: Who): Promise<string[]> =>
  page.evaluate(`[...${inside(who)}.querySelectorAll(".talk > li")].map((li) =>
    li.className + ": " + li.querySelector(".words").textContent + (li.querySelector(".facts").textContent.endsWith("arrived") ? " (arrived)" : ""))`)
const reads = async (who: Who, lines: readonly string[]): Promise<void> => {
  const want = JSON.stringify(lines)
  await page.waitFor(`(async () => JSON.stringify([...${inside(who)}?.querySelectorAll(".talk > li") ?? []].map((li) =>
    li.className + ": " + li.querySelector(".words").textContent + (li.querySelector(".facts").textContent.endsWith("arrived") ? " (arrived)" : ""))) === ${JSON.stringify(want)})()`)
    .catch(async () => assert.deepEqual(await talk(who), lines))
}
const says = (who: Who, words: string): Promise<void> => page.waitFor(`${inside(who)}?.body.innerText.includes(${JSON.stringify(words)})`)
const picture = async (name: string, who: Who): Promise<void> => {
  await page.evaluate(`${frame(who)}.scrollIntoView({ behavior: "instant", inline: "start" })`)
  await page.scrollSettled()
  await page.screenshot(join(SHOTS, `${name}.png`))
}

const AWAY = "No connection."

const FIRST = "Say the first word."

// Two people in one room: each one's camera reads the other's phone.
const meet = async (): Promise<void> => {
  await says("ada", "Write with one other person.")
  await act("ada", "Invite someone")
  await code("ada")
  await camera("bo")
  await says("bo", "One more step")
  await code("bo")
  await camera("ada")
  await says("ada", "Did you just point your camera")
  await act("ada", "Yes, open the talk")
  await says("ada", FIRST)
  await says("bo", FIRST)
}

// Each scene starts on two new phones.
const start = async (): Promise<void> => {
  await page.navigate(address)
  await page.evaluate("localStorage.clear()")
  await page.navigate(`${address}?new`)
  await page.navigate(address)
}

scene("two people write to each other, one goes away, and both come back", async () => {
  await start()
  await says("ada", "Write with one other person.")
  await picture("nobody-yet", "ada")
  await act("ada", "Invite someone")
  await code("ada")
  await picture("inviting", "ada")
  await camera("bo")
  await says("bo", "One more step")
  await code("bo")
  await picture("answering", "bo")
  await camera("ada")
  await says("ada", "Did you just point your camera")
  await picture("pointed", "ada")
  await act("ada", "Yes, open the talk")
  await says("ada", FIRST)
  await says("bo", FIRST)
  await picture("nothing-said", "ada")

  await tap("ada", send)
  await page.waitFor(`${inside("ada")}.activeElement === ${inside("ada")}.querySelector("${box}")`)
  await reads("ada", [])
  await picture("sent-nothing", "ada")

  await write("ada", "Good night")
  await reads("bo", ["theirs: Good night"])
  await reads("ada", ["mine: Good night (arrived)"])
  assert.deepEqual(await page.evaluate(`[${inside("ada")}.activeElement.value, ${inside("ada")}.activeElement.tagName]`), ["", "TEXTAREA"])
  await write("bo", "Sleep well")
  await reads("ada", ["mine: Good night (arrived)", "theirs: Sleep well"])
  await reads("bo", ["theirs: Good night", "mine: Sleep well (arrived)"])
  await picture("arrived", "ada")

  await network("bo")
  await says("bo", AWAY)
  await write("ada", "Are you awake")
  await write("bo", "I wrote this offline")
  await reads("ada", ["mine: Good night (arrived)", "theirs: Sleep well", "mine: Are you awake"])
  await reads("bo", ["theirs: Good night", "mine: Sleep well (arrived)", "mine: I wrote this offline"])
  await picture("on-its-way", "ada")
  await picture("no-network", "bo")

  await network("bo")
  const adas = ["mine: Good night (arrived)", "theirs: Sleep well", "mine: Are you awake (arrived)", "theirs: I wrote this offline"]
  const bos = ["theirs: Good night", "mine: Sleep well (arrived)", "theirs: Are you awake", "mine: I wrote this offline (arrived)"]
  await reads("ada", adas)
  // Ada's message belongs before the one that bo wrote after it and still sees, so it waits for his press.
  await says("bo", "1 new message is not in view.")
  await reads("bo", bos.filter(line => line !== "theirs: Are you awake"))
  await picture("further-up-waits", "bo")
  await tap("bo", ".line button")
  await reads("bo", bos)
  assert.equal(await page.evaluate(`${inside("bo")}.body.innerText.includes("${AWAY}")`), false)
  await picture("both-back", "bo")
  assert.equal(await page.evaluate("document.title"), "Talk")

  // Each phone kept the talk and its marks.
  await page.navigate(`${address}?new`)
  await reads("ada", adas)
  await reads("bo", bos)

  await page.viewport(1280, 800)
  await picture("wide", "ada")
  await page.viewport(...PHONE)
})

scene("a message that arrives moves nothing for a reader further up, and one press goes to it", async () => {
  await start()
  await meet()
  const lines = Array.from({ length: 14 }, (_, n) => `Line ${n + 1}`)
  for (const line of lines) await write("bo", line)
  await reads("ada", lines.map(line => `theirs: ${line}`))
  const scroll = `${inside("ada")}.scrollingElement`
  // A reader at the end is kept at the end.
  await page.waitFor(`${scroll}.scrollTop > 0 && ${scroll}.scrollHeight - ${scroll}.clientHeight - ${scroll}.scrollTop < 2`)
  await page.evaluate(`void ${frame("ada")}.scrollIntoView({ behavior: "instant", inline: "start" })`)
  await page.wheel(-300)
  await page.waitFor(`${scroll}.scrollHeight - ${scroll}.clientHeight - ${scroll}.scrollTop > 200`)
  await page.waitFor(`(async () => { const at = ${scroll}.scrollTop; await new Promise((r) => setTimeout(r, 150)); return at === ${scroll}.scrollTop })()`)
  const top = await page.evaluate<number>(`${scroll}.scrollTop`)
  await write("bo", "One more")
  await reads("ada", [...lines, "One more"].map(line => `theirs: ${line}`))
  assert.equal(await page.evaluate(`${scroll}.scrollTop`), top)
  await says("ada", "1 new message is not in view.")
  await picture("further-up", "ada")
  await act("ada", "Show")
  await page.waitFor(`${scroll}.scrollHeight - ${scroll}.clientHeight - ${scroll}.scrollTop < 60`)
  await page.waitFor(`!${inside("ada")}.body.innerText.includes("not in view")`)
})

scene("two people who are not in one room read numbers, and a second phone is not let in", async () => {
  await start()
  await says("ada", "Write with one other person.")
  await act("ada", "Invite someone")
  await code("ada")
  const invite = await page.evaluate<string>(`${inside("ada")}.querySelector("[data-link]").dataset.link`)
  await camera("bo")
  await says("bo", "One more step")
  await act("bo", "They are somewhere else")
  await says("bo", "read these numbers")
  await picture("by-voice", "bo")
  const numbers = await page.evaluate<string>(`${inside("bo")}.querySelector(".numbers").textContent`)
  await act("ada", "They are somewhere else")
  const wrong = numbers.slice(0, -1) + ((Number(numbers.at(-1)) + 1) % 10)
  await type("ada", "input", wrong)
  await says("ada", "These are not the numbers")
  await picture("wrong-numbers", "ada")
  await page.press("Backspace")
  await page.press(numbers.at(-1) ?? "")
  await says("ada", FIRST)
  await says("bo", "Has the talk opened on their phone?")
  await picture("asked", "bo")
  await act("bo", "Yes, it has opened")
  await says("bo", FIRST)
  await write("bo", "It is me")
  await reads("ada", ["theirs: It is me"])

  // Bo leaves, and opens the same invite again: that is another phone to both programs.
  await act("bo", "Leave this talk")
  await says("bo", "The other person keeps everything")
  await picture("leaving", "bo")
  await act("bo", "Leave")
  await says("bo", "Write with one other person.")
  await page.evaluate(`void (${frame("bo")}.src = "?who=bo" + new URL(${JSON.stringify(invite)}).hash)`)
  await says("bo", "This invite was already used")
  await picture("invite-used", "bo")
  // A link that is no link of ours, with a sign that a browser cannot read as an escape.
  await act("bo", "Go on")
  await says("bo", "Write with one other person.")
  await page.evaluate(`void (${frame("bo")}.src = "?who=bo#invite.%")`)
  await says("bo", "This link is not whole")
  await says("ada", "Another phone has opened this invite.")
  await picture("another-phone", "ada")
  await act("ada", "What now?")
  await says("ada", "To write to them again, invite them again.")
  await reads("ada", ["theirs: It is me"])
})

scene("two pages of one person hold one talk", async () => {
  await start()
  await meet()
  await page.evaluate(`document.body.append(Object.assign(document.createElement("iframe"), { id: "beside", src: "?who=ada" }))`)
  const beside = `document.querySelector("#beside").contentDocument`
  await page.waitFor(`${beside}?.body?.innerText.includes(${JSON.stringify(FIRST)})`)
  await network("bo")
  await write("ada", "From one page")
  await page.waitFor(`${beside}.querySelector(".talk > li .words")?.textContent === "From one page"`)
  await act("ada", "Leave this talk")
  await act("ada", "Leave")
  await page.waitFor(`${beside}?.body?.innerText.includes("Write with one other person.")`)
})
