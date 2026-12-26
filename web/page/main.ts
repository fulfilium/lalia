// One person's phone: the framework's host over the program of `crates/lalia`, with the relay as its network and the
// browser's database as what it keeps.

import device from "../prosopon/device"
import line from "../prosopon/line"
import plain from "../prosopon/plain"
import sources from "../prosopon/sources"
import type { Root, Sub } from "../wire/generated/prosopon"
import type { Holder, Source } from "../wire/generated/viewtree"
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
const random = (): string => [...crypto.getRandomValues(new Uint8Array(32))].map(byte => byte.toString(16).padStart(2, "0")).join("")

const [kept] = await Promise.all([device.open("talk"), init({ module_or_path: new URL("./lalia_bg.wasm", import.meta.url) })])
// A link opened in this same page starts the program again.
addEventListener("hashchange", () => location.reload())

// One reader of the mailbox, for whoever this person writes to by it.
let relayed: line.Carrier | undefined
const holders = new Map<string, sources.Holds<readonly Root[]>>()
const device_ = line.kept(kept)

// `Sub` of `crates/lalia/src/app.rs`.
type Talk = Source<readonly Root[]> & { readonly mail: mail.Mail }
plain.mount<sources.Stored | sources.Undone, Sub<never, never> | Talk, mail.Delivered>({
  page: "talk",
  flags: () => JSON.stringify({ address: location.origin + location.pathname, link: opened(), fresh: { secret: random(), shared: random() }, device: kept.held }),
  make: flags => new LaliaPage(flags),
  handlers: {
    Leave: ({ href }) => location.assign(href),
  },
  device: kept,
  listen: (ask, source, send, at) => {
    if (!("mail" in source)) return source.type === "Device" ? kept.listen(ask, send) : () => {}
    const carrier = (relayed ??= mail.of(relay, source.mail, delivered => send({ type: "Context", ...delivered })))
    const holds = (holder: Holder): sources.Holds<readonly Root[]> => {
      if (holder === "Device") return device_
      const held = holders.get(holder.Other) ?? line.of(carrier)
      holders.set(holder.Other, held)
      return held
    }
    return sources.holders(holds, plain.toast)(ask, source, send, at)
  },
})
