#!/usr/bin/env bash
# Builds the static web viewer into web/dist (docs/web-viewer.md, ADR 0032): the wasm module
# (cargo profile wasm-web), its JavaScript glue (wasm-bindgen --target web, at the version
# in Cargo.lock), wasm-opt -Oz when it is installed, and the page's own files. Prints sizes.
set -euo pipefail
cd "$(dirname "$0")/.."

out=web/dist
profile="wasm-web"
wasm=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/$profile/clarisworks_wasm.wasm
wasm_opt=${WASM_OPT:-wasm-opt}

want=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
have=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}' || true)
if [ "$want" != "$have" ]; then
    echo "need wasm-bindgen-cli $want (found '${have:-none}'):" >&2
    echo "  cargo install --locked wasm-bindgen-cli --version $want" >&2
    exit 1
fi

cargo build --quiet --locked -p clarisworks-wasm --target wasm32-unknown-unknown --profile "$profile"
rm -rf "$out"
mkdir -p "$out/pkg" "$out/lib"
wasm-bindgen --target web --no-typescript --out-dir "$out/pkg" "$wasm"

module="$out/pkg/clarisworks_wasm_bg.wasm"
if command -v "$wasm_opt" >/dev/null; then
    "$wasm_opt" -Oz --strip-debug --strip-producers "$module" -o "$module.opt"
    mv "$module.opt" "$module"
else
    echo "note: $wasm_opt not found; the module is not post-optimised (docs/web-viewer.md)" >&2
fi

cp web/src/index.html web/src/style.css web/src/pages.css web/src/app.js web/src/worker.js web/src/embed.js "$out/"
cp web/src/lib/*.js "$out/lib/"
# "try a sample" (ADR 0050): the synthetic fixture the test builder makes, never a corpus file.
cp crates/clarisworks/tests/fixtures/sample.cwk "$out/sample.cwk"
# The module embeds the Liberation fonts and Rust crates: their licences travel with it.
cp LICENSE NOTICE "$out/"
cp crates/clarisworks-render/fonts/LICENSE-OFL-1.1.txt "$out/LICENSE-OFL-1.1-fonts.txt"
python3 tools/licenses/third_party.py "$out/THIRD-PARTY-LICENSES.md"

echo "web/dist:"
for file in "$module" "$out/pkg/clarisworks_wasm.js" "$out"/*.js "$out"/*.html "$out"/*.css; do
    bytes=$(wc -c <"$file")
    gzipped=$(gzip -9 -c "$file" | wc -c)
    printf '  %-40s %9d bytes  %9d gzipped\n' "${file#"$out"/}" "$bytes" "$gzipped"
done
total=$(du -sb "$out" | cut -f1)
echo "  total $total bytes"
