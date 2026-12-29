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
  llvm) repo=atto-source.llvm; sha=96d8a7bf4d8d2f9a9a19f4bf27cb393444baa9bd; tree=c21b5e4a2e1e2c7b96732340a12a9e214d29c42f;;
  rust-recovery) repo=atto-source.rs; sha=8fbcdfb7f799092906ec212481bc566343f49b3f; tree=546122eff4c1d6faeb9197a995d34420ae1c6780;;
  rust) repo=atto-source.rs; sha=c72c97abcad6dabf45a237bfb1dd29ff8166362e; tree=83722e57bb0db8b80cebe1ee62b30726bda7ad2a;;
  cranelift) repo=atto-source.cranelift; sha=b6a416ff17f1935cf55e77771b4dfac006f2e009; tree=6ce915de36726981d0d4d85f7a621d50289fb6c0;;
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
