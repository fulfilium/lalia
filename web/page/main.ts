// One person's phone: the framework's host over the program of `crates/lalia`, with the relay as its network and the
// browser's database as what it keeps.

import device from "../prosopon/device"
import effects from "../prosopon/effects"
import plain from "../prosopon/plain"
import type { Sub } from "../wire/generated/prosopon"
import writes from "../prosopon/writes"
import type { At, Handle } from "../wire/generated/viewtree"
import init, { code, LaliaPage } from "./lalia.js"
import mail from "./mail"

// How far from the end of the page, in points, the last message is still in sight.
const NEAR = 48

const atTheEnd = (): boolean => {
  const { scrollHeight, clientHeight, scrollTop } = document.documentElement
  return scrollHeight - clientHeight - scrollTop <= NEAR
}

// The link that opened this page, as it stands: ours has nothing escaped. It leaves the address at once, so it does not
// stay in the history.
const opened = (): string => {
  const link = location.hash.slice(1)
  history.replaceState(null, "", location.pathname + location.search)
  return link
}

const picture = (link: string): HTMLElement => {
  const image = Object.assign(new Image(), { alt: "A code for a camera", src: `data:image/svg+xml,${encodeURIComponent(code(link))}` })
  image.dataset["link"] = link
  return image
}

const relay = document.querySelector<HTMLMetaElement>("meta[name=relay]")?.content
if (relay === undefined) throw new Error("the page names no relay")
// One mail for each line of the program, so that what is posted and what is heard are of one connection.
const lines = new Map<string, mail.T | undefined>()
const line = (path: string): mail.T | undefined => {
  if (!lines.has(path)) lines.set(path, mail.of(relay, path))
  return lines.get(path)
}

// How `Fact::Wrote` of `crates/lalia/src/device.rs` begins, which holds what the person wrote.
const WROTE = '{"wrote":'

const random = (): string => [...crypto.getRandomValues(new Uint8Array(32))].map(byte => byte.toString(16).padStart(2, "0")).join("")

const [kept] = await Promise.all([device.open("talk"), init({ module_or_path: new URL("./lalia_bg.wasm", import.meta.url) })])
// A link opened in this same page starts the program again.
addEventListener("hashchange", () => location.reload())
plain.mount<never, Sub<"End", never>>({
  page: "talk",
  flags: () => JSON.stringify({ address: location.origin + location.pathname, link: opened(), zone: -new Date().getTimezoneOffset(), fresh: { secret: random(), shared: random() }, device: kept.held }),
  make: flags => new LaliaPage(flags),
  door: { plain: () => document.createElement("div"), held: link => Promise.resolve(() => picture(link)), owns: () => false },
  ports: { post: (path, letter) => line(path)?.post(JSON.stringify(letter)) ?? Promise.resolve({ type: "Unreached" }) },
  handlers: {
    Leave: ({ href }) => location.assign(href),
    Keep: (keep, at) => {
      kept.performs.Keep(keep, at)
      keep.things.filter(({ thing }) => atob(thing).startsWith(WROTE)).forEach(({ name }) => writes.wrote(name))
    },
  },
  device: kept,
  listen: (ask: Handle, source, send) => {
    const arrived = (frame: string): void => send({ type: "Heard", ask, frame, at: null })
    if (source.type === "Device") {
      // The first word of a source is shown at once, and what comes later may wait.
      send({ type: "Added", ask, things: [] })
      return kept.listen(ask, send)
    }
    if (source.type === "Stream")
      return line(source.path)?.listen({ opened: () => send({ type: "Opened", ask }), lost: () => send({ type: "Lost", ask }), arrived }) ?? (() => {})
    const seen = (at: At | null): void => send({ type: "Held", ask, reading: { type: "Val", v: effects.done(atTheEnd()) }, behind: null, at })
    const scrolled = (): void => seen(null)
    addEventListener("scroll", scrolled, { passive: true })
    // A page that is behind its talk shows the talk as it is once it hears of a state that holds what the person wrote.
    const unwritten = writes.hear(name => seen({ read: { device: [name] }, waiting: [], refused: [] }))
    return () => (unwritten(), removeEventListener("scroll", scrolled))
  },
})
