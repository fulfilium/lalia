// The whole way of a talk between two people, each in a browser of their own, over the relay: an invite, the answer, a
// message each way, one of them without a network, the relay emptied, and both back. It is played with a mouse and a
// keyboard at a phone's width, and pictured there and wide.

import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs"
import { after } from "node:test"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { launch, type Page } from "../harness/cdp"
import { PHONE, SHOTS, serveSite, served, suite } from "../harness/harness"

const of = (name: string): string => {
  const value = process.env[name]
  if (value === undefined) throw new Error(`${name} is not set: run scripts/web.sh`)
  return value
}

// The relay on a free port, which can be stopped, and started again on the same port with nothing in it.
const relayOn = (port: string) => served("node", [of("LALIA_RELAY"), port])
let relay = await relayOn("0")
after(() => relay.stop())
const { address: RELAY } = relay
const start = async (): Promise<void> => void (relay = await relayOn(new URL(RELAY).port))

// The script's own copy of the page, which names the relay by its port here.
const site = of("LALIA_SITE")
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
// One press, the moment the button is there. `click` of the harness presses again until the page takes it, which would hide
// a press that was dropped.
const pressAtOnce = async (who: Page, words: string): Promise<void> => {
  const button = `[...document.querySelectorAll("button")].find(it => it.textContent.trim() === ${JSON.stringify(words)})`
  await who.waitFor(`${button} !== undefined`)
  const at = await who.evaluate<[number, number]>(`(({ x, y, width, height }) => [x + width / 2, y + height / 2])(${button}.getBoundingClientRect())`)
  await who.drag([at], "Mouse")
}
const says = (who: Page, words: string): Promise<void> => who.waitFor(`document.body.innerText.includes(${JSON.stringify(words)})`)
const quiet = (who: Page, words: string): Promise<void> => who.waitFor(`!document.body.innerText.includes(${JSON.stringify(words)})`)
const type = async (who: Page, selector: string, words: string): Promise<void> => {
  await who.click(selector)
  for (const letter of words) await who.press(letter)
}
const box = "textarea"
const send = ".prosopon-write button"
const write = async (who: Page, words: string): Promise<void> => {
  await type(who, box, words)
  await who.click(send)
}
// The messages as a person reads them: who wrote each, and the words.
const talk = `[...document.querySelectorAll(".prosopon-said .prosopon-message")].map(it =>
  (it.classList.contains("prosopon-mine") ? "mine: " : "theirs: ") + it.querySelector(".prosopon-bubble").textContent)`
// Waits until the page's `expression` is `value`, and says both where it never is.
const shows = (who: Page, expression: string, value: unknown): Promise<void> =>
  who.waitFor(`JSON.stringify(${expression}) === ${JSON.stringify(JSON.stringify(value))}`).catch(async () => assert.deepEqual(await who.evaluate(expression), value))
const reads = (who: Page, lines: readonly string[]): Promise<void> => shows(who, talk, lines)
// What stands under each of this person's own messages: "Arrived", under the last one that got there, or nothing.
const under = `[...document.querySelectorAll(".prosopon-said .prosopon-message.prosopon-mine")].map(it => it.querySelector(".prosopon-under").textContent)`
const stands = (who: Page, words: readonly string[]): Promise<void> => shows(who, under, words)
// All that this person wrote has arrived, which the talk says once, under the last message.
const arrived = (who: Page): Promise<void> => who.waitFor(`${under}.at(-1) === "Arrived" && ${under}.slice(0, -1).every(it => it === "")`)
const picture = async (name: string, who: Page): Promise<void> => {
  const still = "document.getAnimations().every(it => it.playState === 'finished')"
  await who.scrollSettled()
  await who.waitFor(still)
  await who.screenshot(join(SHOTS, `${name}.png`))
  await who.colorScheme("dark")
  await who.waitFor(still)
  await who.screenshot(join(SHOTS, `${name}-dark.png`))
  await who.colorScheme("light")
}

// What this page keeps is told to it again. An empty write ends after those that were asked for before it, and what it told
// is drawn in the next frames.
const keptAll = (who: Page): Promise<unknown> =>
  who.evaluate(`new Promise((done, failed) => {
    const opening = indexedDB.open("kept lalia")
    opening.onerror = failed
    opening.onsuccess = () => {
      const tx = opening.result.transaction(["things"], "readwrite")
      tx.objectStore("things").count()
      tx.oncomplete = () => (opening.result.close(), setTimeout(done, 300))
    }
  })`)

