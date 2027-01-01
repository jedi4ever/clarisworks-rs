# Building release binaries

`cwk` is pure Rust; every dependency is too. That is what makes the cross-builds below work
without any platform SDK. Decision and alternatives: [ADR 0020](adrs/0020-macos-builds.md).

## On the machine you use (any OS)

```sh
cargo build --release -p cwk-cli   # target/release/cwk
cargo build --release -p cwk-cli --no-default-features   # without self-update (no HTTPS client)
```

Ready-made binaries and the install script: [install.md](install.md). `cwk version` shows
the commit and date a binary was built from; set `SOURCE_DATE_EPOCH` to fix the date
(otherwise the commit's date is used, never the clock).

On a Mac this needs rustup (`curl https://sh.rustup.rs -sSf | sh`) and Apple's Command Line
Tools for the linker (`xcode-select --install`); the full Xcode is not needed.

## macOS universal binary from Linux: `make macos`

`scripts/build-macos.sh` runs `cargo zigbuild --release -p cwk-cli --target
universal2-apple-darwin` and writes:

- `target/dist/cwk-macos-universal`: one Mach-O file with an arm64 and an x86_64 slice,
  macOS 11 or later (`MACOSX_DEPLOYMENT_TARGET=11.0`, the script's default);
- `target/dist/cwk-<version>-macos-universal.tar.gz`: the binary as `cwk`, `README.md`,
  `CHANGELOG.md`, `LICENSE`, `NOTICE` and `LICENSE-OFL-1.1-fonts.txt` (the binary
  embeds the Liberation fonts, ADR 0016).

`make dist-linux` (`scripts/build-linux-musl.sh x86_64`, then `aarch64`) does the same for
static `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` binaries:
`target/dist/cwk-linux-<arch>` and their tarballs (which also carry `hello.cwk`, a tiny
synthetic document the Homebrew formula's test converts). Container image:
`docker build -t cwk .` ([install.md](install.md#7-docker-after-the-first-release), ADR 0058).

Both scripts pass `--remap-path-prefix` (`scripts/release-flags.sh`) so panic messages in the
binary name `/cargo/...` and `/build/...` instead of the build machine's home directory.

### Tools, pinned

| Tool | Version | Licence | Install |
|---|---|---|---|
| rustup targets | `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl` | MIT OR Apache-2.0 | `rustup target add ...` |
| [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) | 0.25.1 | MIT | `cargo install --locked cargo-zigbuild` |
| [Zig](https://ziglang.org) | 0.14.1 | MIT | release tarball, below |

Zig is the official tarball, checked against the `shasum` in
`https://ziglang.org/download/index.json`, unpacked under `~/.local` and linked onto `PATH`:

```sh
v=0.14.1; t=zig-x86_64-linux-$v
curl -fLO https://ziglang.org/download/$v/$t.tar.xz
echo "24aeeec8af16c381934a6cd7d95c807a8cb2cf7df9fa40d359aa884195c4716c  $t.tar.xz" | sha256sum -c
mkdir -p ~/.local/zig ~/.local/bin && tar -xJf $t.tar.xz -C ~/.local/zig && rm $t.tar.xz
ln -sf ~/.local/zig/$t/zig ~/.local/bin/zig
```

Or point the scripts at another Zig with `ZIG=/path/to/zig make macos`.

### Why no Apple SDK is needed

Zig ships text stubs (`.tbd`) for `libSystem`, and no crate in `cargo tree --target
aarch64-apple-darwin -p cwk-cli` links a framework (no `core-foundation`, `security-framework`,
`objc`, not even `libc`). rustc 1.95 prints a warning that `xcrun` was not found; it is
harmless here. The binary records `sdk 15.1` (Zig's stubs) and `minos 11.0`. A future
dependency that links a framework (CoreFoundation, Security, ...) would break this build; then
the answer is a feature flag that drops it, or the native CI build below. The Apple SDK must
not be downloaded from unofficial mirrors (its licence allows use on Apple hardware only).

### Checking the result on Linux

```sh
file target/dist/cwk-macos-universal          # Mach-O universal binary, x86_64 + arm64
L=$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin   # rustup component add llvm-tools
$L/llvm-objdump --macho --arch=arm64 --dylibs-used target/dist/cwk-macos-universal
$L/llvm-objdump --macho --arch=arm64 --private-headers target/dist/cwk-macos-universal | grep -A4 LC_BUILD_VERSION
rcodesign print-signature-info target/dist/cwk-macos-universal  # apple-codesign, optional
```

Expected: only `/usr/lib/libSystem.B.dylib` in both slices; `minos 11.0`; the arm64 slice has
an `LC_CODE_SIGNATURE` with flags `ADHOC | LINKER_SIGNED` (Zig's linker signs it, as Apple's
`ld` does). The x86_64 slice is unsigned, which macOS allows on Intel and under Rosetta. The
binary cannot be run on Linux; that check needs a Mac (or the CI job below).

## On a Mac: installing a downloaded binary

```sh
tar xzf cwk-1.2.1-macos-universal.tar.gz && cd cwk-1.2.1-macos-universal
xattr -d com.apple.quarantine cwk   # downloaded files are quarantined; Gatekeeper blocks unsigned tools
./cwk --help                        # prints the usage
```

If macOS reports the arm64 binary as damaged after it was modified (stripped, patched), re-sign
it ad hoc: `codesign --force --sign - cwk`. The binary is not notarised (that needs a paid
Apple Developer ID); the `xattr` step is what replaces notarisation for a tool you built or
downloaded yourself.

## The static web viewer: `make web`

`scripts/build-web.sh` builds `web/dist/` (the page, its scripts and the wasm module) with the
`wasm-web` cargo profile, `wasm-bindgen-cli` at the `Cargo.lock` version and, when installed,
Binaryen's `wasm-opt`. Tools, versions and sizes: [web-viewer.md](web-viewer.md) (ADR 0032).
`.github/workflows/web.yml` builds it after every merge to `main` that touches it (or by hand)
and deploys it to GitHub Pages (ADR 0050).

## CI: `.github/workflows/release.yml`

Pushing a `v*` tag publishes a release:

```sh
git tag v1.2.1 && git push origin v1.2.1     # or v1.2.1-rc.1: marked as a pre-release
```

1. `version` checks the tag matches `version` in `Cargo.toml` (a `-suffix` is allowed).
2. `macos` (on `macos-latest`) runs the unit tests, builds both Mac targets with the path
   remapping of `scripts/release-flags.sh`, joins them with `lipo`, signs ad hoc, runs
   `cwk --version` and `--help` (also under Rosetta when available) and packs
   `cwk-<tag>-macos-universal.tar.gz`.
3. `linux` does the same for the static musl binaries, natively on `ubuntu-latest` and on
   the arm64 runner `ubuntu-24.04-arm`, plus a PDF smoke test:
   `cwk-<tag>-linux-x86_64.tar.gz` and `cwk-<tag>-linux-aarch64.tar.gz`.
4. `publish` creates the GitHub Release for the tag with the archives, the desktop installers
   and `SHA256SUMS` (notes generated from the commits), and a build provenance attestation for
   every file. `scripts/install.sh` and `cwk self-update` install from it ([install.md](install.md)).
5. `docker` (ADR 0058) unpacks the two Linux archives (`scripts/docker-context.sh`), builds
   `ghcr.io/jedi4ever/clarisworks-rs` for `linux/amd64` and `linux/arm64` from them
   (`--build-arg CWK_BINARY=prebuilt`), pushes tags `vX.Y.Z`, `X.Y` and `latest` (pre-releases:
   only `vX.Y.Z-…`) with BuildKit provenance and SBOM, adds a GitHub attestation and runs the
   pushed image once. The only job with `packages: write`.
6. `homebrew` (final releases only) regenerates `Formula/cwk.rb` and
   `Casks/clarisworks-viewer.rb` from `packaging/homebrew/*.tmpl` and `SHA256SUMS`
   (`scripts/homebrew_tap.py`) and pushes them to `jedi4ever/homebrew-tap` with the
   `HOMEBREW_TAP_TOKEN` secret; without the secret it leaves a notice. One-time setup:
   [install.md](install.md#maintainer-one-time-setup-for-the-docker-image-and-the-tap).

Each archive holds `cwk`, README, CHANGELOG, LICENSE (MIT), NOTICE, the fonts'
OFL 1.1 and THIRD-PARTY-LICENSES.md (`scripts/package-dist.sh`). Run by hand
(Actions → release → Run workflow) it builds and keeps the archives as workflow artifacts
without publishing. It never runs on ordinary pushes: a private repository pays for Actions
minutes and macOS minutes count ten times Linux minutes.
