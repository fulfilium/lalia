#!/usr/bin/env bash
# Plays the browser scenes of web/e2e/ on the built page, in the dev shell: nix develop --command scripts/scene.sh
#
# The harness is Prosopon's ($PROSOPON), of the revision that the page is built with. The scenes are checked and bundled
# beside it, in a new directory. $PROSOPON_E2E_SHOTS names where the pictures go.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

tree="$(mktemp -d "${TMPDIR:-/tmp}/lalia-scene.XXXXXX")"
mkdir "$tree/e2e" "$tree/test"
cp --no-preserve=mode "$PROSOPON"/web/e2e/{budget,cdp,harness,node.d}.ts web/e2e/*.test.ts "$tree/e2e/"
cp --no-preserve=mode "$PROSOPON/web/test/node.d.ts" "$tree/test/"
cp --no-preserve=mode "$PROSOPON/web/tsconfig.json" "$tree/"
tsc -p "$tree"

LALIA_SITE="$(nix build .#default --no-link --print-out-paths)"
export LALIA_SITE
for scene in "$tree"/e2e/*.test.ts; do
  bundle="${scene%.ts}.mjs"
  esbuild "$scene" --bundle --platform=node --format=esm --target=es2022 --log-level=warning --outfile="$bundle"
  node --test "$bundle"
done