// The line of the library that tells of messages out of view.
const line = (words: string): string => `document.querySelector(".prosopon-standing span")?.textContent === ${JSON.stringify(words)}`
const NO_LINE = `document.querySelector(".prosopon-standing") === null`
const AWAY = "No connection."
const FIRST = "Say the first word."
const NOBODY = "Write with one other person."
const OFFLINE = { offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1 }

const CAMERA = mkdtempSync(join(tmpdir(), "lalia-camera-"))
// A person's camera reads the code on the other's screen, and opens the link that it is.
const link = async (who: Page): Promise<string> => {
  await who.waitFor(`document.querySelector(".prosopon-camera-code svg") !== null`)
  const seen = join(CAMERA, "seen.png")
  await who.screenshot(seen)
  return execFileSync("zbarimg", ["--raw", "-q", "-Sdisable", "-Sqrcode.enable", seen], { encoding: "utf8" }).trim()
}
const opens = async (who: Page, code: string): Promise<void> => {
  await who.navigate("about:blank")
  await who.navigate(code, `location.href === ${JSON.stringify(address)}`)
}

// Each scene starts on two new phones.
const anew = async (): Promise<void> => {
  for (const who of [ada, bo]) {
    await who.navigate("about:blank")
    await who.forget(new URL(address).origin)
    await who.navigate(address)
    await says(who, NOBODY)
  }
}
// Two people in one room, on two new phones.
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

  await write(ada, "Good night")
  await reads(bo, ["theirs: Good night"])
  await reads(ada, ["mine: Good night"])
  await arrived(ada)
  assert.deepEqual(await ada.evaluate(`[document.activeElement.value, document.activeElement.tagName]`), ["", "TEXTAREA"])
  await write(bo, "Sleep well")
  await reads(ada, ["mine: Good night", "theirs: Sleep well"])
  await arrived(ada)
  await reads(bo, ["theirs: Good night", "mine: Sleep well"])
  await arrived(bo)
  await picture("arrived", ada)

  await bo.network(OFFLINE)
  await write(ada, "Are you awake")
  await write(bo, "I wrote this offline")
  await says(bo, AWAY)
  await reads(ada, ["mine: Good night", "theirs: Sleep well", "mine: Are you awake"])
  await stands(ada, ["Arrived", ""])
  await reads(bo, ["theirs: Good night", "mine: Sleep well", "mine: I wrote this offline"])
  await stands(bo, ["Arrived", ""])
  await picture("on-its-way", ada)
  await picture("no-network", bo)

  // Ada's message was on the relay alone, and the relay loses it.
  await relay.stop()
  await start()
  await bo.network(null)
  await quiet(bo, AWAY)
  const adas = ["mine: Good night", "theirs: Sleep well", "mine: Are you awake", "theirs: I wrote this offline"]
  const both = ["theirs: Good night", "mine: Sleep well", "theirs: Are you awake", "mine: I wrote this offline"]
  await reads(ada, adas)
  // Ada's message belongs before the one that bo wrote after it, so it waits for a press. Where it comes in one letter with
  // the word that bo's arrived, it answers him and does not wait. Which it is depends on whose line opens first.
  await bo.waitFor(`${line("1 new")} || JSON.stringify(${talk}) === ${JSON.stringify(JSON.stringify(both))}`)
  if (await bo.evaluate(line("1 new"))) await act(bo, "Show")
  await reads(bo, both)
  await arrived(bo)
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
    await arrived(who)
  }
  await ada.viewport(1280, 800)
  await picture("wide", ada)
  await ada.viewport(...PHONE)

  // The link of an answer is for the phone that sent the invite, and no other.
  await anew()
  await opens(bo, answer)
  await says(bo, "This code is for the phone that sent the invite")
  await picture("not-mine", bo)
})

scene("one answer is never heard of again, and the talk heals", async () => {
  await meet()
  // Bo's answer to what Ada writes is taken from him and reaches nobody, and nobody says so. His phone waits a while for
  // word of it, and then goes on without.
  await bo.holdRequests([RELAY])
  await write(ada, "Are you there")
  await reads(bo, ["theirs: Are you there"])
  await bo.untilHeld(1)
  await bo.resumeRequests()
  await stands(ada, [""])
  await picture("answer-lost", ada)
  await write(bo, "Yes")
  await arrived(ada)
  await reads(ada, ["mine: Are you there", "theirs: Yes"])
})

