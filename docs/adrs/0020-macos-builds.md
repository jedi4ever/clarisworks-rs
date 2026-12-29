# 0020. macOS builds: cross-compile with cargo-zigbuild, native CI on tags

Status: accepted (2026-12-29)

## Context

The user wants `cwk` on a Mac (Apple Silicon, possibly Intel). Development happens on a Linux
x86_64 box; no Mac is set up for building. Every dependency of `cwk-cli` is pure Rust
(`cargo tree --target aarch64-apple-darwin -p cwk-cli`: 86 crates, none links a framework
or `libc`), so the only platform input to a macOS link is `libSystem`.

## Options

| Option | Needs | Can run tests / the binary | Cost | Repeatable from this box |
|---|---|---|---|---|
| **cargo-zigbuild + Zig** (`universal2-apple-darwin`) | Zig 0.14.1 (MIT), cargo-zigbuild (MIT); no Apple SDK | no (cannot execute Mach-O on Linux) | free, ~4 min | yes: `make macos` |
| osxcross / `cargo-cross` macOS images | the Apple SDK (Xcode licence: Apple hardware only) | no | SDK licence problem | not without the SDK |
| Native CI on `macos-latest` (GitHub Actions) | a GitHub repo | yes: tests, running `cwk`, `codesign --verify` | macOS minutes count 10x; private repos pay | yes, on tag |
| A dedicated Mac build machine | the Mac set up, rustup | yes | none once set up | when the box exists |

## Decision

1. **Cross-compile with cargo-zigbuild 0.25.1 and Zig 0.14.1** (official tarball, sha256 from
   ziglang.org's index, under `~/.local`; commands in `docs/building.md`). `make macos`
   (`scripts/build-macos.sh`) writes `target/dist/cwk-macos-universal` (arm64 + x86_64,
   `MACOSX_DEPLOYMENT_TARGET=11.0`) and a tarball with the README and licences, including the
   OFL 1.1 for the embedded fonts. `make dist-linux` builds a static musl binary the same way.
   Zig's linker ad-hoc signs the arm64 slice (`ADHOC | LINKER_SIGNED`), which is all Apple
   Silicon needs to execute a binary.
2. **Native CI only on tags.** `.github/workflows/release.yml` builds on `macos-latest` and
   `ubuntu-latest` on `v*` tags (or by hand), runs the unit tests and the binary on the Mac,
   and uploads the tarballs. Never on every push: macOS runner minutes are billed at ten
   times Linux minutes and a private repository pays for them.
3. **No Apple SDK.** If a future dependency links a framework, prefer a feature flag that drops
   it; otherwise build on CI or a Mac. Never fetch the SDK from unofficial sources.
4. Release builds remap source paths (`--remap-path-prefix`) so binaries do not embed the build
   machine's home directory.

## Consequences

- A Mac binary can be produced from Linux in one command, but nothing here proves it runs:
  only a Mac (CI or the user's) can execute it. The Linux-side checks are `file`,
  `llvm-objdump --macho` (dylibs, `LC_BUILD_VERSION`, `LC_CODE_SIGNATURE`) and
  `rcodesign print-signature-info`.
- The binary is ad-hoc signed, not Developer-ID signed or notarised: a downloaded copy needs
  `xattr -d com.apple.quarantine cwk` once.
- Zig becomes a build tool for releases only; `make check` and day-to-day builds do not need it.

## Addendum (2026-12-29): tags publish a GitHub Release

A `v*` tag now also publishes the release: a `version` job checks the tag against
`Cargo.toml`, the `macos` and `linux` jobs build, test and pack as before (now with the
path remapping of `scripts/release-flags.sh`), and a `publish` job (the only one with
`contents: write`) creates the GitHub Release with both archives and `SHA256SUMS`. Tags with
a suffix (`v0.1.0-rc.1`) become pre-releases. Running the workflow by hand still only builds.
