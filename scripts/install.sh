#!/bin/sh
# Installs the latest released `cwk` (ADR 0055, docs/install.md). Read it before running:
#   curl -fsSL https://raw.githubusercontent.com/jedi4ever/clarisworks-rs/main/scripts/install.sh | sh
#   curl -fsSL .../install.sh | sh -s -- --version v0.1.0 --dir ~/bin --dry-run
# The archive is checked against the release's SHA256SUMS before anything is installed; a
# missing entry or a mismatch stops the script. HTTPS only. It never runs a download as root.
# Environment: CWK_VERSION, CWK_INSTALL_DIR, CWK_DRY_RUN=1, CWK_VERIFY_ATTESTATION=1;
# CWK_API_URL / CWK_DOWNLOAD_URL / CWK_INSTALL_OS / CWK_INSTALL_ARCH are for tests and mirrors.
set -eu

repo=jedi4ever/clarisworks-rs
api=${CWK_API_URL:-https://api.github.com}
download=${CWK_DOWNLOAD_URL:-https://github.com}
version=${CWK_VERSION:-latest}
dir=${CWK_INSTALL_DIR:-$HOME/.local/bin}
dry_run=${CWK_DRY_RUN:-0}
use_sudo=0
attest=${CWK_VERIFY_ATTESTATION:-0}
source_hint="build from source: cargo install --locked --git https://github.com/$repo cwk-cli"

say() { printf 'cwk-install: %s\n' "$*"; }
fail() { printf 'cwk-install: error: %s\n' "$*" >&2; exit 1; }

usage() {
    cat <<EOF
Usage: install.sh [--version vX.Y.Z] [--dir DIR] [--sudo] [--dry-run] [--verify-attestation]
  --version TAG   Install this release (default: the latest; env CWK_VERSION)
  --dir DIR       Install into DIR (default: ~/.local/bin; env CWK_INSTALL_DIR)
  --sudo          Use sudo for the final copy only (e.g. --dir /usr/local/bin)
  --dry-run       Download and verify, print what would be installed, change nothing
  --verify-attestation  Also check GitHub's build provenance with 'gh attestation verify'
EOF
}

while [ $# -gt 0 ]; do
    case $1 in
        --version) [ $# -ge 2 ] || fail "--version needs a tag"; version=$2; shift ;;
        --dir) [ $# -ge 2 ] || fail "--dir needs a folder"; dir=$2; shift ;;
        --sudo) use_sudo=1 ;;
        --dry-run) dry_run=1 ;;
        --verify-attestation) attest=1 ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; fail "unknown option '$1'" ;;
    esac
    shift
done

# https://, or http:// to the loopback address only (the tests' fake release server).
check_url() {
    case $1 in
        https://*) proto='=https' ;;
        http://127.0.0.1:* | http://127.0.0.1/* | http://localhost:* | http://localhost/*) proto='=http' ;;
        *) fail "refusing a non-HTTPS address: $1" ;;
    esac
}

# fetch URL FILE: prints the HTTP status (000 when the server could not be reached).
fetch() {
    check_url "$1"
    curl --proto "$proto" --proto-redir "$proto" --tlsv1.2 -sSL --retry 2 \
        -H 'User-Agent: cwk-install' -o "$2" -w '%{http_code}' "$1" || printf ' curl failed'
}

os=${CWK_INSTALL_OS:-$(uname -s)}
arch=${CWK_INSTALL_ARCH:-$(uname -m)}
platform() {
    case $os in
        Linux)
            case $arch in
                x86_64 | amd64) echo linux-x86_64 ;;
                aarch64 | arm64) echo linux-aarch64 ;;
                *) fail "no cwk build for Linux $arch; $source_hint" ;;
            esac ;;
        Darwin) echo macos-universal ;;
        MINGW* | MSYS* | CYGWIN* | Windows_NT)
            fail "no Windows command-line build is released yet: use the desktop installer from \
https://github.com/$repo/releases, or $source_hint" ;;
        *) fail "no cwk build for $os $arch; $source_hint" ;;
    esac
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | cut -d' ' -f1
    else fail "need sha256sum or shasum to verify the download"
    fi
}

