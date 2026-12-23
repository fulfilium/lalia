// A person's letters over the relay: each leaves sealed for the other's mailbox, and what stands in this person's own is
// opened and handed over, as many letters at once as have come.

import type { Answer } from "../wire/generated/viewtree"
import effects from "../prosopon/effects"
import stream from "../prosopon/stream"
import envelope from "./envelope"

export namespace mail {
  export type Ear = { readonly opened: () => void; readonly lost: () => void; readonly arrived: (delivery: string) => void }
  export type T = {
    readonly post: (letter: string) => Promise<Answer>
    // `after` tells the last letter that this device has kept something of.
    readonly listen: (after: () => string | null, ear: Ear) => () => void
  }
  // What `/letters/<writer>/<shared>` of `crates/lalia/src/meeting.rs` says.
  const LINE = /^\/letters\/(Inviter|Answerer)\/([0-9a-f]{64})$/
  const OTHER = { Inviter: "Answerer", Answerer: "Inviter" } as const satisfies Record<envelope.Writer, envelope.Writer>

  const bytes = (base64: string): Uint8Array<ArrayBuffer> => Uint8Array.from(atob(base64), letter => letter.charCodeAt(0))

  // The mail of the line that `path` names, or nothing when it names none.
  export const of = (relay: string, path: string): T | undefined => {
    const [, writer, shared] = LINE.exec(path) ?? []
    if ((writer !== "Inviter" && writer !== "Answerer") || shared === undefined) return undefined
    const out = envelope.of(shared, writer)
    const into = envelope.of(shared, OTHER[writer])
    // The open stream, told when a letter did or did not reach the relay.
    let posted: (answered: boolean) => void = () => {}
    return {
      post: async letter => {
        const { mailbox, seal } = await out
        const sealed = await seal(letter)
        if (sealed === undefined) return { type: "Refused", status: 413, words: "too large" }
        const answer = await effects.heard(fetch(relay + mailbox, { method: "POST", body: sealed }), async () => effects.done(null))
        posted(answer.type === "Done")
        return answer
      },
      listen: (after, ear) => {
        const events: string[] = []
        let hearing = false
        let last: string | null = null
        const hear = async (): Promise<void> => {
          if (hearing) return
          hearing = true
          const { open } = await into
          // What is no base64 is no letter either.
          const opening = async (sealed: string): Promise<string | undefined> => open(bytes(sealed))
          while (events.length > 0) {
            const some = events.splice(0).map(event => event.split("\n"))
            const position = some.at(-1)?.[0] ?? ""
            const texts = await Promise.all(some.flatMap(([, ...sealed]) => sealed.map(letter => opening(letter).catch(() => undefined))))
            const letters = texts.filter(text => text !== undefined)
            last = position
            ear.arrived(JSON.stringify({ letters, unopened: texts.length - letters.length, position }))
          }
          hearing = false
        }
        // The stream is `Lost` when it was given up, or when a letter did not reach the relay that it is from.
        let health: "Open" | "Lost" = "Open"
        let close = (): void => {}
        const lost = (): void => ((health = "Lost"), ear.lost())
        // An open stream does not end by itself when the phone loses its network.
        const offline = (): void => (close(), lost())
        const start = (mailbox: string): void => {
          close()
          const from = (): stream.Socket => new EventSource(`${relay}${mailbox}?after=${encodeURIComponent(last ?? after() ?? "")}`)
          const ends = {
            frame: (event: string) => (events.push(event), void hear()),
            opened: () => ((health = "Open"), ear.opened()),
            gaveUp: lost,
          }
          close = stream.open(from, ends, () => () => {})
        }
        let unwake = (): void => {}
        let stopped = false
        void into.then(({ mailbox }) => {
          if (stopped) return
          const again = (): void => void (!stopped && health === "Lost" && start(mailbox))
          posted = answered => (answered ? again() : (health = "Lost"))
          unwake = stream.browser(again)
          addEventListener("offline", offline)
          start(mailbox)
        })
        return () => ((stopped = true), removeEventListener("offline", offline), unwake(), close())
      },
    }
  }
}
export default mail
