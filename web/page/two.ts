// Two people's phones side by side: this page again in a frame for each, with the cable between them here. A phone's
// camera is a button here: it opens the link that the code on the other phone holds.

import cable from "./cable"

declare global {
  interface Window {
    // One person's end of the cable, for their frame.
    given?: (who: cable.Who) => cable.End
  }
}

export namespace two {
  const NAMES = { ada: "Ada", bo: "Bo" } as const satisfies Record<cable.Who, string>

  export const show = (root: HTMLElement): void => {
    const { end, move } = cable.make()
    window.given = end
    const frames = { ada: document.createElement("iframe"), bo: document.createElement("iframe") }
    const phone = (who: cable.Who, other: cable.Who): HTMLElement => {
      const network = Object.assign(document.createElement("input"), { type: "checkbox", checked: true })
      network.onchange = () => move(who, network.checked ? "Here" : "Away")
      const label = document.createElement("label")
      label.append(network, "Network")
      const camera = Object.assign(document.createElement("button"), { textContent: "Camera", title: `Point the camera at ${NAMES[other]}’s phone` })
      camera.onclick = () => {
        const link = frames[other].contentDocument?.querySelector<HTMLElement>("[data-link]")?.dataset["link"]
        if (link !== undefined) frames[who].src = `?who=${who}${new URL(link).hash}`
      }
      const head = document.createElement("header")
      head.append(Object.assign(document.createElement("h2"), { textContent: `${NAMES[who]}’s phone` }), camera, label)
      const phone = document.createElement("section")
      phone.id = who
      phone.append(head, Object.assign(frames[who], { title: `${NAMES[who]}’s talk`, src: `?who=${who}` }))
      return phone
    }
    root.className = "two"
    root.append(phone("ada", "bo"), phone("bo", "ada"))
  }
}
export default two
