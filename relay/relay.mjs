// The relay: a list of sealed letters, each in a mailbox, from which it may drop anything at any time. It knows no key and
// no person. `node relay.mjs [<port>]` serves it on this machine alone and prints its address. It logs nothing else.
//
//   POST /<mailbox>                 appends the body to the mailbox
//   GET  /<mailbox>?after=<letter>  streams what the mailbox holds after that letter, and then each letter as it comes
//
// An event of the stream is one letter's name and, on the lines after it, the letters up to that one in base64. A name that
// the relay does not hold is of a letter that it dropped, so all that is left came later, and the stream starts with that.
// The name of a later letter sorts after it, so a phone that kept many names knows the last.
//
// A copy must keep that it logs and repeats nothing of what it is sent, that every size has a limit, that names sort, and that
// an unknown name starts at the beginning. It may change the limits, where letters are held, and the form of an event. A relay that others
// can reach needs a limit for each sender too: here anyone can push the letters of others out.

import { randomUUID } from "node:crypto"
import { createServer } from "node:http"

const LETTER = 256 << 10 // bytes of one letter
const ALL = 64 << 20 // bytes of all letters, and of what a reader may leave unread before it has to come back
const KEPT = 14 * 24 * 60 * 60 * 1000 // how long a letter is kept, in ms

const letters = [] // { mailbox, name, at, bytes }, the oldest first
const readers = new Map() // the open streams of each mailbox
let held = 0
let named = 0 // the instant in the last name, in ms

const drop = () => {
  while (letters.length > 0 && (held > ALL || letters[0].at < Date.now() - KEPT)) held -= letters.shift().bytes.length
}
const event = some => `id: ${some.at(-1).name}\ndata: ${some.at(-1).name}\n${some.map(({ bytes }) => `data: ${bytes.toString("base64")}\n`).join("")}\n`

const append = (mailbox, bytes) => {
  named = Math.max(named + 1, Date.now())
  const letter = { mailbox, name: `${named}-${randomUUID()}`, at: Date.now(), bytes }
  letters.push(letter)
  held += bytes.length
  drop()
  for (const reader of readers.get(mailbox) ?? []) {
    if (reader.writableLength > ALL) reader.destroy()
    else reader.write(event([letter]))
  }
}

const read = (mailbox, after, response) => {
  drop()
  response.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-store" }).flushHeaders()
  const all = letters.filter(letter => letter.mailbox === mailbox)
  const news = all.slice(all.findIndex(({ name }) => name === after) + 1)
  if (news.length > 0) response.write(event(news))
  const open = readers.get(mailbox) ?? new Set()
  readers.set(mailbox, open.add(response))
  response.on("close", () => open.delete(response) && open.size === 0 && readers.delete(mailbox))
}

// The body, or nothing when it is larger than a letter.
const body = async request => {
  const chunks = []
  let size = 0
  for await (const chunk of request) if ((size += chunk.length) <= LETTER) chunks.push(chunk)
  return size <= LETTER ? Buffer.concat(chunks) : undefined
}

const answer = async (request, response) => {
  // A letter says nothing to a page that does not know its key, so any page may ask.
  response.setHeader("access-control-allow-origin", "*")
  const { mailbox, after } = /^\/(?<mailbox>[0-9a-f]{32})(?:\?after=(?<after>[0-9a-f-]*))?$/.exec(request.url)?.groups ?? {}
  if (mailbox === undefined) return void response.writeHead(404).end()
  if (request.method === "GET") return read(mailbox, request.headers["last-event-id"] ?? after, response)
  if (request.method !== "POST") return void response.writeHead(405).end()
  const bytes = await body(request)
  if (bytes === undefined) return void response.writeHead(413).end()
  append(mailbox, bytes)
  response.writeHead(204).end()
}

createServer((request, response) => {
  // The sender went away in the middle of a letter: there is nobody to answer.
  answer(request, response).catch(() => response.destroy())
}).listen(Number(process.argv[2] ?? 8789), "127.0.0.1", function () {
  console.log(`http://127.0.0.1:${this.address().port}/`)
})
