#!/usr/bin/env bash
# Builds, tests and smoke-runs the Linux desktop app in Docker, for machines without
# webkit2gtk (docs/desktop.md). Needs web/dist (`make web`) and Docker.
#
#   scripts/desktop-docker.sh [check|bundle|smoke|all|clean]   (default: all)
#
# check: rustfmt, clippy (pedantic, warnings as errors), unit tests; bundle: the .deb and
# AppImage (lists them, checks the .deb's contents); smoke: starts the release binary under
# Xvfb with the hello.cwk fixture (CWK_DESKTOP_SMOKE=1): passes when the page loaded the wasm
# module and opened the file. All steps run in one throw-away container: cargo's registry and
# target dir live inside it and vanish with it, so the host keeps only desktop/dist and
# desktop/gen. The release profile is relaxed here (thin LTO, 16 codegen units) to build in
# minutes; CI builds the shipped installers with the full profile. Set CWK_DESKTOP_OUT=DIR to
# copy the bundles out. `clean` removes the image.
set -euo pipefail
cd "$(dirname "$0")/.."

image=cwk-desktop-build
step=${1:-all}
tauri_cli=2.13.1

if [ "$step" = clean ]; then
    docker image rm -f "$image" >/dev/null 2>&1 || true
    exit 0
fi

docker build -q -t "$image" -f - . <<'EOF' >/dev/null
FROM rust:1-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
      libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev patchelf \
      xvfb xauth file nodejs npm python3 dbus-x11 \
    && rm -rf /var/lib/apt/lists/* && rustup component add rustfmt clippy
EOF

check="make desktop-check"
bundle="(cd desktop && npx --yes @tauri-apps/cli@$tauri_cli build --bundles deb,appimage) \
    && ls -l \$CARGO_TARGET_DIR/release/bundle/deb/*.deb \$CARGO_TARGET_DIR/release/bundle/appimage/*.AppImage \
    && dpkg -c \$CARGO_TARGET_DIR/release/bundle/deb/*.deb | grep -E 'bin/cwk-desktop|applications|mime/packages' \
    && if [ -d /out ]; then cp \$CARGO_TARGET_DIR/release/bundle/deb/*.deb \$CARGO_TARGET_DIR/release/bundle/appimage/*.AppImage /out/; fi"
smoke="(cd desktop && cargo build --release --locked --quiet) && CWK_DESKTOP_SMOKE=1 \
    xvfb-run -a \$CARGO_TARGET_DIR/release/cwk-desktop crates/clarisworks/tests/fixtures/hello.cwk \
    && echo 'smoke run passed'"
case "$step" in
    check) script=$check ;;
    bundle) script="scripts/build-desktop-frontend.sh && $bundle" ;;
    smoke) script="scripts/build-desktop-frontend.sh && $smoke" ;;
    all) script="$check && $bundle && $smoke" ;;
    *)
        echo "unknown step $step (check, bundle, smoke, all, clean)" >&2
        exit 2
        ;;
esac

out=()
if [ -n "${CWK_DESKTOP_OUT:-}" ]; then
    mkdir -p "$CWK_DESKTOP_OUT"
    out=(-v "$(cd "$CWK_DESKTOP_OUT" && pwd):/out")
fi
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_HOME=/tmp/cargo \
    -e CARGO_TARGET_DIR=/tmp/target -e npm_config_cache=/tmp/npm -e CARGO_INCREMENTAL=0 \
    -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_TEST_DEBUG=0 -e APPIMAGE_EXTRACT_AND_RUN=1 \
    -e CARGO_PROFILE_RELEASE_LTO=thin -e CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
    ${out[@]+"${out[@]}"} -v "$PWD:/src" -w /src "$image" bash -c "$script"