scene("\"Send\" takes the next message while the last one is on its way, and each arrives once", async () => {
  await meet()
  await bo.navigate("about:blank")
  const release = await ada.holdRequests([RELAY])
  const lines = ["One", "Two", "Three"]
  await write(ada, "One")
  await write(ada, "Two")
  await reads(ada, ["mine: One", "mine: Two"])
  await ada.untilHeld(1)
  await stands(ada, ["", ""])
  await picture("two-on-their-way", ada)
  await release()
  await write(ada, "Three")
  await bo.navigate(address)
  await reads(bo, lines.map(words => `theirs: ${words}`))
  await reads(ada, lines.map(words => `mine: ${words}`))
  await arrived(ada)
})

scene("the relay will not take a message, the foot of the talk says so, and \"Try now\" sends it", async () => {
  await meet()
  await write(ada, "Good morning")
  await arrived(ada)
  // The relay takes this one, and nobody is there to hear it.
  await bo.navigate("about:blank")
  // A letter leaves once the device has signed it, so the scene sees it leave before it stops the relay.
  const sent = await ada.holdRequests([RELAY])
  await write(ada, "Are you there")
  await ada.untilHeld(1)
  await sent()
  await stands(ada, ["Arrived", ""])
  await quiet(ada, "Not sent.")
  await ada.refuseRequests([RELAY], "the relay will not take it")
  await write(ada, "Good night")
  await says(ada, "Not sent.")
  await reads(ada, ["mine: Good morning", "mine: Are you there", "mine: Good night"])
  await stands(ada, ["Arrived", "", ""])
  await quiet(ada, AWAY)
  await picture("refused", ada)
  // What bo writes is still heard.
  await bo.navigate(address)
  await reads(bo, ["theirs: Good morning", "theirs: Are you there"])
  await write(bo, "Good morning to you")
  await reads(ada, ["mine: Good morning", "mine: Are you there", "mine: Good night", "theirs: Good morning to you"])
  await says(ada, "Not sent.")
  await picture("refused-and-heard", ada)
  // Longer than the page waits before it tries again by itself. All that time the line stands still.
  const still = await ada.evaluate<string[]>(`new Promise(done => {
    const seen = new Set()
    const look = () => seen.add(document.querySelector(".prosopon-pinned").textContent)
    const timer = setInterval(look, 20)
    setTimeout(() => (clearInterval(timer), done([...seen])), 7000)
  })`)
  assert.deepEqual(still, ["Not sent.Try now"])
  await ada.resumeRequests()
  await act(ada, "Try now")
  await quiet(ada, "Not sent.")
  // "Good night" is older than bo's last line, which bo has in view, so it waits for a press.
  await bo.waitFor(line("1 new"))
  await act(bo, "Show")
  await bo.waitFor(`${talk}.includes("theirs: Good night")`)
  await arrived(ada)

  // A letter of bo's that comes while a refused one is tried again takes nothing back: the relay has not answered yet.
  await ada.refuseRequests([RELAY], "the relay will not take it")
  await write(ada, "Sleep well")
  await says(ada, "Not sent.")
  const release = await ada.holdRequests([RELAY])
  await ada.untilHeld(1)
  await write(bo, "You too")
  await ada.waitFor(`${talk}.includes("theirs: You too")`)
  assert.equal(await ada.evaluate(`document.querySelector(".prosopon-pinned").textContent`), "Not sent.Try now")
  await release()
  await quiet(ada, "Not sent.")
  // It belongs above what bo wrote last, so his page may hold it back. His program says that it has it.
  await arrived(ada)
})

scene("the relay is not reached, a press looks for it, and what cannot be opened is left out", async () => {
  await meet()
  const wire = await bo.wire()
  await write(bo, "Good night")
  await reads(ada, ["theirs: Good night"])
  await reads(bo, ["mine: Good night"])
  await arrived(bo)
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
  const lines = Array.from({ length: 24 }, (_, n) => `Line ${n + 1}`)
  for (const words of lines) await write(bo, words)
  await reads(ada, lines.map(words => `theirs: ${words}`))
  const below = "(document.documentElement.scrollHeight - innerHeight - scrollY)"
  // A reader at the end is kept at the end.
  await ada.waitFor(`scrollY > 0 && ${below} < 2`)
  await ada.wheel(-300)
  await ada.waitFor(`${below} > 200`)
  await ada.scrollSettled()
  const top = await ada.evaluate<number>("scrollY")
  await write(bo, "One more")
  await reads(ada, [...lines, "One more"].map(words => `theirs: ${words}`))
  assert.equal(await ada.evaluate("scrollY"), top)
  // The library's own line. Its words also stand where a screen reader hears them, and stay there.
  await ada.waitFor(line("1 new"))
  await picture("further-up", ada)
  await act(ada, "Show")
  await ada.waitFor(`${below} < 60`)
  await ada.waitFor(NO_LINE)
})

