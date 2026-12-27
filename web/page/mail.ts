// A person's letters over the relay: each leaves sealed for the other's mailbox, and what stands in this person's own is
// opened and handed over, as many letters at once as have come.

import type { Root, Thing } from "../wire/generated/prosopon"
import effects from "../prosopon/effects"
import type line from "../prosopon/line"
import stream from "../prosopon/stream"
import envelope from "./envelope"

export namespace mail {
  // `Mail` of `crates/lalia/src/meeting.rs`.
  export type Mail = { readonly talk: string; readonly writer: envelope.Writer; readonly shared: string; readonly after: string | null }
  // `Delivered` of `crates/lalia/src/app.rs`: what is told of a delivery beside its letters, and to which talk.
  export type Delivered = { readonly talk: string; readonly read: string; readonly unopened: number }
  const OTHER = { Inviter: "Answerer", Answerer: "Inviter" } as const satisfies Record<envelope.Writer, envelope.Writer>

  // In ms, and in bytes for each ms: a network slower than this does not count as one.
  const PATIENCE = 5_000
  const SLOW = 4

  const bytes = (base64: string): Uint8Array<ArrayBuffer> => Uint8Array.from(atob(base64), letter => letter.charCodeAt(0))
  const text = (thing: Thing): string => new TextDecoder().decode(bytes(thing))
  const thing = (text: string): Thing => btoa(Array.from(new TextEncoder().encode(text), byte => String.fromCharCode(byte)).join(""))

  export const of = (relay: string, { talk, writer, shared, after }: Mail, delivered: (of: Delivered) => void): line.Carrier => {
    const out = envelope.of(shared, writer)
    const into = envelope.of(shared, OTHER[writer])
    // The last letter that was handed over. A stream that is opened again reads on from it.
    let read = after ?? ""
    const post = async ({ thing }: Root): Promise<line.Posted> => {
      const { mailbox, seal } = await out
      const sealed = await seal(text(thing.thing))
      if (sealed === undefined) return { type: "Refused", words: "too large" }
      // The next letter waits for word of this one, so a request that nobody answers is given up.
      const signal = AbortSignal.timeout(PATIENCE + sealed.length / SLOW)
      return effects.heard(fetch(relay + mailbox, { method: "POST", body: sealed, signal }), async response =>
        response.ok ? effects.done(null) : { type: "Refused", status: response.status, words: response.statusText })
    }
    return {
      post: async letters => {
        const posted = await Promise.all(letters.map(post))
        return posted.find(({ type }) => type === "Unreached") ?? posted.find(({ type }) => type === "Refused") ?? { type: "Done" }
      },
      listen: ear => {
        const events: { readonly sealed: readonly string[]; readonly position: string }[] = []
        let hearing = false
        let close = (): void => {}
        let stopped = false
        const hear = async (): Promise<void> => {
          if (hearing) return
          hearing = true
          const { open } = await into
          // What is no base64 is no letter either.
          const opening = async (sealed: string): Promise<string | undefined> => open(bytes(sealed))
          for (let some = events.splice(0); some.length > 0; some = events.splice(0)) {
            const texts = await Promise.all(some.flatMap(({ sealed }) => sealed.map(letter => opening(letter).catch(() => undefined))))
            // What a closed stream brought is heard by nobody, so it is read again.
            if (stopped) break
            const letters = texts.filter(text => text !== undefined)
            read = some.at(-1)?.position || read
            ear.heard(letters.map(thing), "Outside")
            delivered({ talk, read, unopened: texts.length - letters.length })
          }
          hearing = false
        }
        void into.then(({ mailbox }) => {
          if (stopped) return
          const from = (last: string): stream.Socket => new EventSource(`${relay}${mailbox}?after=${encodeURIComponent(last || read)}`)
          close = stream.open(from, {
            frame: (event, position) => (events.push({ sealed: event.split("\n"), position }), void hear()),
            opened: () => ear.opened([]),
            gaveUp: ear.lost,
          }).close
        })
        return () => ((stopped = true), close())
      },
    }
  }
}
export default mail
