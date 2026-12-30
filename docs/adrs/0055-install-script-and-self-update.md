# 0055. Install script and self-update

Status: accepted (2026-12-30). Builds on [ADR 0020](0020-macos-builds.md) (release builds)
and [ADR 0033](0033-cli-help.md) (CLI help).

## Context

The maintainer asked for "a curl install option" and "a cli update/version command". The
repository is public (ADR 0048); `release.yml` publishes, on a `v*` tag, a macOS universal and
a static Linux x86_64 archive (`cwk-<tag>-<platform>.tar.gz`, `cwk` in a folder of the same
name) and `SHA256SUMS`. No release has been tagged yet. There is no Windows or Linux ARM
command-line archive. Constraints: a lean default build for the library and wasm,
permissive licences only (`make deny`), reproducible builds, no network in tests.

## Decision

1. **`scripts/install.sh`**, POSIX `sh` (shellcheck-clean, under 200 lines), for `curl … | sh`.
   It maps `uname` to the archive name, asks `api.github.com` for the latest tag unless
   pinned (`--version` / `CWK_VERSION`), downloads `SHA256SUMS` and the archive with
   `curl --proto =https --proto-redir =https --tlsv1.2`, compares `sha256sum` (or `shasum -a
   256`) with the listed digest and stops on a missing entry or a mismatch before unpacking.
   It installs into `~/.local/bin` (or `--dir`) through a temporary name and `mv`; `sudo`
   only with `--sudo` and only for the copy, never for a download or a pipe. `--dry-run`
   verifies and prints. macOS: the quarantine attribute is removed from the installed file
   only, and the script says so. "No release yet", unknown tags, Windows and unsupported
   architectures get a message pointing at `cargo install --git`. A Windows PowerShell
   script was left out: there is no Windows CLI archive to install.
2. **Provenance.** The `publish` job keeps writing `SHA256SUMS` and now also runs
   `actions/attest-build-provenance` on every release file (`id-token: write`,
   `attestations: write` in that job only). `--verify-attestation` runs `gh attestation
   verify`; optional because it needs the GitHub CLI.
3. **`cwk version`** prints version, commit, build date, target triple and features
   (`--json` for scripts); `--version` keeps its two lines. `build.rs` embeds them: the
   commit from `CWK_GIT_COMMIT`, `GITHUB_SHA` or `git`; the date from `SOURCE_DATE_EPOCH`,
   else the commit's date (never the clock, so a rebuild of the same commit is identical).
4. **`cwk self-update`** (alias `update`, `--check` only reports) behind the cargo feature
   `self-update`, default on for `cwk-cli` only. It reads `releases/latest`, compares semver
   (pre-releases sort before their release), picks the archive by the build's target,
   downloads it and `SHA256SUMS` (size-capped), verifies, extracts `*/cwk` with a small
   ustar reader and writes it next to the running binary, then renames it over (Windows:
   the running `.exe` moves to `.exe.old` first). It refuses copies under Homebrew, Nix,
   snap, `/usr/bin`, `/usr/sbin` and `~/.cargo/bin`, naming the right update command.
   `CWK_UPDATE_API` points it at a mirror or the tests' fake server; plain `http://` is
   accepted only for the loopback address.
5. **Dependencies** (optional, pinned): `ureq` 3.6.1 with `rustls-no-provider`, `rustls`
   0.23.49 with the `ring` provider, `rustls-native-certs` 0.8.5 (the system's root
   certificates), `sha2` 0.11.3 and `flate2` (both already in the tree). Not ureq's
   default `rustls` feature: it brings aws-lc-rs (C and cmake, awkward for the musl and
   zigbuild cross-builds) and webpki-roots; `rustls-platform-verifier` was dropped too because
   it pulls `webpki-root-certs` (CDLA-Permissive-2.0, not on the licence list) for wasm.
   rustls deprecates its ring provider for lacking post-quantum key exchange; that is allowed
   locally (`#[allow(deprecated)]`, with the reason): a public, checksum-verified download
   needs integrity, not long-term secrecy.

## Consequences

- Both installers work only once the first `v*` release is published; until then they say
  so. The maintainer decides when to tag.
- Release `cwk` binaries grow by the HTTPS client (measured in the branch report; build with
  `--no-default-features` for a binary without it).
- A system without a CA bundle (minimal containers) cannot self-update until
  `ca-certificates` is installed; the error says so.
- Tests: Rust unit tests (semver order, asset per target, `SHA256SUMS` forms, mismatch,
  archive extraction, replace in a temp dir, package-manager paths, URL policy), an
  integration test against a fake release server on 127.0.0.1
  (`tests/self_update_cli_test.rs`), and `scripts/test_install_sh.py` running the script
  against `http.server` (OS/arch detection, checksum mismatch, version pin, dry run, no
  release, HTTPS-only).

## Alternatives

- **Shelling out to `curl`** from `cwk self-update`: no dependencies, but `curl` is missing on
  Windows and minimal images, and its behaviour varies; rejected.
- **`self_update` / `axoupdater` crates**: more features (installers, receipts) and far more
  dependencies; rejected for size and control over verification.
- **cargo-dist**: generates installers and updaters, but replaces `release.yml`'s packaging
  (licence files, desktop bundles); not now.
