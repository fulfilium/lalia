// One person's talk: the framework's host over the program of `crates/lalia`, with the person's end of the cable as its
// network.

import effects from "../prosopon/effects"
import plain from "../prosopon/plain"
import type { Sub } from "../wire/generated/prosopon"
import type { Handle } from "../wire/generated/viewtree"
import { TalkPage } from "./lalia.js"
import type two from "./two"

export namespace one {
  type Source = Sub<"End", never>

  // How far from the end of the page, in points, the last message is still in sight.
  const NEAR = 48

  const atTheEnd = (): boolean => {
    const { scrollHeight, clientHeight, scrollTop } = document.documentElement
    return scrollHeight - clientHeight - scrollTop <= NEAR
  }

  export const show = ({ flags, end }: two.Given): void =>
    void plain.mount<never, Source>({
      page: "talk",
      flags: () => flags,
      make: flags => new TalkPage(flags),
      ports: { post: (_, letter) => Promise.resolve(end.post(JSON.stringify(letter)) ? effects.done(null) : { type: "Unreached" }) },
      listen: (ask: Handle, source, send) => {
        if (source.type === "Stream")
          return end.listen({
            opened: () => send({ type: "Opened", ask }),
            lost: () => send({ type: "Lost", ask }),
            arrived: frame => send({ type: "Heard", ask, frame, at: null }),
          })
        const seen = (): void => send({ type: "Held", ask, reading: { type: "Val", v: effects.done(atTheEnd()) }, behind: null, at: null })
        addEventListener("scroll", seen, { passive: true })
        return () => removeEventListener("scroll", seen)
      },
    })
}
export default one
