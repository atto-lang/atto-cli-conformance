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
case "${1:-}" in
  llvm) repo=atto-source.llvm; sha=b0659e7f95fa98889b060bfd67de60431e5b92fb; tree=7f574d0a69c4bc3f5750734c6a38937eeb5fe798;;
  rust-recovery) repo=atto-source.rs; sha=c4dde8a10dbdb5347d1aa55b964de06e9fefa126; tree=bb7cf07e66ff68c122a06acad045a2047e31462d;;
  rust) repo=atto-source.rs; sha=c72c97abcad6dabf45a237bfb1dd29ff8166362e; tree=83722e57bb0db8b80cebe1ee62b30726bda7ad2a;;
  cranelift) repo=atto-source.cranelift; sha=d2456cd6f21473a2d02369a68b296fac06f35d20; tree=fccf1b2881d26b21d6a60ed4ba72cc4d87f7a9cd;;
  net) repo=atto-source.net; sha=56232adcf5fb9c95024eedf2fc133d85c8b6001a; tree=5728578c9c043fc19baa863b71835713431d6deb;;
  java) repo=atto-source.java; sha=e0034b3d1dc8b9469b0d8813aead254892d338c6; tree=9f9da97b424d31dd3703c0c66a54221a4e3b4fff;;
  *) echo "usage: qualify-five.sh {llvm|rust|rust-recovery|cranelift|net|java}" >&2; exit 2;;
esac
fetch_exact "$repo" "$sha" "$tree" "$tmp/compiler"
if [ "$1" = rust-recovery ]; then
  echo "CANDIDATE_ONLY: Rust atomic recovery, not mainline qualification"
  export ATTO_SELECTED_BACKEND=rust
else
  export ATTO_SELECTED_BACKEND="$1"
fi
cd "$tmp/compiler"
case "$1" in
  llvm) cargo build --locked --bin atto-llvm; export ATTO_BACKEND_PROGRAM="$PWD/target/debug/atto-llvm";;
  rust|rust-recovery) cargo build --locked --bin attoc; export ATTO_BACKEND_PROGRAM="$PWD/target/debug/attoc";;
  cranelift) cargo build --locked --bin orescranelift; export ATTO_BACKEND_PROGRAM="$PWD/target/debug/orescranelift";;
  net) dotnet build compiler/Atto.Cil.Compiler/Atto.Cil.Compiler.csproj -c Release -o "$tmp/net"; export ATTO_BACKEND_PROGRAM="$(command -v dotnet)" ATTO_NET_DLL="$tmp/net/Atto.Cil.Compiler.dll";;
  java) mvn -B -DskipTests compile dependency:build-classpath -Dmdep.outputFile="$tmp/java-cp"; export ATTO_BACKEND_PROGRAM="$(command -v java)" ATTO_JAVA_CP="$PWD/target/classes:$(cat "$tmp/java-cp")";;
esac
cd "$root"
cargo test --locked --test portable_check actual_selected_backend_diagnostic_transport -- --ignored --nocapture