scene("a message from a phone whose clock is slow waits for a press, and writing shows it", async () => {
  await meet()
  await ada.evaluate("{ const now = Date.now; Date.now = () => now() - 3_600_000 }")
  const waits = line("1 new")
  await write(ada, "Are you there")
  await reads(bo, ["theirs: Are you there"])
  await write(bo, "Good night")
  const [first, mine] = ["theirs: Are you there", "mine: Good night"]
  await reads(bo, [first, mine])
  await write(ada, "Sleep well")
  await bo.waitFor(waits)
  await reads(bo, [first, mine])
  await picture("late-waits", bo)
  // Only the messages wait. What stands under them is of now: that the connection is gone, and what I write.
  await bo.network(OFFLINE)
  await says(bo, AWAY)
  assert.ok(await bo.evaluate(waits))
  await picture("late-waits-away", bo)
  await bo.network(null)
  await quiet(bo, AWAY)
  assert.ok(await bo.evaluate(waits))
  await reads(bo, [first, mine])
  await act(bo, "Show")
  await bo.waitFor(`!(${waits})`)
  await reads(bo, [first, "theirs: Sleep well", mine])

  // Also when it is the first that comes after the page was opened again, and the device keeps it.
  await bo.reload()
  await reads(bo, [first, "theirs: Sleep well", mine])
  await write(ada, "Until tomorrow")
  await bo.waitFor(waits)
  await keptAll(bo)
  assert.ok(await bo.evaluate(waits))
  await write(bo, "Yes")
  await reads(bo, [first, "theirs: Sleep well", "theirs: Until tomorrow", mine, "mine: Yes"])
  await arrived(bo)
  await bo.waitFor(`!(${waits})`)
  await picture("late-shown", bo)
})

scene("two people who are not in one room read numbers, and a second phone is not let in", async () => {
  await anew()
  await ada.reload()
  await pressAtOnce(ada, "Invite someone")
  const invite = await link(ada)
  await opens(bo, invite)
  await act(bo, "They are somewhere else")
  await says(bo, "read these numbers")
  await picture("by-voice", bo)
  const numbers = await bo.evaluate<string>(`document.querySelector(".numbers").textContent`)
  await act(ada, "They are somewhere else")
  await picture("inviting-far", ada)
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
  // An invite of somebody else does not take the place of the talk.
  await opens(ada, invite.replace(/invite\.(.)/, (_, digit: string) => `invite.${digit === "0" ? 1 : 0}`))
  await says(ada, "There is room for one talk here")
  await picture("busy", ada)
  await act(ada, "Back to the talk")
  await reads(ada, ["theirs: It is me"])
})

scene("a talk that the phone will not let go of stays, and one that it never kept is left all the same", async () => {
  await meet()
  const wire = await bo.wire()
  await write(ada, "Good night")
  await reads(ada, ["mine: Good night"])
  await write(bo, "Sleep well")
  await reads(ada, ["mine: Good night", "theirs: Sleep well"])
  // A letter that cannot be opened, which the person has said that they know of.
  const mailbox = wire().find(({ url, status }) => status === 204 && url.length === 33)?.url
  assert.ok(mailbox !== undefined)
  await fetch(new URL(mailbox, RELAY), { method: "POST", body: "nobody sealed this" })
  await says(ada, "Something arrived that could not be opened")
  await act(ada, "All right")
  await ada.evaluate(`IDBObjectStore.prototype.clear = () => { throw new DOMException("no", "UnknownError") }`)
  await act(ada, "Leave this talk")
  await act(ada, "Leave")
  await says(ada, "Not removed: this phone did not let go of it.")
  await reads(ada, ["mine: Good night", "theirs: Sleep well"])
  await picture("leave-refused", ada)
  // The stream that opens again reads on, and what the person has put away stays away.
  await write(bo, "Still here")
  await reads(ada, ["mine: Good night", "theirs: Sleep well", "theirs: Still here"])
  await quiet(ada, "could not be opened")

  // It is all still there, and a page that starts again can forget it.
  await ada.reload()
  await reads(ada, ["mine: Good night", "theirs: Sleep well", "theirs: Still here"])
  await act(ada, "Leave this talk")
  await act(ada, "Leave")
  await says(ada, NOBODY)

  // A window that lets the page keep nothing has nothing to let go of. Ada's page stays open, so the two meet by numbers.
  const open = await ada.beforeEveryDocument(`indexedDB.open = () => { throw new DOMException("no", "SecurityError") }`)
  await anew()
  await act(ada, "Invite someone")
  await opens(bo, await link(ada))
  await act(bo, "They are somewhere else")
  const numbers = await bo.evaluate<string>(`document.querySelector(".numbers").textContent`)
  await act(ada, "They are somewhere else")
  await type(ada, "input", numbers)
  await says(ada, "This browser does not keep what you do here.")
  await act(ada, "Leave this talk")
  await picture("leaving-barred", ada)
  await act(ada, "Leave")
  await says(ada, NOBODY)
  await quiet(ada, "Not removed")
  await open()
})

