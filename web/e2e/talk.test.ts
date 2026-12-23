// The whole way of a talk between two people, each in a browser of their own, over the relay: an invite, the answer, a
// message each way, one of them without a network, the relay emptied, and both back. It is played with a mouse and a
// keyboard at a phone's width, and pictured there and wide.

import assert from "node:assert/strict"
import { spawn } from "node:child_process"
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs"
import { after } from "node:test"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { launch, type Page } from "./cdp"
import { PHONE, SHOTS, serveSite, suite } from "./harness"

const of = (name: string): string => {
  const value = process.env[name]
  if (value === undefined) throw new Error(`${name} is not set: run scripts/web.sh`)
  return value
}

// The relay on a free port, which can be stopped, and started again on the same port with nothing in it.
type Relay = { readonly address: string; readonly stop: () => Promise<void> }
const relayOn = async (port: string): Promise<Relay> => {
  const relay = spawn("node", [of("LALIA_RELAY"), port], { stdio: ["ignore", "pipe", "inherit"] })
  const address = await new Promise<string>(found => relay.stdout?.on("data", line => found(line.toString().trim())))
  const ended = new Promise<void>(done => relay.on("exit", () => done()))
  return { address, stop: () => (relay.kill(), ended) }
}
let relay = await relayOn("0")
after(() => relay.stop())
const { address: RELAY } = relay
const start = async (): Promise<void> => void (relay = await relayOn(new URL(RELAY).port))

// The page as it is built, but for the relay's port.
const site = mkdtempSync(join(tmpdir(), "lalia-site-"))
cpSync(of("LALIA_SITE"), site, { recursive: true })
const index = readFileSync(join(site, "index.html"), "utf8")
const here = index.replace("http://127.0.0.1:8789/", RELAY)
assert.notEqual(here, index)
writeFileSync(join(site, "index.html"), here)
const address = await serveSite(site)

const { page: ada, tab, scene } = await suite("talk", PHONE)
const bos = await launch()
after(() => bos.close())
const bo = bos.page
await bo.viewport(...PHONE)

const act = (who: Page, words: string): Promise<void> => who.clickText("button", words)
const says = (who: Page, words: string): Promise<void> => who.waitFor(`document.body.innerText.includes(${JSON.stringify(words)})`)
const quiet = (who: Page, words: string): Promise<void> => who.waitFor(`!document.body.innerText.includes(${JSON.stringify(words)})`)
const type = async (who: Page, selector: string, words: string): Promise<void> => {
  await who.click(selector)
  for (const letter of words) await who.press(letter)
}
const box = "textarea"
const send = ".write button"
const write = async (who: Page, words: string): Promise<void> => {
  await type(who, box, words)
  await who.click(send)
}
// The messages as a person reads them: who wrote each, the words, and whether it says that it arrived.
const talk = `[...document.querySelectorAll(".talk > li")].map((li) =>
  li.className + ": " + li.querySelector(".words").textContent + (li.querySelector(".facts").textContent.endsWith("arrived") ? " (arrived)" : ""))`
const reads = (who: Page, lines: readonly string[]): Promise<void> =>
  who.waitFor(`JSON.stringify(${talk}) === ${JSON.stringify(JSON.stringify(lines))}`).catch(async () => assert.deepEqual(await who.evaluate(talk), lines))
const picture = async (name: string, who: Page): Promise<void> => {
  await who.scrollSettled()
  await who.screenshot(join(SHOTS, `${name}.png`))
}

const AWAY = "No connection."
const FIRST = "Say the first word."
const NOBODY = "Write with one other person."
const OFFLINE = { offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1 }

// A person's camera reads the code on the other's screen, and opens the link that it is.
const link = async (who: Page): Promise<string> => {
  await who.waitFor(`document.querySelector(".code img")?.complete`)
  return who.evaluate(`document.querySelector("[data-link]").dataset.link`)
}
const opens = async (who: Page, code: string): Promise<void> => {
  await who.navigate("about:blank")
  await who.navigate(code, `location.href === ${JSON.stringify(address)}`)
}

// Each scene starts on two new phones.
const anew = async (): Promise<void> => {
  for (const who of [ada, bo]) {
    await who.navigate(address)
    await who.evaluate("localStorage.clear()")
    await who.reload()
    await says(who, NOBODY)
  }
}
// Two people in one room.
const meet = async (): Promise<void> => {
  await anew()
  await act(ada, "Invite someone")
  await opens(bo, await link(ada))
  await says(bo, "One more step")
  await opens(ada, await link(bo))
  await act(ada, "Yes, open the talk")
  await says(ada, FIRST)
  await says(bo, FIRST)
}

