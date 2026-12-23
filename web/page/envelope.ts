// What the relay sees of a letter: a mailbox and a sealed text of one of nine sizes. The mailbox and the key of each
// direction are derived from the 32 bytes that the invite shares, with the browser's own cryptography.
//
// A copy must keep a key for each direction, a new random nonce for each letter, the length inside the seal, and one answer
// for all that does not open. The shared bytes must be random, because a word that a person chose can be guessed. It may
// change the sizes, with the relay's limit, and must change the name `lalia` in what the keys are derived from.

export namespace envelope {
  // Who writes: the person who invited, or a person who answered.
  export type Writer = "Inviter" | "Answerer"
  export type Direction = {
    readonly mailbox: string
    // The sealed letter, or nothing when it fits in no size.
    readonly seal: (letter: string) => Promise<Bytes | undefined>
    // The letter, or nothing when this direction's key did not seal it.
    readonly open: (sealed: Bytes) => Promise<string | undefined>
  }
  type Bytes = Uint8Array<ArrayBuffer>

  const SMALLEST = 1 << 10
  // What the relay takes.
  const LARGEST = 256 << 10
  // Before the sealed text its nonce, and after it what proves that it is whole.
  const NONCE = 12
  const PROOF = 16
  // Before the letter its length, and after it zeros.
  const LENGTH = 4

  const bytes = (hex: string): Bytes => Uint8Array.from(hex.match(/../g) ?? [], byte => Number.parseInt(byte, 16))
  const hex = (some: ArrayBuffer): string => [...new Uint8Array(some)].map(byte => byte.toString(16).padStart(2, "0")).join("")
  const utf8 = new TextEncoder()

  export const of = async (shared: string, writer: Writer): Promise<Direction> => {
    const root = await crypto.subtle.importKey("raw", bytes(shared), "HKDF", false, ["deriveBits", "deriveKey"])
    const as = (use: string): HkdfParams => ({ name: "HKDF", hash: "SHA-256", salt: new Uint8Array(), info: utf8.encode(`lalia ${use} ${writer}`) })
    const mailbox = hex(await crypto.subtle.deriveBits(as("mailbox"), root, 128))
    const key = await crypto.subtle.deriveKey(as("key"), root, { name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"])
    return {
      mailbox,
      seal: async letter => {
        const text = utf8.encode(letter)
        let size = SMALLEST
        while (size < NONCE + LENGTH + text.length + PROOF) size *= 2
        if (size > LARGEST) return undefined
        const padded = new Uint8Array(size - NONCE - PROOF)
        new DataView(padded.buffer).setUint32(0, text.length)
        padded.set(text, LENGTH)
        const sealed = new Uint8Array(size)
        const iv = crypto.getRandomValues(sealed.subarray(0, NONCE))
        sealed.set(new Uint8Array(await crypto.subtle.encrypt({ name: "AES-GCM", iv }, key, padded)), NONCE)
        return sealed
      },
      open: async sealed => {
        if (sealed.length > LARGEST) return undefined
        try {
          const padded = await crypto.subtle.decrypt({ name: "AES-GCM", iv: sealed.subarray(0, NONCE) }, key, sealed.subarray(NONCE))
          const length = new DataView(padded).getUint32(0)
          return new TextDecoder("utf-8", { fatal: true }).decode(new Uint8Array(padded, LENGTH, length))
        } catch {
          // Changed on its way, sealed by another key, or sealed by somebody who wrote no letter with it.
          return undefined
        }
      },
    }
  }
}
export default envelope
