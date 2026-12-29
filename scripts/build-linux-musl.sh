#!/usr/bin/env bash
# Builds a static `cwk` for x86_64 Linux (musl) with cargo-zigbuild (ADR 0020).
# Output: target/dist/cwk-linux-x86_64 and target/dist/cwk-<version>-linux-x86_64.tar.gz.
# Needs: rustup target x86_64-unknown-linux-musl, cargo-zigbuild, zig on PATH (or ZIG=path).
set -euo pipefail

target=x86_64-unknown-linux-musl
dist=target/dist
binary="$dist/cwk-linux-x86_64"

if [ -n "${ZIG:-}" ]; then
    PATH="$(dirname "$ZIG"):$PATH"
fi
# shellcheck source=scripts/release-flags.sh
source scripts/release-flags.sh
cargo zigbuild --release --locked -p cwk-cli --target "$target"
mkdir -p "$dist"
cp "target/$target/release/cwk" "$binary"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
scripts/package-dist.sh "$binary" "cwk-$version-linux-x86_64"
