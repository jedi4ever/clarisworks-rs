// Smoke test for the WebAssembly build, run by `make wasm-smoke`.
// Builds a minimal AppleWorks 6 header in memory and checks every export.
const assert = require("node:assert");
const cwk = require(process.argv[2]);

const header = new Uint8Array(300);
header[0] = 6;
header.set([0x42, 0x4f, 0x42, 0x4f], 4); // "BOBO"
header[278] = 1; // word processing

const doc = JSON.parse(cwk.parseToJson(header));
assert.deepStrictEqual(doc.header, { generation: "AppleWorks6", generation_byte: 6, kind: "WordProcessing" });
assert.strictEqual(cwk.plainText(header, "mac-roman"), "");
assert.strictEqual(cwk.plainText(header, "auto"), "");
assert.throws(() => cwk.parseToJson(new Uint8Array([1, 2, 3])), /truncated/);
const pdf = cwk.renderPdf(header, "mac-roman");
assert.ok(pdf instanceof Uint8Array);
assert.strictEqual(new TextDecoder().decode(pdf.subarray(0, 5)), "%PDF-");
assert.strictEqual(cwk.renderMarkdown(header, "auto"), "");
console.log("wasm smoke test passed");
