// What a phone needs of the relay: everything after a letter that it has, everything when that letter is gone, no letter
// that is too large, and not a word about any of it.

import assert from "node:assert/strict"
import { spawn } from "node:child_process"
import { after, test } from "node:test"

const file = new URL("./relay.mjs", import.meta.url).pathname
const start = async () => {
  const relay = spawn("node", [file, "0"], { stdio: ["ignore", "pipe", "pipe"] })
  after(() => relay.kill())
  let written = ""
  relay.stderr.on("data", chunk => (written += chunk))
  const address = await new Promise(found => relay.stdout.on("data", chunk => ((written += chunk), found(written.trim()))))
  return { address: address.replace(/\n/g, ""), written: () => written }
}

const mailbox = digit => digit.repeat(32)
const post = (relay, to, words) => fetch(relay.address + to, { method: "POST", body: new TextEncoder().encode(words) })

// The next `count` events of a mailbox, each as the name of its last letter and the letters.
const events = async (relay, from, count, headers = {}) => {
  const stop = new AbortController()
  const { body } = await fetch(relay.address + from, { signal: stop.signal, headers })
  const chunks = []
  let [ended, last] = [0, ""]
  for await (const chunk of body) {
    chunks.push(chunk)
    const text = last + Buffer.from(chunk).toString()
    ended += text.split("\n\n").length - 1
    if (ended >= count) break
    last = text.endsWith("\n\n") ? "" : text.slice(-1)
  }
  stop.abort()
  const text = Buffer.concat(chunks).toString()
  return text.split("\n\n").slice(0, count).map(event => {
    const of = field => event.split("\n").filter(line => line.startsWith(field)).map(line => line.slice(field.length))
    const [[name], letters] = [of("id: "), of("data: ")]
    return { name, letters: letters.map(letter => Buffer.from(letter, "base64").toString()) }
  })
}

test("a mailbox is read after a letter, and from its beginning when that letter is gone", async () => {
  const relay = await start()
  for (const words of ["one", "two"]) assert.equal((await post(relay, mailbox("a"), words)).status, 204)
  await post(relay, mailbox("b"), "for another")
  const [all] = await events(relay, mailbox("a"), 1)
  assert.deepEqual(all.letters, ["one", "two"])
  await post(relay, mailbox("a"), "three")
  const [news] = await events(relay, `${mailbox("a")}?after=${all.name}`, 1)
  assert.deepEqual(news.letters, ["three"])
  assert.ok(news.name > all.name)
  assert.deepEqual((await events(relay, mailbox("a"), 1, { "last-event-id": all.name }))[0], news)
  const [again] = await events(relay, `${mailbox("a")}?after=00000000-0000`, 1)
  assert.deepEqual(again.letters, ["one", "two", "three"])
})

test("a letter comes to a stream that is open", async () => {
  const relay = await start()
  await post(relay, mailbox("a"), "before")
  const heard = events(relay, mailbox("a"), 2)
  await new Promise(done => setTimeout(done, 100))
  await post(relay, mailbox("a"), "after")
  assert.deepEqual((await heard).map(({ letters }) => letters), [["before"], ["after"]])
})

test("the relay takes 256 KiB and not a byte more, and drops the oldest letters over 64 MiB", async () => {
  const relay = await start()
  assert.equal((await post(relay, mailbox("a"), "x".repeat((256 << 10) + 1))).status, 413)
  for (let n = 0; n <= 256; n++) assert.equal((await post(relay, mailbox("a"), String(n % 10).repeat(256 << 10))).status, 204)
  const [{ letters }] = await events(relay, mailbox("a"), 1)
  assert.deepEqual([letters.length, letters[0][0], letters.at(-1)[0]], [256, "1", "6"])
})

test("the relay writes its address, and no mailbox, size or letter, and it repeats nothing in a refusal", async () => {
  const relay = await start()
  const answers = [
    await post(relay, mailbox("c"), "private"),
    await post(relay, mailbox("c"), "private".repeat(40_000)),
    await post(relay, "private", "private"),
    await fetch(`${relay.address}${mailbox("c")}?after=private`),
    await fetch(relay.address + mailbox("c"), { method: "PUT", body: "private" }),
  ]
  assert.deepEqual(answers.map(({ status }) => status), [204, 413, 404, 404, 405])
  for (const answer of answers) assert.equal(await answer.text(), "")
  assert.equal(relay.written(), `${relay.address}\n`)
})
