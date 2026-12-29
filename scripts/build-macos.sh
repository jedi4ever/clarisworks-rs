#!/usr/bin/env bash
# Cross-compiles `cwk` for macOS (one universal binary: arm64 + x86_64) from Linux or macOS
# with cargo-zigbuild and Zig (ADR 0020, docs/building.md). No Apple SDK is needed: every
# dependency is pure Rust and links only libSystem.
#
# Output: target/dist/cwk-macos-universal and target/dist/cwk-<version>-macos-universal.tar.gz
# (binary + README + licences, including the bundled fonts' OFL 1.1).
#
# Needs: rustup targets aarch64-apple-darwin and x86_64-apple-darwin, cargo-zigbuild, and
# `zig` on PATH (or ZIG=path). The pinned versions are in docs/building.md.
set -euo pipefail

target=universal2-apple-darwin
dist=target/dist
binary="$dist/cwk-macos-universal"

if [ -n "${ZIG:-}" ]; then
    PATH="$(dirname "$ZIG"):$PATH"
fi
for tool in zig cargo-zigbuild; do
    if ! command -v "$tool" >/dev/null; then
        echo "build-macos: '$tool' not found; see docs/building.md" >&2
        exit 1
    fi
done
for triple in aarch64-apple-darwin x86_64-apple-darwin; do
    if command -v rustup >/dev/null && ! rustup target list --installed | grep -qx "$triple"; then
        echo "build-macos: run 'rustup target add $triple'" >&2
        exit 1
    fi
done

# Oldest macOS the binary runs on: 11 (Big Sur, the first with Apple Silicon). Without it
# Zig 0.14 stamps minos 13.0 into both slices.
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
# shellcheck source=scripts/release-flags.sh
source scripts/release-flags.sh
# rustc warns that `xcrun` is missing: harmless here, Zig ships the libSystem stubs.
cargo zigbuild --release --locked -p cwk-cli --target "$target"
mkdir -p "$dist"
cp "target/$target/release/cwk" "$binary"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
scripts/package-dist.sh "$binary" "cwk-$version-macos-universal"
