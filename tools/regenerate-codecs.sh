#!/usr/bin/env sh
# Regenerate Carve's vendored template-only instruction codecs using mkasm's
# `--surface template` mode (no semantics, recipes, effects, requirements, or
# object helpers).
#
# Usage:
#   MKASM_REPOSITORY=../go-mkasm ./tools/regenerate-codecs.sh all
#   MKASM_REPOSITORY=../go-mkasm ./tools/regenerate-codecs.sh riscv wasm hexagon
#   MKASM_REPOSITORY=../go-mkasm ./tools/regenerate-codecs.sh x86_64 /path/to/x86_64.json.xz
#   MKASM_REPOSITORY=../go-mkasm ./tools/regenerate-codecs.sh aarch64 [url-or-path]
#   MKASM_REPOSITORY=../go-mkasm ./tools/regenerate-codecs.sh mips /path/to/llvm-mips.json
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
mkasm_repo=${MKASM_REPOSITORY:-"$(dirname -- "$repo")/go-mkasm"}
target=${1:-}
[ -n "$target" ] || { echo "usage: $0 all|x86_64|aarch64|<family>... [input]" >&2; exit 2; }

case "$target" in
  x86_64)
    tmp=$(mktemp -d)
    trap 'rm -rf -- "$tmp"' EXIT
    input=${2:?pass path to opcodesDB x86_64.json.xz}
    xz -dc "$input" | (cd "$mkasm_repo" && go run ./cmd/mkasm --arch x86_64 --codegen rust --surface template --output "$tmp/x86" -)
    rm -rf "$repo/crates/carve-isa-x86/src"
    mkdir -p "$repo/crates/carve-isa-x86/src"
    cp -R "$tmp/x86/src/." "$repo/crates/carve-isa-x86/src/"
    for f in LICENSE INTEL-XED-LICENSE INTEL-XED-SOURCE SOURCE-PIN; do
      [ -f "$tmp/x86/$f" ] && cp "$tmp/x86/$f" "$repo/crates/carve-isa-x86/$f"
    done
    ;;
  aarch64)
    tmp=$(mktemp -d)
    trap 'rm -rf -- "$tmp"' EXIT
    input=${2:-"https://developer.arm.com/-/cdn-downloads/permalink/Exploration-Tools-A64-ISA/ISA_A64/ISA_A64_xml_A_profile-2026-06.tar.gz"}
    (cd "$mkasm_repo" && go run ./cmd/mkasm --arch aarch64 --codegen rust --surface template --output "$tmp/arm64" "$input")
    rm -rf "$repo/crates/carve-isa-arm64/src"
    mkdir -p "$repo/crates/carve-isa-arm64/src"
    cp -R "$tmp/arm64/src/." "$repo/crates/carve-isa-arm64/src/"
    for f in LICENSE SOURCE-PIN; do
      [ -f "$tmp/arm64/$f" ] && cp "$tmp/arm64/$f" "$repo/crates/carve-isa-arm64/$f"
    done
    ;;
  mips)
    input=${2:?pass path to llvm-mips.json}
    exec python3 "$repo/tools/regenerate-codecs.py" mips --mkasm-repo "$mkasm_repo" --input "$input"
    ;;
  *)
    exec python3 "$repo/tools/regenerate-codecs.py" --mkasm-repo "$mkasm_repo" "$@"
    ;;
esac
