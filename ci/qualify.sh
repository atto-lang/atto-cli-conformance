#!/usr/bin/env bash
set -euo pipefail
# Public immutable source checkouts only; no tokens or private dependency fetches.
root="$(cd "$(dirname "$0")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fetch_exact() {
  local repo="$1" sha="$2" tree="$3" dir="$4"
  git init -q "$dir"
  git -C "$dir" remote add origin "https://github.com/atto-lang/$repo.git"
  git -C "$dir" fetch --quiet --depth=1 origin "$sha"
  git -C "$dir" checkout --quiet --detach FETCH_HEAD
  test "$(git -C "$dir" rev-parse HEAD)" = "$sha"
  test "$(git -C "$dir" rev-parse HEAD^{tree})" = "$tree"
  test -z "$(git -C "$dir" status --porcelain)"
  printf '%s %s %s\n' "$repo" "$sha" "$tree"
}
fetch_exact atto-source.js 9e57110c89af2fc95e742abf689f2facdb425b1e 38f032534a4ef052b93bf99acc459a6439f85252 "$tmp/js"
fetch_exact atto-source.forge d22dbb6100f75df30647dac2e36d2f469478a195 23ddc68b4afb25b6ecb9ee262afaa224d1a4cfa7 "$tmp/forge"
node -e 'if (+process.versions.node.split(".")[0] < 22) process.exit(1)'
node --version
rustc --version
c++ --version | head -n 1
cmake -S "$tmp/forge" -B "$tmp/build" -DBUILD_TESTING=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build "$tmp/build" --target forge_scalar --parallel 2
export ATTO_NODE="$(command -v node)"
export ATTO_JS_CHECK="$tmp/js/bin/oreslang-jsc.mjs"
export ATTO_FORGE_CHECK="$tmp/build/forge_scalar"
cd "$root"
cargo test --locked --test portable_check actual_js_and_forge_diagnostic_transport -- --ignored --nocapture