scene("two people write to each other, one goes away, the relay is emptied, and both come back", async () => {
  await anew()
  await picture("nobody-yet", ada)
  await act(ada, "Invite someone")
  const invite = await link(ada)
  await picture("inviting", ada)
  const wires = [await ada.wire(), await bo.wire()]
  await opens(bo, invite)
  await says(bo, "One more step")
  const answer = await link(bo)
  await picture("answering", bo)
  await opens(ada, answer)
  await says(ada, "Did you just point your camera")
  await picture("pointed", ada)
  await act(ada, "Yes, open the talk")
  await says(ada, FIRST)
  await says(bo, FIRST)
  await picture("nothing-said", ada)

  await ada.click(send)
  await ada.waitFor(`document.activeElement === document.querySelector("${box}")`)
  await reads(ada, [])

  await write(ada, "Good night")
  await reads(bo, ["theirs: Good night"])
  await reads(ada, ["mine: Good night (arrived)"])
  assert.deepEqual(await ada.evaluate(`[document.activeElement.value, document.activeElement.tagName]`), ["", "TEXTAREA"])
  await write(bo, "Sleep well")
  await reads(ada, ["mine: Good night (arrived)", "theirs: Sleep well"])
  await reads(bo, ["theirs: Good night", "mine: Sleep well (arrived)"])
  await picture("arrived", ada)

  await bo.network(OFFLINE)
  await write(ada, "Are you awake")
  await write(bo, "I wrote this offline")
  await says(bo, AWAY)
  await reads(ada, ["mine: Good night (arrived)", "theirs: Sleep well", "mine: Are you awake"])
  await reads(bo, ["theirs: Good night", "mine: Sleep well (arrived)", "mine: I wrote this offline"])
  await picture("on-its-way", ada)
  await picture("no-network", bo)

  // Ada's message was on the relay alone, and the relay loses it.
  await relay.stop()
  await start()
  await bo.network(null)
  await quiet(bo, AWAY)
  const adas = ["mine: Good night (arrived)", "theirs: Sleep well", "mine: Are you awake (arrived)", "theirs: I wrote this offline"]
  const both = ["theirs: Good night", "mine: Sleep well (arrived)", "theirs: Are you awake", "mine: I wrote this offline (arrived)"]
  await reads(ada, adas)
  // Ada's message belongs before the one that bo wrote after it and still sees, so it waits for his press.
  await says(bo, "1 new message is not in view.")
  await reads(bo, both.filter(line => line !== "theirs: Are you awake"))
  await picture("further-up-waits", bo)
  await act(bo, "Show")
  await reads(bo, both)
  await picture("both-back", bo)
  assert.equal(await ada.evaluate("document.title"), "Talk")
  // No address that a server saw holds a part of either link.
  const asked = wires.flatMap(wire => wire().map(({ url }) => url))
  assert.ok(asked.length > 10)
  const secrets = [invite, answer].flatMap(code => new URL(code).hash.split(".").slice(1))
  for (const secret of secrets) assert.ok(!asked.some(url => url.includes(secret)))

  // Each phone kept the talk and its marks.
  for (const [who, lines] of [[ada, adas], [bo, both]] as const) {
    await who.reload()
    await reads(who, lines)
  }
  await ada.viewport(1280, 800)
  await picture("wide", ada)
  await ada.viewport(...PHONE)
})

scene("what is written while the other phone is shut stands there when it opens", async () => {
  await meet()
  await bo.navigate("about:blank")
  const lines = ["One", "Two", "Three"]
  for (const line of lines) await write(ada, line)
  await bo.navigate(address)
  await reads(bo, lines.map(line => `theirs: ${line}`))
  await reads(ada, lines.map(line => `mine: ${line} (arrived)`))
})

scene("the relay is not reached, a press looks for it, and what cannot be opened is left out", async () => {
  await meet()
  const wire = await bo.wire()
  await write(bo, "Good night")
  await reads(ada, ["theirs: Good night"])
  await reads(bo, ["mine: Good night (arrived)"])
  await relay.stop()
  await says(ada, AWAY)
  await picture("relay-away", ada)
  const release = await ada.holdRequests([RELAY])
  await act(ada, "Try now")
  await says(ada, "Trying…")
  await picture("trying", ada)
  await release()
  await says(ada, AWAY)
  await start()
  await act(ada, "Try now")
  await quiet(ada, AWAY)
  await quiet(ada, "Trying…")

  // The mailbox that bo's letters go to.
  const mailbox = wire().find(({ url, status }) => status === 204 && url.length === 33)?.url
  assert.ok(mailbox !== undefined)
  await fetch(new URL(mailbox, RELAY), { method: "POST", body: "nobody sealed this" })
  await says(ada, "Something arrived that could not be opened")
  await reads(ada, ["theirs: Good night"])
  await picture("not-opened", ada)
  await act(ada, "All right")
  await quiet(ada, "could not be opened")
  await ada.reload()
  await reads(ada, ["theirs: Good night"])
  await write(bo, "And good morning")
  await reads(ada, ["theirs: Good night", "theirs: And good morning"])
  await quiet(ada, "could not be opened")

  await ada.type(box, "a".repeat(10_001))
  await ada.click(send)
  await says(ada, "This is too long for one message.")
  assert.equal(await ada.evaluate(`document.querySelector("${box}").value.length`), 10_001)
  await picture("too-long", ada)
})

