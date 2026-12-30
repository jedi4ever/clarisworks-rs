// Times open + render-PDF in the WebAssembly module (Node build of the wasm-web profile), for
// comparison with the native `cwk pdf` (ADR 0043: is a native desktop backend worth it?).
//
//   wasm-bindgen --target nodejs --out-dir OUT target/wasm32-unknown-unknown/wasm-web/clarisworks_wasm.wasm
//   node tools/wasm/bench.cjs OUT/clarisworks_wasm.js RUNS FILE...
//
// Prints one tab-separated line per file: bytes, median parse ms, median pdf ms, total, name.
const fs = require("node:fs");
const path = require("node:path");

const [modulePath, runsText, ...files] = process.argv.slice(2);
const cwk = require(path.resolve(modulePath));
const runs = Number(runsText) || 5;
const median = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];

for (const file of files) {
  const bytes = fs.readFileSync(file);
  const parse = [];
  const pdf = [];
  for (let i = 0; i < runs; i += 1) {
    const t0 = performance.now();
    const doc = new cwk.ViewerDocument(bytes, path.basename(file));
    const t1 = performance.now();
    doc.pdf("auto");
    const t2 = performance.now();
    doc.free();
    parse.push(t1 - t0);
    pdf.push(t2 - t1);
  }
  const p = median(parse);
  const r = median(pdf);
  console.log([bytes.length, p.toFixed(1), r.toFixed(1), (p + r).toFixed(1), path.basename(file)].join("\t"));
}
