#!/usr/bin/env bash
# Runs the tests of what is not Rust, in the dev shell: nix develop --command scripts/web.sh
#
# The relay's test, the laws of the envelope (web/test/), and the browser scenes on the built page (web/e2e/). The harness
# is Prosopon's ($PROSOPON), of the revision that the page is built with. The TypeScript is checked and bundled beside it,
# in a new directory. $PROSOPON_E2E_SHOTS names where the pictures go.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

node --test relay/relay.test.mjs

tree="$(mktemp -d "${TMPDIR:-/tmp}/lalia-web.XXXXXX")"
mkdir "$tree/e2e" "$tree/test" "$tree/page"
cp --no-preserve=mode "$PROSOPON"/web/e2e/{budget,cdp,harness,node.d}.ts web/e2e/*.test.ts "$tree/e2e/"
cp --no-preserve=mode "$PROSOPON/web/test/node.d.ts" web/test/*.test.ts "$tree/test/"
cp web/page/envelope.ts "$tree/page/"
cp --no-preserve=mode "$PROSOPON/web/tsconfig.json" "$tree/"
tsc -p "$tree"

page="$(nix build .#default --no-link --print-out-paths)"
# A copy that the scene can write to.
LALIA_SITE="$tree/site"
cp -r --no-preserve=mode "$page" "$LALIA_SITE"
LALIA_RELAY="$PWD/relay/relay.mjs"
export LALIA_SITE LALIA_RELAY
for test in "$tree"/{test,e2e}/*.test.ts; do
  bundle="${test%.ts}.mjs"
  esbuild "$test" --bundle --platform=node --format=esm --target=es2022 --log-level=warning --outfile="$bundle"
  # A server that a failed test has left behind keeps the run alive.
  timeout 300 node --test "$bundle"
done
