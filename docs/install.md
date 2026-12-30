# Installing `cwk`

Ways to get the command-line tool, newest first in convenience. Decision and trade-offs:
[ADR 0055](adrs/0055-install-script-and-self-update.md).

> [!NOTE]
> The install script and `cwk self-update` download GitHub Release assets, so they work once
> the first `v*` release is published. Until then both stop with "no cwk release has been
> published yet"; build from source instead.

## 1. The install script (macOS, Linux x86_64)

```sh
curl -fsSL https://raw.githubusercontent.com/jedi4ever/clarisworks-rs/main/scripts/install.sh | sh
```

Read [scripts/install.sh](../scripts/install.sh) first if you pipe it to a shell; it is short.
It picks the archive for your system (`cwk-<tag>-macos-universal.tar.gz` for any Mac,
`cwk-<tag>-linux-x86_64.tar.gz` for 64-bit Intel/AMD Linux; the static binary runs on any
distribution), checks it, and installs `cwk` into `~/.local/bin`.

| Option | Environment | Meaning |
|---|---|---|
| `--version v0.1.0` | `CWK_VERSION` | a given release instead of the latest |
| `--dir DIR` | `CWK_INSTALL_DIR` | install into `DIR` (default `~/.local/bin`) |
| `--sudo` | | use `sudo` for the final copy only, e.g. with `--dir /usr/local/bin` |
| `--dry-run` | `CWK_DRY_RUN=1` | download and verify, print what would happen, change nothing |
| `--verify-attestation` | `CWK_VERIFY_ATTESTATION=1` | also check GitHub's build provenance (needs `gh`) |

Options go after `sh -s --`:

```sh
curl -fsSL https://raw.githubusercontent.com/jedi4ever/clarisworks-rs/main/scripts/install.sh \
  | sh -s -- --version v0.1.0 --dir ~/bin --dry-run
```

It prints each step, uses HTTPS only (also for redirects), downloads as you, never as root,
and installs through a temporary file and a rename. On macOS it removes the
`com.apple.quarantine` attribute from the installed `cwk` only, when it is set, and says so
(the binary is ad-hoc signed, not notarised). Linux on ARM (`aarch64`) and Windows have no
command-line archive yet: the script says so and points to the options below.

## 2. `cwk self-update`

```sh
cwk self-update --check   # is there a newer release?
cwk self-update           # install it over the running cwk (alias: cwk update)
```

It asks `api.github.com` for the latest release, compares versions (semver: `0.2.0-rc.1` is
older than `0.2.0`), downloads this platform's archive and `SHA256SUMS`, verifies, and swaps
the binary: the new file is written next to the old one and renamed over it, so a failure
leaves the old `cwk` in place. Copies a package manager owns (Homebrew, `/usr/bin`, Nix, snap,
`cargo install` in `~/.cargo/bin`) are refused with the command that updates them instead.
On Windows the running `cwk.exe` is renamed to `cwk.exe.old` first.

It is a cargo feature, `self-update`, on by default for the CLI. `cargo build --release -p
cwk-cli --no-default-features` builds a `cwk` without any networking code; its
`self-update` only says how to update. The library and WebAssembly crates never include it.

## 3. A release archive by hand

From <https://github.com/jedi4ever/clarisworks-rs/releases>, download the archive and
`SHA256SUMS`, then:

```sh
grep cwk-v0.1.0-linux-x86_64.tar.gz SHA256SUMS | sha256sum -c -   # macOS: shasum -a 256 -c
tar xzf cwk-v0.1.0-linux-x86_64.tar.gz
install -m 755 cwk-v0.1.0-linux-x86_64/cwk ~/.local/bin/cwk
```

On a Mac see [building.md](building.md#on-a-mac-installing-a-downloaded-binary) for the
quarantine attribute.

## 4. From source

```sh
cargo install --locked --git https://github.com/jedi4ever/clarisworks-rs cwk-cli
```

Rust 1.95 or newer; any platform Rust supports, including Windows and Linux on ARM. Update by
running it again with `--force`. Release-style builds: [building.md](building.md).

## 5. The desktop app

Installers for macOS (`.dmg`), Linux (`.deb`, AppImage) and Windows (`.msi`, setup `.exe`) are
on the same releases page: [desktop.md](desktop.md). They contain the viewer, not `cwk`.

## How verification works

1. `release.yml`'s `publish` job writes `SHA256SUMS` (`sha256sum` of every release file) and
   uploads it with the files, in the same job that creates the release.
2. The script and `cwk self-update` fetch `SHA256SUMS` and the archive over HTTPS from
   GitHub, compute the archive's SHA-256 and compare. An archive not listed, or a different
   digest, stops them before anything is unpacked or installed ("fail closed").
3. The `publish` job also records a [build provenance attestation][attest] for every file.
   `--verify-attestation` (or by hand: `gh attestation verify cwk-….tar.gz --repo
   jedi4ever/clarisworks-rs`) checks that the archive was built by this repository's
   workflow, which also protects against a tampered release where the checksum file was
   replaced too.

The checksum proves the download matches what the release lists; the attestation proves who
built it. `cwk self-update` checks the checksum only (no `gh` needed).

[attest]: https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations
