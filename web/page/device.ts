// What this device keeps of a person's talk, in the browser's own storage: each print and each reported name under its
// own key, so that two pages of one person add to it and neither overwrites the other. The seat stands beside them, and so
// does the name of the last letter whose prints are kept.

import effects from "../prosopon/effects"
import type { Answer } from "../wire/generated/viewtree"

export namespace device {
  // `Change` of `crates/lalia/src/app.rs`.
  export type Change =
    | { readonly type: "Keep"; readonly prints: readonly (readonly [string, string])[]; readonly reached: readonly string[]; readonly read: string | null }
    | { readonly type: "Sit"; readonly seat: unknown }
    | { readonly type: "Empty" }
  export type Ear = { readonly added: (store: string) => void; readonly moved: () => void }

  const [SEAT, READ, PRINT, REACHED] = ["talk.seat", "talk.read", "talk.print.", "talk.reached."] as const

  const random = (): string => [...crypto.getRandomValues(new Uint8Array(32))].map(byte => byte.toString(16).padStart(2, "0")).join("")
  const fresh = (): unknown => ({ secret: random(), shared: random() })
  const under = (prefix: string): string[] => Object.keys(localStorage).filter(key => key.startsWith(prefix))

  const write = (change: Change): unknown => {
    switch (change.type) {
      case "Keep":
        change.prints.forEach(([name, text]) => localStorage.setItem(PRINT + name, text))
        change.reached.forEach(name => localStorage.setItem(REACHED + name, ""))
        // The last of the three: a page that closes in between hears that letter again.
        if (change.read !== null) localStorage.setItem(READ, change.read)
        return null
      case "Sit":
        localStorage.setItem(SEAT, JSON.stringify(change.seat))
        return null
      case "Empty":
        // The seat goes last: another page of this person starts again when it does.
        ;[...under(PRINT), ...under(REACHED), READ, SEAT].forEach(key => localStorage.removeItem(key))
        return fresh()
    }
  }

  export const held = (): { readonly fresh: unknown; readonly seat: unknown; readonly store: unknown } => ({
    fresh: fresh(),
    seat: JSON.parse(localStorage.getItem(SEAT) ?? "null"),
    store: { prints: under(PRINT).map(key => localStorage.getItem(key) ?? ""), reached: under(REACHED).map(key => key.slice(REACHED.length)) },
  })

  export const read = (): string | null => localStorage.getItem(READ)

  // The browser refuses when its storage is full or forbidden, and its words may hold what was written.
  export const change = (some: Change): Answer => {
    try {
      return effects.done(write(some))
    } catch {
      return { type: "Refused", status: 507, words: "not kept" }
    }
  }

  export const listen = (ear: Ear): (() => void) => {
    const heard = ({ key, newValue }: StorageEvent): void => {
      if (key === SEAT || key === null) return ear.moved()
      if (newValue === null) return
      if (key.startsWith(PRINT)) ear.added(JSON.stringify({ prints: [newValue], reached: [] }))
      if (key.startsWith(REACHED)) ear.added(JSON.stringify({ prints: [], reached: [key.slice(REACHED.length)] }))
    }
    addEventListener("storage", heard)
    return () => removeEventListener("storage", heard)
  }
}
export default device
