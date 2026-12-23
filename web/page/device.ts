// What this device keeps of a person's talk, in the browser's own storage: each print and each reported name under its
// own key, so that two pages of one person add to it and neither overwrites the other. The seat stands beside them.

import effects from "../prosopon/effects"
import type { Answer } from "../wire/generated/viewtree"

export namespace device {
  // `Change` of `crates/lalia/src/app.rs`.
  export type Change =
    | { readonly type: "Keep"; readonly prints: readonly (readonly [string, string])[]; readonly reached: readonly string[] }
    | { readonly type: "Sit"; readonly seat: unknown }
    | { readonly type: "Empty" }
  export type Ear = { readonly added: (store: string) => void; readonly moved: () => void }
  export type T = {
    readonly held: () => { readonly fresh: unknown; readonly seat: unknown; readonly store: unknown }
    readonly change: (change: Change) => Answer
    readonly listen: (ear: Ear) => () => void
  }

  const random = (bytes: number): string => [...crypto.getRandomValues(new Uint8Array(bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("")
  const fresh = (): unknown => ({ secret: random(32), shared: random(32) })

  // The device of the person whose keys start with `name`.
  export const of = (name: string): T => {
    const [seat, print, reached] = [`${name}.seat`, `${name}.print.`, `${name}.reached.`]
    const under = (prefix: string): string[] => Object.keys(localStorage).filter(key => key.startsWith(prefix))
    const store = (key: string, text: string): unknown => ({
      prints: key.startsWith(print) ? [text] : [],
      reached: key.startsWith(reached) ? [key.slice(reached.length)] : [],
    })
    const write = (change: Change): unknown => {
      switch (change.type) {
        case "Keep":
          change.prints.forEach(([name, text]) => localStorage.setItem(print + name, text))
          change.reached.forEach(name => localStorage.setItem(reached + name, ""))
          return null
        case "Sit":
          localStorage.setItem(seat, JSON.stringify(change.seat))
          return null
        case "Empty":
          // The seat goes last: another page of this person starts again when it does.
          ;[...under(print), ...under(reached), seat].forEach(key => localStorage.removeItem(key))
          return fresh()
      }
    }
    return {
      held: () => ({
        fresh: fresh(),
        seat: JSON.parse(localStorage.getItem(seat) ?? "null"),
        store: { prints: under(print).map(key => localStorage.getItem(key) ?? ""), reached: under(reached).map(key => key.slice(reached.length)) },
      }),
      // The browser refuses when its storage is full or forbidden, and its words may hold what was written.
      change: change => {
        try {
          return effects.done(write(change))
        } catch {
          return { type: "Refused", status: 507, words: "not kept" }
        }
      },
      listen: ear => {
        const heard = ({ key, newValue }: StorageEvent): void => {
          if (key === seat || key === null) ear.moved()
          else if (newValue !== null && (key.startsWith(print) || key.startsWith(reached))) ear.added(JSON.stringify(store(key, newValue)))
        }
        addEventListener("storage", heard)
        return () => removeEventListener("storage", heard)
      },
    }
  }
}
export default device
