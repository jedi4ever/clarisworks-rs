# 0058. Docker image and Homebrew tap

Status: accepted (2026-12-30). Builds on [ADR 0020](0020-macos-builds.md) (release builds),
[ADR 0043](0043-desktop-app-tauri-around-the-static-viewer.md) (desktop app) and
[ADR 0055](0055-install-script-and-self-update.md) (install script, self-update).

## Context

The maintainer asked for a Docker image and a Homebrew tap, ready for the first `v*` tag (none
has been pushed yet). `release.yml` already builds a static musl `cwk` for Linux x86_64, a
macOS universal binary and the desktop installers, and publishes them with `SHA256SUMS` and
build provenance. There was no Linux ARM archive, although `scripts/install.sh` and `cwk
self-update` already asked for `cwk-<tag>-linux-aarch64.tar.gz`. Rules: nothing runs on
branch pushes or PRs; secrets only where needed; actions from outside GitHub pinned by
commit; permissive licences; reproducible builds.

## Decision

1. **Linux aarch64 archive.** The `linux` job becomes a matrix: x86_64 on `ubuntu-latest`,
   aarch64 on `ubuntu-24.04-arm` (GitHub's arm64 runner, free for public repositories), both
   native, same musl toolchain (`musl-tools`; `CC_aarch64_unknown_linux_musl=musl-gcc`), unit
   tests and a PDF smoke test on each. The install script and self-update needed no change.
   `scripts/build-linux-musl.sh aarch64` cross-builds the same with cargo-zigbuild.
2. **Container image `ghcr.io/jedi4ever/clarisworks-rs`**, `linux/amd64` + `linux/arm64`.
   Final stage `gcr.io/distroless/static-debian13:nonroot` (pinned by digest): CA
   certificates and time zones for `self-update --check` and date fields, no shell, user
   65532, `WORKDIR /data`, `ENTRYPOINT ["cwk"]`, OCI labels (source, licence MIT, version,
   revision), the licence files in `/usr/share/doc/cwk/`. The binary comes from one of two
   stages, `--build-arg CWK_BINARY=`:
   - `source` (default, `docker build .`): `cargo build --release --locked` on
     `rust:1.101-alpine3.23` (musl, static by default), for the build machine's architecture;
   - `prebuilt` (the release): `scripts/docker-context.sh` unpacks the two Linux archives
     into a named build context, so the image holds the same, already attested bytes as the
     archives, built natively per architecture. No QEMU, no second LTO build (the `source`
     stage takes about 5 minutes on 8 cores).
   Measured: 9.7 MB compressed (what `docker pull` downloads), 20 MB unpacked, of which
   17.2 MB is `cwk` (x86_64).
   Distroless over `scratch`: 2 MB for certificates, `/etc/passwd` and tzdata.
3. **`docker` job** (tags only, after `publish`): tags `vX.Y.Z`, `X.Y` and `latest` (the last
   two not for pre-releases; `docker/metadata-action`), `docker/build-push-action` with
   BuildKit provenance (`mode=max`) and an SBOM, then `actions/attest-build-provenance` pushed
   to the registry (`gh attestation verify oci://…`), then a pull-and-run smoke test. Only this
   job has `packages: write`. Docker actions are pinned by commit SHA.
4. **Self-update inside the image** is refused: the image sets `CWK_CONTAINER_IMAGE`, and
   `cwk self-update` then answers "update it with docker pull …:latest" (`--check` still
   reports). The binary is read-only for user 65532 anyway; the message says what to do.
5. **`cwk serve` in a container** binds `0.0.0.0` inside it, which needs `--allow-any-host`
   (the server's own guard stays). The docs publish the port on `127.0.0.1` only and mount
   the documents read-only: the server has no login, and reads only below `--root`.
6. **Homebrew tap `jedi4ever/homebrew-tap`**: `Formula/cwk.rb` (the macOS universal binary
   on macOS, the static Linux binary for Intel/ARM Linuxbrew; `test do` runs `cwk --version`
   and converts `hello.cwk`, which the archives now carry) and `Casks/clarisworks-viewer.rb`
   (the `.dmg`; caveats explain Gatekeeper, since the app is ad-hoc signed, not notarised).
   Both come from templates in `packaging/homebrew/` filled by `scripts/homebrew_tap.py` with
   the version and the digests read from the release's `SHA256SUMS` (a missing entry is an
   error, so the tap never points at an unchecked file). The `homebrew` job (final releases
   only) clones the tap with the `HOMEBREW_TAP_TOKEN` secret, regenerates both files and
   pushes a commit; without the secret it leaves a notice and succeeds. Binary formulae, not
   source builds: the same tested archives everywhere, no Rust toolchain for users.

## Consequences

- One-time setup by the maintainer (docs/install.md): create the tap repository, a
  fine-grained token for it as `HOMEBREW_TAP_TOKEN`, and after the first image push make the
  GHCR package public.
- `make check` parses the generated Ruby with `ruby -c` when Ruby is installed (no Homebrew
  in CI before a release); the check above with real Homebrew was by hand.
- Checked locally (tatoine): both stages build; the image runs as 65532, converts a fixture to
  PDF, serves it (index 200, traversal 404); the multi-arch OCI index has amd64 and arm64
  images (ELF machine 62 and 183) plus provenance/SBOM attestation manifests; the generated
  formula installs and passes `brew test`, `brew style` and `brew audit --strict` in
  Linuxbrew (`homebrew/brew`), the cask passes `brew audit`. Not run: the arm64 binary (no
  arm64 machine or QEMU here; GitHub's arm64 runner runs its tests), the cask on a Mac.
- A new platform means a template line, a `FILES` entry in `homebrew_tap.py`, a
  `docker-context.sh` pair and a matrix row.
