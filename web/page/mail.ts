// A person's letters over the relay: each leaves sealed for the other's mailbox, and what stands in this person's own is
// opened and handed over, as many letters at once as have come.

import type { Answer } from "../wire/generated/viewtree"
import effects from "../prosopon/effects"
import stream from "../prosopon/stream"
import envelope from "./envelope"

export namespace mail {
  export type Ear = { readonly opened: () => void; readonly lost: () => void; readonly arrived: (delivery: string, position: string) => void }
  export type T = {
    readonly post: (letter: string) => Promise<Answer>
    readonly listen: (ear: Ear) => () => void
  }
  // `Line` of `crates/lalia/src/meeting.rs`.
  export type Line = { readonly writer: envelope.Writer; readonly shared: string; readonly after: string | null }
  const OTHER = { Inviter: "Answerer", Answerer: "Inviter" } as const satisfies Record<envelope.Writer, envelope.Writer>

  const bytes = (base64: string): Uint8Array<ArrayBuffer> => Uint8Array.from(atob(base64), letter => letter.charCodeAt(0))

  export const of = (relay: string, { writer, shared, after }: Line): T => {
    const out = envelope.of(shared, writer)
    const into = envelope.of(shared, OTHER[writer])
    // The last letter that was handed over. A stream that is opened again reads on from it.
    let read = after ?? ""
    // The open stream, told when a letter did or did not reach the relay.
    let posted: (answered: boolean) => void = () => {}
    return {
      post: async letter => {
        const { mailbox, seal } = await out
        const sealed = await seal(letter)
        if (sealed === undefined) return { type: "Refused", status: 413, words: "too large" }
        const answer = await effects.heard(fetch(relay + mailbox, { method: "POST", body: sealed }), async response =>
          response.ok ? effects.done(null) : { type: "Refused", status: response.status, words: response.statusText })
        posted(answer.type !== "Unreached")
        return answer
      },
      listen: ear => {
        const events: { readonly sealed: readonly string[]; readonly position: string }[] = []
        let hearing = false
        let stopped = false
        const hear = async (): Promise<void> => {
          if (hearing) return
          hearing = true
          const { open } = await into
          // What is no base64 is no letter either.
          const opening = async (sealed: string): Promise<string | undefined> => open(bytes(sealed))
          for (let some = events.splice(0); some.length > 0; some = events.splice(0)) {
            const texts = await Promise.all(some.flatMap(({ sealed }) => sealed.map(letter => opening(letter).catch(() => undefined))))
            const letters = texts.filter(text => text !== undefined)
            // `Delivery` of `crates/lalia/src/letter.rs`.
            // What a closed stream brought is heard by nobody, so it is read again.
            if (stopped) break
            const position = some.at(-1)?.position ?? ""
            ear.arrived(JSON.stringify({ letters, unopened: texts.length - letters.length }), position)
            read = position || read
          }
          hearing = false
        }
        let close = (): void => {}
        void into.then(({ mailbox }) => {
          if (stopped) return
          const from = (last: string): stream.Socket => new EventSource(`${relay}${mailbox}?after=${encodeURIComponent(last || read)}`)
          // The stream is `Lost` when it was given up, or when a letter did not reach the relay that it is from.
          let health: "Open" | "Lost" = "Open"
          const letters = stream.open(from, {
            frame: (event, position) => (events.push({ sealed: event.split("\n"), position }), void hear()),
            opened: () => ((health = "Open"), ear.opened()),
            gaveUp: () => ((health = "Lost"), ear.lost()),
          })
          posted = answered => {
            if (!answered) health = "Lost"
            else if (health === "Lost") letters.look()
          }
          close = letters.close
        })
        return () => ((stopped = true), close())
      },
    }
  }
}
export default mail
