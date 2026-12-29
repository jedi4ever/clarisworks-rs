// Keyboard shortcuts, as in cwk serve (docs/web-viewer.md).
import { test } from "node:test";
import assert from "node:assert/strict";
import { keyAction } from "../src/lib/keys.js";

const plain = { typing: false, modifier: false, helpOpen: false };

test("j/k and arrows move through the files", () => {
  assert.deepEqual(keyAction("j", plain), { type: "move", step: 1 });
  assert.deepEqual(keyAction("ArrowRight", plain), { type: "move", step: 1 });
  assert.deepEqual(keyAction("k", plain), { type: "move", step: -1 });
  assert.deepEqual(keyAction("ArrowLeft", plain), { type: "move", step: -1 });
});

test("1 to 8 pick tabs in cwk serve's order", () => {
  assert.deepEqual(keyAction("1", plain), { type: "tab", tab: "document" });
  assert.deepEqual(keyAction("4", plain), { type: "tab", tab: "tables" });
  assert.deepEqual(keyAction("8", plain), { type: "tab", tab: "markdown" });
  assert.equal(keyAction("9", plain), null);
});

test("help, search, open", () => {
  assert.deepEqual(keyAction("?", plain), { type: "help" });
  assert.deepEqual(keyAction("Escape", { ...plain, helpOpen: true }), { type: "close-help" });
  assert.deepEqual(keyAction("/", plain), { type: "search" });
  assert.deepEqual(keyAction("o", plain), { type: "open" });
  assert.deepEqual(keyAction("d", plain), { type: "download" });
});

test("nothing while typing (except leaving the box) or with a modifier", () => {
  assert.equal(keyAction("j", { ...plain, typing: true }), null);
  assert.deepEqual(keyAction("Escape", { ...plain, typing: true }), { type: "blur" });
  assert.equal(keyAction("j", { ...plain, modifier: true }), null);
  assert.equal(keyAction("1", { ...plain, modifier: true }), null);
});
