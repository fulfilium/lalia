// The module of `crates/lalia`, which the build puts beside the bundle.

import type run from "../prosopon/run"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

/** The picture of a link as a code for a camera, in SVG. */
export function code(link: string): string

/** The program, as the host's `run.Module` reads it. */
export class LaliaPage implements run.Module {
  constructor(flags: string)
  first(): Uint8Array
  input(json: string): Uint8Array | undefined
  reply(json: string, text: Uint8Array): Uint8Array | undefined
  look(ids: Uint32Array): Uint8Array | undefined
  show(): Uint8Array | undefined
  waiting(): number
  event(id: number, on: number, words: string, at: number | undefined): Uint8Array | undefined
  effects(): string
  wrote(object: string): Uint8Array | undefined
  subs(): string
  asked(handle: number): string | undefined
  let_go(handle: number): Uint8Array
  free(): void
}
