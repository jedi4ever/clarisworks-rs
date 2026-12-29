// Which dropped files are listed, their order and their names.
import { test } from "node:test";
import assert from "node:assert/strict";
import { hasDocumentExtension, hasBoboMagic, isHiddenPath, keepFile, sortEntries, formatBytes, fileStem } from "../src/lib/files.js";

test("document extensions are .cwk, .cws and .cwd in any case", () => {
  assert.ok(hasDocumentExtension("a/letter.cwk"));
  assert.ok(hasDocumentExtension("SHEET.CWS"));
  assert.ok(hasDocumentExtension("x.cwd"));
  assert.ok(!hasDocumentExtension("x.cwk.txt"));
  assert.ok(!hasDocumentExtension("Balance Sheet"));
});

test("BOBO at bytes 4 to 7 marks a ClarisWorks file without extension", () => {
  assert.ok(hasBoboMagic(new Uint8Array([6, 7, 0, 0, 0x42, 0x4f, 0x42, 0x4f])));
  assert.ok(!hasBoboMagic(new Uint8Array([6, 7, 0, 0, 0x42, 0x4f, 0x42])));
  assert.ok(!hasBoboMagic(new Uint8Array(8)));
});

test("hidden files and folders are skipped", () => {
  assert.ok(isHiddenPath(".DS_Store"));
  assert.ok(isHiddenPath("docs/.git/x.cwk"));
  assert.ok(!isHiddenPath("docs/letter.cwk"));
});

test("from a folder: extension or magic; picked one by one: always", () => {
  const bobo = new Uint8Array([0, 0, 0, 0, 0x42, 0x4f, 0x42, 0x4f]);
  assert.ok(keepFile("f/Letter", bobo, true));
  assert.ok(keepFile("f/a.cwk", new Uint8Array(8), true));
  assert.ok(!keepFile("f/readme.txt", new Uint8Array(8), true));
  assert.ok(!keepFile("f/.hidden.cwk", bobo, true));
  assert.ok(keepFile("readme.txt", new Uint8Array(8), false));
});

test("entries sort by path, case-insensitively, then numerically", () => {
  const sorted = sortEntries([{ path: "b/x" }, { path: "A/y" }, { path: "a/file10" }, { path: "a/file9" }]);
  assert.deepEqual(sorted.map((e) => e.path), ["a/file9", "a/file10", "A/y", "b/x"]);
});

test("sizes and stems", () => {
  assert.equal(formatBytes(512), "512 B");
  assert.equal(formatBytes(1536), "1.5 KB");
  assert.equal(formatBytes(100 * 1024 * 1024), "100.0 MB");
  assert.equal(fileStem("dir/letter.cwk"), "letter");
  assert.equal(fileStem("Balance Sheet"), "Balance Sheet");
  assert.equal(fileStem(".x"), ".x");
});
