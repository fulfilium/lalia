// One person's phone: the framework's host over the program of `crates/lalia`, with the relay as its network and the
// browser's database as what it keeps.

import device from "../prosopon/device"
import plain from "../prosopon/plain"
import type { Sub } from "../wire/generated/prosopon"
import type { Handle } from "../wire/generated/viewtree"
import init, { LaliaPage } from "./lalia.js"
import mail from "./mail"

// The link that opened this page, as it stands: ours has nothing escaped. It leaves the address at once, so it does not
// stay in the history.
const opened = (): string => {
  const link = location.hash.slice(1)
  history.replaceState(null, "", location.pathname + location.search)
  return link
}

const relay = document.querySelector<HTMLMetaElement>("meta[name=relay]")?.content
if (relay === undefined) throw new Error("the page names no relay")
// A page has one line until it starts again, so what is posted and what is heard are of one connection.
let line: mail.T | undefined
const mailOf = (of: mail.Line): mail.T => (line ??= mail.of(relay, of))

const random = (): string => [...crypto.getRandomValues(new Uint8Array(32))].map(byte => byte.toString(16).padStart(2, "0")).join("")

const [kept] = await Promise.all([device.open("talk"), init({ module_or_path: new URL("./lalia_bg.wasm", import.meta.url) })])
// A link opened in this same page starts the program again.
addEventListener("hashchange", () => location.reload())
plain.mount<never, Sub<never, never, mail.Line>>({
  page: "talk",
  flags: () => JSON.stringify({ address: location.origin + location.pathname, link: opened(), fresh: { secret: random(), shared: random() }, device: kept.held }),
  make: flags => new LaliaPage(flags),
  ports: { post: (_, parcel) => {
    // `Parcel` of `crates/lalia/src/app.rs`.
    const { line, letter } = parcel as { readonly line: mail.Line; readonly letter: string }
    return mailOf(line).post(letter)
  } },
  handlers: {
    Leave: ({ href }) => location.assign(href),
    // A page that could keep nothing has nothing to forget, though the device says that it cannot forget.
    ...(kept.held.type === "Barred" ? { Forget: () => location.reload() } : {}),
  },
  device: kept,
  listen: (ask: Handle, source, send) => {
    if (source.type === "Device") return kept.listen(ask, send)
    if (source.type === "Stream")
      return mailOf(source.from).listen({
        opened: () => send({ type: "Opened", ask }),
        lost: () => send({ type: "Lost", ask }),
        arrived: (frame, id) => send({ type: "Heard", ask, frame, id, at: null, whose: "Outside" }),
      })
    return () => {}
  },
})
