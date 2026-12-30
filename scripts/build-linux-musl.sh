#!/usr/bin/env bash
# Builds a static `cwk` for Linux (musl) with cargo-zigbuild (ADR 0020, 0058).
#   scripts/build-linux-musl.sh [x86_64|aarch64]     (default x86_64)
# Output: target/dist/cwk-linux-<arch> and target/dist/cwk-<version>-linux-<arch>.tar.gz.
# Needs: rustup target <arch>-unknown-linux-musl, cargo-zigbuild, zig on PATH (or ZIG=path).
set -euo pipefail

arch=${1:-x86_64}
case $arch in
    x86_64 | aarch64) ;;
    *) echo "usage: $0 [x86_64|aarch64]" >&2; exit 2 ;;
esac
target=$arch-unknown-linux-musl
dist=target/dist
binary="$dist/cwk-linux-$arch"

if [ -n "${ZIG:-}" ]; then
    PATH="$(dirname "$ZIG"):$PATH"
fi
# shellcheck source=scripts/release-flags.sh
source scripts/release-flags.sh
cargo zigbuild --release --locked -p cwk-cli --target "$target"
mkdir -p "$dist"
cp "${CARGO_TARGET_DIR:-target}/$target/release/cwk" "$binary"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
scripts/package-dist.sh "$binary" "cwk-$version-linux-$arch"