command -v curl >/dev/null 2>&1 || fail "needs curl"
command -v tar >/dev/null 2>&1 || fail "needs tar"
target=$(platform)
work=$(mktemp -d "${TMPDIR:-/tmp}/cwk-install.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

if [ "$version" = latest ]; then
    status=$(fetch "$api/repos/$repo/releases/latest" "$work/release.json")
    case $status in
        200) ;;
        404) fail "no cwk release has been published yet (https://github.com/$repo/releases); $source_hint" ;;
        *) fail "could not ask GitHub for the latest release (HTTP $status)" ;;
    esac
    version=$(sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$work/release.json" | head -n 1)
    [ -n "$version" ] || fail "the release metadata has no tag_name"
fi
case $version in
    v[0-9]*) ;;
    [0-9]*) version=v$version ;;
    *) fail "not a release tag: '$version' (expected vX.Y.Z)" ;;
esac
say "release $version, platform $target"

archive=cwk-$version-$target.tar.gz
base=$download/$repo/releases/download/$version
status=$(fetch "$base/SHA256SUMS" "$work/SHA256SUMS")
case $status in
    200) ;;
    404) fail "release $version not found, or it has no SHA256SUMS (https://github.com/$repo/releases)" ;;
    *) fail "could not download SHA256SUMS (HTTP $status)" ;;
esac
expected=$(awk -v f="$archive" '{n=$2; sub(/^\*/, "", n); sub(/^\.\//, "", n); if (n == f) print tolower($1)}' "$work/SHA256SUMS" | head -n 1)
if [ -z "$expected" ]; then
    have=$(sed -n 's/.*\(cwk-v[^ ]*\.tar\.gz\)$/\1/p' "$work/SHA256SUMS" | tr '\n' ' ')
    fail "release $version has no $archive (archives: ${have:-none}); $source_hint"
fi

say "downloading $base/$archive"
status=$(fetch "$base/$archive" "$work/$archive")
[ "$status" = 200 ] || fail "could not download $archive (HTTP $status)"
actual=$(sha256 "$work/$archive")
[ "$actual" = "$expected" ] || fail "checksum mismatch for $archive: expected $expected, got $actual; nothing was installed"
say "verified sha256 $actual (SHA256SUMS)"

if [ "$attest" = 1 ]; then
    command -v gh >/dev/null 2>&1 || fail "--verify-attestation needs the GitHub CLI (gh)"
    gh attestation verify "$work/$archive" --repo "$repo" || fail "attestation check failed"
    say "verified build provenance (gh attestation verify)"
fi

tar -xzf "$work/$archive" -C "$work"
binary=$work/cwk-$version-$target/cwk
[ -f "$binary" ] || fail "$archive holds no cwk-$version-$target/cwk"
dest=$dir/cwk

if [ "$dry_run" = 1 ]; then
    say "dry run: would install $archive's cwk as $dest (nothing changed)"
    exit 0
fi

run() { if [ "$use_sudo" = 1 ]; then say "sudo $*"; sudo "$@"; else "$@"; fi; }
run mkdir -p "$dir"
# A temporary name in the target folder, then a rename: a running cwk is never half-written.
run cp "$binary" "$dir/.cwk.install.$$"
run chmod 755 "$dir/.cwk.install.$$"
run mv -f "$dir/.cwk.install.$$" "$dest"
say "installed $dest"

if [ "$os" = Darwin ]; then
    if command -v xattr >/dev/null 2>&1 && xattr -p com.apple.quarantine "$dest" >/dev/null 2>&1; then
        run xattr -d com.apple.quarantine "$dest"
        say "cleared macOS quarantine on $dest only (the binary is ad-hoc signed, not notarised)"
    fi
fi

"$dest" --version | head -n 1 | sed 's/^/cwk-install: runs: /'
case ":$PATH:" in
    *":$dir:"*) ;;
    *) say "note: $dir is not on your PATH; add: export PATH=\"$dir:\$PATH\"" ;;
esac
