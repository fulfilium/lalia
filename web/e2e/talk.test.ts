// The whole way of a talk between two people whose phones stand side by side: a message each way, one of them without a
// network, and both back. It is played with a mouse and a keyboard at a phone's width, and pictured there and wide.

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

const box = "textarea"
const send = ".write button"
const write = async (who: Who, words: string): Promise<void> => {
  await tap(who, box)
  for (const letter of words) await page.press(letter)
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

scene("two people write to each other, one goes away, and both come back", async () => {
  await page.navigate(address)
  await says("ada", "Say the first word.")
  await says("bo", "Say the first word.")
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
  await says("bo", "A message arrived further up.")
  await reads("bo", bos.filter(line => line !== "theirs: Are you awake"))
  await picture("further-up-waits", "bo")
  await tap("bo", ".late button")
  await reads("bo", bos)
  assert.equal(await page.evaluate(`${inside("bo")}.body.innerText.includes("${AWAY}")`), false)
  await picture("both-back", "bo")
  assert.equal(await page.evaluate("document.title"), "Talk")

  await page.viewport(1280, 800)
  await picture("wide", "ada")
  await page.viewport(...PHONE)
})

scene("a message that arrives moves nothing for a reader further up", async () => {
  await page.navigate(`${address}?again`)
  await says("bo", "Say the first word.")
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
  await picture("further-up", "ada")
})
