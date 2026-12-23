// Two people's phones side by side: this page again in a frame for each, with the cable between them here. Each frame is
// given its own secret and the other's public key.

import cable from "./cable"
import { public_key } from "./lalia.js"

declare global {
  interface Window {
    // What this page gives the frame of one person.
    given?: (who: cable.Who) => two.Given
  }
}

export namespace two {
  export type Given = { readonly flags: string; readonly end: cable.End }

  const random = (bytes: number): string => [...crypto.getRandomValues(new Uint8Array(bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("")

  const phone = (who: cable.Who, name: string, move: (who: cable.Who, reach: "Here" | "Away") => void): HTMLElement => {
    const network = Object.assign(document.createElement("input"), { type: "checkbox", checked: true })
    network.onchange = () => move(who, network.checked ? "Here" : "Away")
    const label = document.createElement("label")
    label.append(network, "Network")
    const head = document.createElement("header")
    head.append(Object.assign(document.createElement("h2"), { textContent: `${name}’s phone` }), label)
    const phone = document.createElement("section")
    phone.id = who
    phone.append(head, Object.assign(document.createElement("iframe"), { title: `${name}’s talk`, src: `?who=${who}` }))
    return phone
  }

  export const show = (root: HTMLElement): void => {
    const [ada, bo, nonce] = [random(32), random(32), random(16)]
    const flags = (secret: string, them: string): string =>
      JSON.stringify({ nonce, secret, them: public_key(them), zone: -new Date().getTimezoneOffset() })
    const own = { ada: flags(ada, bo), bo: flags(bo, ada) }
    const { end, move } = cable.make()
    window.given = who => ({ flags: own[who], end: end(who) })
    root.className = "two"
    root.append(phone("ada", "Ada", move), phone("bo", "Bo", move))
  }
}
export default two
