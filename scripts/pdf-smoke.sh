#!/usr/bin/env bash
# Renders a few corpus files with `cwk pdf` and checks each output is a PDF.
# Skips (exit 0) when the corpus has not been fetched (`make corpus`).
# With poppler's pdftotext installed it also checks a word of the body text is in the PDF.
set -euo pipefail

corpus=corpus/files
out=target/pdf-smoke
if [ ! -d "$corpus" ]; then
    echo "pdf-smoke: no corpus (run make corpus); skipped"
    exit 0
fi
cargo build --quiet --release -p cwk-cli
mkdir -p "$out"

# file|word expected in the rendered text
samples=(
    "teacurran/alice_6.2.9_osx.cwk|Alice"
    "teacurran/brownfoxstyle_6.2.9_osx.cwk|fox"
    "teacurran/lorem_6.2.9_osx.cwk|Lorem"
    "teacurran/drawing_6.2.9_osx.cwk|"
    "dexvert/CSTReferralForm.cwk|Referral"
)

failures=0
for sample in "${samples[@]}"; do
    file="$corpus/${sample%%|*}"
    word="${sample#*|}"
    [ -f "$file" ] || { echo "skip $file (missing)"; continue; }
    pdf="$out/$(basename "$file").pdf"
    ./target/release/cwk pdf --out "$pdf" "$file"
    if [ "$(head -c 5 "$pdf")" != "%PDF-" ]; then
        echo "FAIL $file: not a PDF"
        failures=$((failures + 1))
    elif [ -n "$word" ] && command -v pdftotext >/dev/null; then
        # Read the whole text first: grep -q exiting early would SIGPIPE pdftotext.
        text=$(pdftotext "$pdf" -)
        if ! grep -qi "$word" <<<"$text"; then
            echo "FAIL $file: '$word' not in the PDF text"
            failures=$((failures + 1))
        fi
    fi
done
echo "pdf-smoke: ${#samples[@]} files, $failures failures (output in $out)"
[ "$failures" -eq 0 ]
