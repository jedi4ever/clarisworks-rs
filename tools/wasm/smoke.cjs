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
const svg = cwk.renderSvg(header, "auto");
assert.ok(Array.isArray(svg) && svg.length === 1 && svg[0].startsWith("<svg "));
// The static web viewer's API (ADR 0032): one parse, every tab.
const viewer = new cwk.ViewerDocument(header, "letter.cwk");
viewer.setClock(2026, 7, 3, 9, 5, 0);
assert.strictEqual(JSON.parse(viewer.summaryJson()).kind, "WordProcessing");
assert.ok(viewer.html("auto", true).includes('class="page"'));
assert.ok(viewer.html("auto", false).includes('class="page"'));
assert.strictEqual(viewer.text("auto"), "");
assert.strictEqual(new TextDecoder().decode(viewer.pdf("auto").subarray(0, 5)), "%PDF-");
assert.deepStrictEqual(viewer.svg("auto"), svg);
assert.strictEqual(viewer.tables("auto").length, 0);
assert.strictEqual(viewer.pictures().length, 0);
assert.throws(() => viewer.text("ebcdic"), /unknown encoding/);
// The page grid's and info pane's calls (ADR 0060).
assert.strictEqual(viewer.pageCount("auto"), 1);
assert.strictEqual(viewer.pageSvg("auto", 1), svg[0]);
assert.throws(() => viewer.pageSvg("auto", 2), /no page 2/);
assert.strictEqual(JSON.parse(viewer.documentInfo("auto")).pages, 1);
assert.throws(() => viewer.documentInfo("ebcdic"), /unknown encoding/);
// Word and Excel (ADR 0078): a ZIP package; no tables, no workbook.
assert.strictEqual(new TextDecoder().decode(viewer.docx("auto").subarray(0, 2)), "PK");
assert.throws(() => viewer.xlsx("auto"), /no spreadsheet or database/);
assert.throws(() => new cwk.ViewerDocument(new Uint8Array([1, 2, 3]), "x"), /truncated/);
assert.ok(cwk.ViewerDocument.maxFileBytes() >= 100 * 1024 * 1024);
viewer.free();
console.log("wasm smoke test passed");
