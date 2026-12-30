#!/usr/bin/env bash
# Browser end-to-end tests (ADR 0053, docs/testing.md): the Rust WebDriver tests in
# crates/e2e against web/dist and `cwk serve`, then the wasm exports in headless Chrome
# (wasm-bindgen-test). Needs `make web` first (`make e2e` does it), chromedriver matching
# the Chrome it drives, and wasm-bindgen-test-runner (wasm-bindgen-cli at the Cargo.lock
# version). Environment:
#   CHROMEDRIVER  chromedriver binary (default: chromedriver on PATH)
#   CHROME        Chrome / Chrome for Testing binary (default: the one chromedriver finds)
#   E2E_THREADS   browser tests at once (default 4)
set -euo pipefail
cd "$(dirname "$0")/.."

chromedriver=${CHROMEDRIVER:-$(command -v chromedriver || true)}
if [ -z "$chromedriver" ] || [ ! -x "$chromedriver" ]; then
    echo "e2e: no chromedriver; set CHROMEDRIVER or put it on PATH (docs/testing.md)" >&2
    exit 1
fi
if [ -n "${CHROME:-}" ] && [ ! -x "$CHROME" ]; then
    echo "e2e: CHROME=$CHROME is not an executable" >&2
    exit 1
fi
if [ ! -f web/dist/index.html ]; then
    echo "e2e: web/dist is not built; run make web (or make e2e)" >&2
    exit 1
fi
if ! command -v wasm-bindgen-test-runner >/dev/null; then
    echo "e2e: no wasm-bindgen-test-runner; cargo install --locked wasm-bindgen-cli (Cargo.lock version)" >&2
    exit 1
fi
echo "e2e: $("$chromedriver" --version)"
[ -n "${CHROME:-}" ] && echo "e2e: $("$CHROME" --version)"
export CHROMEDRIVER=$chromedriver

# The cwk binary the `cwk serve` test starts (next to the test binaries).
cargo build --quiet --locked -p cwk-cli
CWK_E2E=1 cargo test --locked -p e2e -- --test-threads="${E2E_THREADS:-4}"

# wasm-bindgen-test-runner reads the browser's capabilities from a webdriver.json.
caps=$(mktemp "${TMPDIR:-/tmp}/cwk-e2e-webdriver.XXXXXX")
trap 'rm -f "$caps"' EXIT
binary=""
[ -n "${CHROME:-}" ] && binary="\"binary\": \"$CHROME\","
printf '{"goog:chromeOptions": {%s "args": ["--headless=new", "--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"]}}\n' \
    "$binary" >"$caps"
cargo clippy --quiet --locked -p clarisworks-wasm --target wasm32-unknown-unknown --tests -- -D warnings
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner WASM_BINDGEN_TEST_WEBDRIVER_JSON=$caps \
    cargo test --locked -p clarisworks-wasm --target wasm32-unknown-unknown --test browser_test
echo "e2e: all browser tests passed"
