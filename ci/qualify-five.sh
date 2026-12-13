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
  llvm) repo=atto-source.llvm; sha=debbb9ec9f4d3786f1fe93bb4875d26742015e2d; tree=691551285c067927e1bfd4fb41841399f9c0d4b6;;
  rust) repo=atto-source.rs; sha=c72c97abcad6dabf45a237bfb1dd29ff8166362e; tree=83722e57bb0db8b80cebe1ee62b30726bda7ad2a;;
  cranelift) repo=atto-source.cranelift; sha=10aa217073c5595413150be6c8bc0474eec3530e; tree=47e322822021778f4084fcf75a6ef38f16c8cc42;;
  net) repo=atto-source.net; sha=33bba3d0e6d6fb93e02a54e7db86b787ec006d86; tree=2952524ab92fd816f6ffe18d6255dcba95f16dad;;
  java) repo=atto-source.java; sha=7af1ad44c46a959705bdb8db077d63a041bff969; tree=80930cb72e3164aae2a5bd582fb2cc7e9b1d5ff8;;
  *) echo "usage: qualify-five.sh {llvm|rust|cranelift|net|java}" >&2; exit 2;;
esac
fetch_exact "$repo" "$sha" "$tree" "$tmp/compiler"
export ATTO_SELECTED_BACKEND="$1"
cd "$tmp/compiler"
case "$1" in
  llvm) cargo build --locked --bin atto-llvm; export ATTO_BACKEND_PROGRAM="$PWD/target/debug/atto-llvm";;
  rust) cargo build --locked --bin attoc; export ATTO_BACKEND_PROGRAM="$PWD/target/debug/attoc";;
  cranelift) cargo build --locked --bin orescranelift; export ATTO_BACKEND_PROGRAM="$PWD/target/debug/orescranelift";;
  net) dotnet build compiler/Atto.Cil.Compiler/Atto.Cil.Compiler.csproj -c Release -o "$tmp/net"; export ATTO_BACKEND_PROGRAM="$(command -v dotnet)" ATTO_NET_DLL="$tmp/net/Atto.Cil.Compiler.dll";;
  java) mvn -B -DskipTests compile dependency:build-classpath -Dmdep.outputFile="$tmp/java-cp"; export ATTO_BACKEND_PROGRAM="$(command -v java)" ATTO_JAVA_CP="$PWD/target/classes:$(cat "$tmp/java-cp")";;
esac
cd "$root"
cargo test --locked --test portable_check actual_selected_backend_diagnostic_transport -- --ignored --nocapture
