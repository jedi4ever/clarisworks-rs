// The page grid, the info pane's facts and the page in the address (ADR 0060).
import { test } from "node:test";
import assert from "node:assert/strict";
import { clampPage, columnsOf, gridStep, pageHref } from "../src/lib/page-url.js";
import { factRows, kindName, margins, pageSize, paperName } from "../src/lib/facts.js";
import { keyAction } from "../src/lib/keys.js";
import { gotoRequest } from "../src/lib/messages.js";
import { viewerParams } from "../src/lib/params.js";

const plain = { typing: false, modifier: false, helpOpen: false, gridOpen: false, paneOpen: false };

test("the page goes into ?page= and keeps src, view, embed and the hash", () => {
  const src = "https://example.com/v/?src=https%3A%2F%2Fraw.example.com%2Fa.cwk&view=pdf&embed=1#x";
  const seven = pageHref(src, 7);
  const params = new URL(seven).searchParams;
  assert.equal(params.get("page"), "7");
  assert.equal(params.get("src"), "https://raw.example.com/a.cwk");
  assert.equal(params.get("view"), "pdf");
  assert.equal(params.get("embed"), "1");
  assert.equal(new URL(seven).hash, "#x");
  assert.equal(viewerParams(new URL(seven).search).page, 7);
  assert.equal(pageHref(pageHref(src, 3), 9), pageHref(src, 9));
  assert.equal(new URL(pageHref(seven, 1)).searchParams.has("page"), false);
  assert.equal(new URL(pageHref(seven, null)).searchParams.has("page"), false);
  assert.equal(new URL(pageHref("https://example.com/", 1)).search, "");
});

test("a page past the end is clamped with a notice; no count keeps it", () => {
  assert.deepEqual(clampPage(2, 5), { page: 2, note: null });
  assert.deepEqual(clampPage(9, 3), { page: 3, note: "page 9 is past the end (the document has 3 pages): showing page 3" });
  assert.match(clampPage(4, 1).note, /has 1 page\)/);
  assert.deepEqual(clampPage(9, null), { page: 9, note: null });
  assert.deepEqual(clampPage(0, 4), { page: 1, note: null });
  assert.deepEqual(clampPage(null, 4), { page: 1, note: null });
});

test("arrow keys move the grid focus by cells and rows, clamped", () => {
  assert.equal(gridStep(0, "ArrowRight", 4, 10), 1);
  assert.equal(gridStep(0, "ArrowLeft", 4, 10), 0);
  assert.equal(gridStep(1, "ArrowDown", 4, 10), 5);
  assert.equal(gridStep(8, "ArrowDown", 4, 10), 9);
  assert.equal(gridStep(5, "ArrowUp", 4, 10), 1);
  assert.equal(gridStep(5, "Home", 4, 10), 0);
  assert.equal(gridStep(5, "End", 4, 10), 9);
  assert.equal(gridStep(0, "PageDown", 2, 10), 6);
  assert.equal(gridStep(0, "Enter", 4, 10), null);
  assert.equal(gridStep(0, "ArrowRight", 4, 0), null);
  assert.equal(gridStep(2, "ArrowDown", 0, 10), 3);
});

test("columns are the cells of the first row", () => {
  const cells = [0, 0, 0, 120, 120].map((offsetTop) => ({ offsetTop }));
  assert.equal(columnsOf(cells), 3);
  assert.equal(columnsOf([]), 1);
});

test("g grid, i pane, n/p pages; Esc closes help, then grid, then pane", () => {
  assert.deepEqual(keyAction("g", plain), { type: "grid" });
  assert.deepEqual(keyAction("G", plain), { type: "grid" });
  assert.deepEqual(keyAction("i", plain), { type: "pane" });
  assert.deepEqual(keyAction("n", plain), { type: "page", step: 1 });
  assert.deepEqual(keyAction("p", plain), { type: "page", step: -1 });
  assert.deepEqual(keyAction("Escape", { ...plain, helpOpen: true, gridOpen: true }), { type: "close-help" });
  assert.deepEqual(keyAction("Escape", { ...plain, gridOpen: true, paneOpen: true }), { type: "grid" });
  assert.deepEqual(keyAction("Escape", { ...plain, paneOpen: true }), { type: "pane" });
  assert.equal(keyAction("Escape", plain), null);
  assert.equal(keyAction("g", { ...plain, typing: true }), null);
});

test("a goto message has exactly type and a whole page number", () => {
  assert.equal(gotoRequest({ type: "clarisworks:goto", page: 4 }), 4);
  for (const bad of [{ type: "clarisworks:goto", page: 0 }, { type: "clarisworks:goto", page: 1.5 },
    { type: "clarisworks:goto", page: "4" }, { type: "clarisworks:goto", page: 100001 },
    { type: "clarisworks:goto", page: 2, extra: 1 }, { type: "clarisworks:open", page: 2 }, null, [], "goto"]) {
    assert.equal(gotoRequest(bad), null, JSON.stringify(bad));
  }
});

test("paper names, sizes and margins", () => {
  assert.equal(paperName(612, 792), "US Letter");
  assert.equal(paperName(842, 595), "A4, landscape");
  assert.equal(paperName(500, 500), null);
  const page = { width_pt: 612, height_pt: 792, margins: { top: 36, left: 54, bottom: 36, right: 54.25 } };
  assert.equal(pageSize(page), "612 × 792 pt (US Letter; 8.5 × 11 in)");
  assert.equal(margins(page), "top 36, left 54, bottom 36, right 54.3 pt");
  assert.equal(pageSize(null), null);
  assert.equal(kindName("WordProcessing"), "word processing");
  assert.equal(kindName({ Unknown: 9 }), "unknown ({\"Unknown\":9})");
});

test("fact rows leave out what is not known and show summary fields as stored", () => {
  const summary = { kind: "Presentation", generation: "AppleWorks6", detected_encoding: "mac-roman",
    counts: { pictures: 2, tables: 0 }, page: null, summary: { title: "Slides", author: "Ann" } };
  const info = { pages: 3, slides: 3, masters: 1, version: "AppleWorks 6", created_by: "ClarisWorks 5 or AppleWorks 5, Windows", pronom: "fmt/753", fonts: ["Helvetica", "Times"], words: 12, characters: 60, charts: 0, movies: 1 };
  const rows = Object.fromEntries(factRows(summary, info, { size: 2048, lastModified: 0 }));
  assert.equal(rows.kind, "presentation");
  assert.equal(rows["saved by"], "AppleWorks 6");
  assert.equal(rows["created by"], "ClarisWorks 5 or AppleWorks 5, Windows");
  assert.equal(rows.PRONOM, "fmt/753");
  assert.equal(rows.pages, 3);
  assert.equal(rows.slides, "3 (1 master)");
  assert.equal(rows.fonts, "Helvetica, Times");
  assert.equal(rows.pictures, 2);
  assert.equal(rows.tables, 0);
  assert.equal(rows.movies, 1);
  assert.equal(rows.title, "Slides");
  assert.equal(rows.author, "Ann");
  assert.match(rows["file size"], /2048 bytes/);
  for (const absent of ["charts", "page size", "margins", "file date"]) {
    assert.ok(!(absent in rows), absent);
  }
  assert.deepEqual(factRows(null, null, null), []);
});
