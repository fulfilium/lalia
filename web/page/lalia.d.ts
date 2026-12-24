// The module of `crates/lalia`, which the build puts beside the bundle.

import type { Program } from "../prosopon/program"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

/** The picture of a link as a code for a camera, in SVG. */
export function code(link: string): string

export class LaliaPage extends Program {}
