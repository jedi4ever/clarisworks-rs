// The tab list and which tabs a document leaves empty.
import { test } from "node:test";
import assert from "node:assert/strict";
import { TABS, emptyTabs, cacheKey } from "../src/lib/tabs.js";

test("eight tabs in cwk serve's order", () => {
  assert.deepEqual(TABS.map((t) => t.id), ["document", "info", "text", "tables", "pictures", "pdf", "json", "markdown"]);
});

test("tables and pictures are empty when the counts say so", () => {
  assert.deepEqual(emptyTabs({ counts: { tables: 0, pictures: 0 } }), ["tables", "pictures"]);
  assert.deepEqual(emptyTabs({ counts: { tables: 2, pictures: 1 } }), []);
  assert.deepEqual(emptyTabs(null), []);
});

test("results are cached per file, tab and (for encoded tabs) encoding", () => {
  assert.equal(cacheKey(3, "text", "shift-jis"), "3|text|shift-jis");
  assert.equal(cacheKey(3, "json", "shift-jis"), "3|json|");
  assert.equal(cacheKey(3, "pictures", "auto"), "3|pictures|");
  // Results that are not tabs but depend on the layout carry the encoding too (ADR 0060).
  assert.equal(cacheKey(3, "pages", "auto"), "3|pages|auto");
  assert.equal(cacheKey(3, "facts", "mac-roman"), "3|facts|mac-roman");
  assert.equal(cacheKey(3, "document-full", "windows-1252"), "3|document-full|windows-1252");
});
