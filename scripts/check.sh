#!/usr/bin/env bash
# Runs what CI runs, part by part, or the parts that are named: scripts/check.sh [rust] [web]
# The parts are those of .github/workflows/ci.yml, which `nix run .#check` reads.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
exec nix --extra-experimental-features 'nix-command flakes' run .#check -- "$@"