scene("a browser that stops keeping things says that, and not that there is no room", async () => {
  await meet()
  await write(ada, "Good night")
  await arrived(ada)
  await ada.evaluate(`IDBObjectStore.prototype.put = () => { throw new DOMException("no", "UnknownError") }`)
  await write(ada, "Sleep well")
  await says(ada, "This browser does not keep what you do here.")
  await quiet(ada, "Free some space")
  await arrived(ada)
  await picture("stopped-keeping", ada)
  await ada.network(OFFLINE)
  await says(ada, "Keep this page open until then.")
  await picture("stopped-keeping-away", ada)
  await ada.network(null)
})

scene("two pages of one person hold one talk", async () => {
  await meet()
  const beside = await tab()
  await beside.navigate(address)
  await says(beside, FIRST)
  await bo.network(OFFLINE)
  await write(ada, "From one page")
  await reads(beside, ["mine: From one page"])
  await picture("second-tab", beside)
  await act(ada, "Leave this talk")
  await act(ada, "Leave")
  await says(beside, NOBODY)
  await bo.network(null)
})

scene("a phone with no room says that it keeps nothing, and shows the message all the same", async () => {
  // Set before the first write, because the browser remembers for a while how much room it counted.
  const { origin } = new URL(address)
  await ada.quota(origin, 2_000_000)
  await meet()
  // Something else fills the room, down to the last kilobyte.
  await ada.evaluate(`new Promise((done, failed) => {
    const opening = indexedDB.open("something else")
    opening.onupgradeneeded = () => opening.result.createObjectStore("all", { autoIncrement: true })
    opening.onerror = failed
    opening.onsuccess = () => {
      const fill = size => {
        if (size < 1000) return (opening.result.close(), done(null))
        const tx = opening.result.transaction("all", "readwrite")
        const bytes = new Uint8Array(size)
        for (let from = 0; from < size; from += 65536) crypto.getRandomValues(bytes.subarray(from, from + 65536))
        tx.objectStore("all").put(bytes)
        tx.oncomplete = () => fill(size)
        tx.onabort = () => fill(size / 2)
      }
      fill(500_000)
    }
  })`)
  await write(ada, "Good night")
  // The words also stand where a screen reader hears them, and stay there.
  const unkept = `document.querySelector(".prosopon-pinned").textContent.includes("This phone could not keep that. Free some space")`
  await ada.waitFor(unkept)
  await reads(bo, ["theirs: Good night"])
  await reads(ada, ["mine: Good night"])
  await arrived(ada)
  await picture("no-room", ada)

  // Once there is room, the next message is kept with everything before it, and nothing says otherwise any more.
  await ada.evaluate(`new Promise((done, failed) => {
    const forgetting = indexedDB.deleteDatabase("something else")
    forgetting.onsuccess = done
    forgetting.onblocked = forgetting.onerror = failed
  })`)
  await ada.quota(origin, null)
  await ada.network(OFFLINE)
  await write(ada, "Sleep well")
  await says(ada, "What you write is kept here")
  await ada.waitFor(`!${unkept}`)
  await picture("room-again", ada)
  await ada.network(null)
  await ada.navigate(address)
  await reads(ada, ["mine: Good night", "mine: Sleep well"])
  await arrived(ada)
})
