// One person's phone: the framework's host over the program of `crates/lalia`, with the relay as its network and the
// browser's database as what it keeps.

import device from "../prosopon/device"
import line from "../prosopon/line"
import plain from "../prosopon/plain"
import seed from "../prosopon/seed"
import sources from "../prosopon/sources"
import type { Given, Sub } from "../wire/generated/prosopon"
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

// Read and taken out of the address first: a browser that cannot sign never starts the program.
const link = opened()

const relay = document.querySelector<HTMLMetaElement>("meta[name=relay]")?.content
if (relay === undefined) throw new Error("the page names no relay")

// A key that an earlier version of this page kept is not moved, so the set it is kept in has a new name.
const [kept] = await Promise.all([device.open("lalia"), init({ module_or_path: new URL("./lalia_bg.wasm", import.meta.url) })])
// A link opened in this same page starts the program again.
addEventListener("hashchange", () => location.reload())

// `Sub` of `crates/lalia/src/app.rs`.
type Talk = Source<readonly Given[]> & { readonly mail: mail.Mail }

// The page of a person whose device signs what they write.
const run = (signer: device.Signer): void => {
  // One reader of the mailbox for each holder that a talk of this page writes to.
  const holders = new Map<string, sources.Holds<readonly Given[]>>()
  const device_ = line.signed(kept, signer)
  plain.mount<sources.Stored | sources.Undone, Sub<never, never> | Talk, mail.Delivered>({
    page: "talk",
    flags: () => JSON.stringify({ address: location.origin + location.pathname, link, key: signer.key, fresh: { shared: seed.drawn(), shown: seed.drawn() }, device: kept.held, run: seed.drawn() }),
    make: flags => new LaliaPage(flags),
    handlers: {
      Leave: ({ href }) => location.assign(href),
    },
    device: kept,
    listen: (ask, source, send, at) => {
      if (!("mail" in source)) return source.type === "Device" ? kept.listen(ask, send) : () => {}
      const holds = (holder: Holder): sources.Holds<readonly Given[]> => {
        if (holder === "Device") return device_
        const held = holders.get(holder.Other) ?? line.of(mail.of(relay, source.mail, delivered => send({ type: "Context", ...delivered })), signer)
        holders.set(holder.Other, held)
        return held
      }
      return sources.holders(holds, plain.toast)(ask, source, send, at)
    },
  })
}

const signer = await kept.signer()
if (signer.type === "Cannot") plain.instead(signer.words)
else run(signer)