scene("a first meeting waits for the network, and says so", async () => {
  await anew()
  await ada.network(OFFLINE)
  await act(ada, "Invite someone")
  await says(ada, "The talk opens when it is back.")
  const invite = await link(ada)
  await picture("inviting-away", ada)
  await opens(bo, invite)
  await act(bo, "They are somewhere else")
  const numbers = await bo.evaluate<string>(`document.querySelector(".numbers").textContent`)
  await act(ada, "They are somewhere else")
  await type(ada, "input", numbers)
  await says(ada, "Nothing has arrived from their phone yet.")
  await ada.network(null)
  await says(ada, FIRST)
  await says(bo, "Has the talk opened on their phone?")
})

scene("a message that arrives moves nothing for a reader further up, and one press goes to it", async () => {
  await meet()
  const lines = Array.from({ length: 14 }, (_, n) => `Line ${n + 1}`)
  for (const line of lines) await write(bo, line)
  await reads(ada, lines.map(line => `theirs: ${line}`))
  const below = "(document.documentElement.scrollHeight - innerHeight - scrollY)"
  // A reader at the end is kept at the end.
  await ada.waitFor(`scrollY > 0 && ${below} < 2`)
  await ada.wheel(-300)
  await ada.waitFor(`${below} > 200`)
  await ada.scrollSettled()
  const top = await ada.evaluate<number>("scrollY")
  await write(bo, "One more")
  await reads(ada, [...lines, "One more"].map(line => `theirs: ${line}`))
  assert.equal(await ada.evaluate("scrollY"), top)
  await says(ada, "1 new message is not in view.")
  await picture("further-up", ada)
  await act(ada, "Show")
  await ada.waitFor(`${below} < 60`)
  await quiet(ada, "not in view")
})

scene("two people who are not in one room read numbers, and a second phone is not let in", async () => {
  await anew()
  await act(ada, "Invite someone")
  const invite = await link(ada)
  await opens(bo, invite)
  await act(bo, "They are somewhere else")
  await says(bo, "read these numbers")
  await picture("by-voice", bo)
  const numbers = await bo.evaluate<string>(`document.querySelector(".numbers").textContent`)
  await act(ada, "They are somewhere else")
  const wrong = numbers.slice(0, -1) + ((Number(numbers.at(-1)) + 1) % 10)
  await type(ada, "input", wrong)
  await says(ada, "These are not the numbers")
  await picture("wrong-numbers", ada)
  await ada.press("Backspace")
  await ada.press(numbers.at(-1) ?? "")
  await says(ada, FIRST)
  await says(bo, "Has the talk opened on their phone?")
  await picture("asked", bo)
  await act(bo, "Yes, it has opened")
  await says(bo, FIRST)
  await write(bo, "It is me")
  await reads(ada, ["theirs: It is me"])

  // Bo leaves, and opens the same invite again: that is another phone to both programs.
  await act(bo, "Leave this talk")
  await says(bo, "The other person keeps everything")
  await picture("leaving", bo)
  await act(bo, "Leave")
  await says(bo, NOBODY)
  await opens(bo, invite)
  await says(bo, "This invite was already used")
  await picture("invite-used", bo)
  // A link that is no link of ours, with a sign that a browser cannot read as an escape.
  await act(bo, "Go on")
  await says(bo, NOBODY)
  await opens(bo, `${address}#invite.%`)
  await says(bo, "This link is not whole")
  await says(ada, "Another phone has opened this invite.")
  await picture("another-phone", ada)
  await act(ada, "What now?")
  await says(ada, "To write to them again, invite them again.")
  await reads(ada, ["theirs: It is me"])
})

scene("two pages of one person hold one talk", async () => {
  await meet()
  const beside = await tab()
  await beside.navigate(address)
  await says(beside, FIRST)
  await bo.network(OFFLINE)
  await write(ada, "From one page")
  await reads(beside, ["mine: From one page"])
  await act(ada, "Leave this talk")
  await act(ada, "Leave")
  await says(beside, NOBODY)
  await bo.network(null)
})
