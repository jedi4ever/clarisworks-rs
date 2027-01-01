// The download menu's entries, order and keys (docs/web-viewer.md).
import { test } from "node:test";
import assert from "node:assert/strict";
import { DOWNLOADS, NO_TABLES, downloadItems, moveIndex, startItem } from "../src/lib/download-menu.js";

test("every export, in one order, with its extension in the label", () => {
  assert.deepEqual(downloadItems({ hasTables: true }).map((i) => i.text),
    ["PDF (.pdf)", "Word (.docx)", "Excel (.xlsx)", "HTML (.html)", "Markdown (.md)", "plain text (.txt)", "JSON (.json)"]);
  assert.ok(downloadItems({ hasTables: true }).every((i) => !i.disabled && i.why === ""));
  assert.equal(new Set(DOWNLOADS.map((d) => d.id)).size, DOWNLOADS.length);
});

test("Excel is disabled, with the reason, for a document without tables", () => {
  const items = downloadItems({ hasTables: false });
  assert.deepEqual(items.filter((i) => i.disabled).map((i) => i.id), ["xlsx"]);
  assert.equal(items.find((i) => i.id === "xlsx").why, NO_TABLES);
  assert.match(NO_TABLES, /spreadsheet or database/);
});

test("d starts on what the tab shows, else on PDF", () => {
  assert.equal(startItem("document"), "html");
  assert.equal(startItem("pdf"), "pdf");
  assert.equal(startItem("text"), "text");
  assert.equal(startItem("markdown"), "markdown");
  assert.equal(startItem("json"), "json");
  assert.equal(startItem("tables"), "pdf");
  assert.equal(startItem(undefined), "pdf");
});

test("arrows wrap around, Home and End jump, other keys do nothing", () => {
  assert.equal(moveIndex(7, -1, "ArrowDown"), 0);
  assert.equal(moveIndex(7, -1, "ArrowUp"), 6);
  assert.equal(moveIndex(7, 6, "ArrowDown"), 0);
  assert.equal(moveIndex(7, 0, "ArrowUp"), 6);
  assert.equal(moveIndex(7, 3, "Home"), 0);
  assert.equal(moveIndex(7, 3, "End"), 6);
  assert.equal(moveIndex(7, 3, "x"), null);
  assert.equal(moveIndex(0, -1, "ArrowDown"), null);
});
