// One person's phone: the framework's host over the program of `crates/lalia`, with the person's end of the cable as its
// network and the browser's storage as what it keeps.

import effects from "../prosopon/effects"
import plain from "../prosopon/plain"
import type { Sub } from "../wire/generated/prosopon"
import type { Handle } from "../wire/generated/viewtree"
import type cable from "./cable"
import device from "./device"
import { code, LaliaPage } from "./lalia.js"

export namespace one {
  type Source = Sub<"End", never>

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

  export const show = (who: cable.Who, end: cable.End): void => {
    const kept = device.of(who)
    // A link opened in this same page, and a seat that another page of this person changed, start the program again.
    addEventListener("hashchange", () => location.reload())
    kept.listen({ added: () => {}, moved: () => location.reload() })
    void plain.mount<never, Source>({
      page: "talk",
      flags: () =>
        JSON.stringify({ address: location.origin + location.pathname, link: opened(), zone: -new Date().getTimezoneOffset(), ...kept.held() }),
      make: flags => new LaliaPage(flags),
      door: { plain: () => document.createElement("div"), held: link => Promise.resolve(() => picture(link)), owns: () => false },
      ports: {
        post: (path, parcel) =>
          Promise.resolve(path === "/device" ? kept.change(parcel as device.Change) : end.post(JSON.stringify(parcel)) ? effects.done(null) : { type: "Unreached" }),
      },
      listen: (ask: Handle, source, send) => {
        const arrived = (frame: string): void => send({ type: "Heard", ask, frame, at: null })
        if (source.type === "Stream" && source.path === "/device") return kept.listen({ added: arrived, moved: () => {} })
        if (source.type === "Stream")
          return end.listen({ opened: () => send({ type: "Opened", ask }), lost: () => send({ type: "Lost", ask }), arrived })
        const seen = (): void => send({ type: "Held", ask, reading: { type: "Val", v: effects.done(atTheEnd()) }, behind: null, at: null })
        addEventListener("scroll", seen, { passive: true })
        return () => removeEventListener("scroll", seen)
      },
    })
  }
}
export default one
