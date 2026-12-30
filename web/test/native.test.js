// The desktop adapter: detection, native saves, opened files; a browser is left alone.
import { test } from "node:test";
import assert from "node:assert/strict";
import { desktopApi, downloadTarget, installDesktop, nativeSave, takeOpened, toBytes } from "../src/lib/native.js";

function fakeApi(answers = {}) {
  const calls = [];
  const listeners = {};
  const api = {
    core: { invoke: async (cmd, args, options) => {
      calls.push({ cmd, args, options });
      return typeof answers[cmd] === "function" ? answers[cmd](args) : answers[cmd];
    } },
    event: { listen: async (name, fn) => {
      listeners[name] = fn;
      return () => {};
    } },
  };
  return { api, calls, listeners };
}

class FakeTarget {
  constructor() {
    this.handlers = {};
  }
  addEventListener(name, fn) {
    this.handlers[name] = fn;
  }
}

test("a browser has no desktop API; the app has one", () => {
  assert.equal(desktopApi({}), null);
  assert.equal(desktopApi(undefined), null);
  assert.equal(desktopApi({ __TAURI__: { core: {} } }), null);
  const { api } = fakeApi();
  assert.equal(desktopApi({ __TAURI__: api }), api);
});

test("strings, blobs and arrays become bytes", async () => {
  assert.deepEqual(await toBytes("é"), new Uint8Array([0xc3, 0xa9]));
  assert.deepEqual(await toBytes(new Blob([new Uint8Array([1, 2])])), new Uint8Array([1, 2]));
  assert.deepEqual(await toBytes([3]), new Uint8Array([3]));
});

test("saves send the bytes as the body and the name in a header", async () => {
  const { api, calls } = fakeApi({ save_as: "Brief für Zoë.md" });
  assert.equal(await nativeSave(api, "# hi", "Brief für Zoë.md"), "Brief für Zoë.md");
  assert.equal(calls[0].cmd, "save_as");
  assert.deepEqual(calls[0].args, new TextEncoder().encode("# hi"));
  assert.equal(calls[0].options.headers["x-cwk-name"], "Brief%20f%C3%BCr%20Zo%C3%AB.md");
});

test("opened files are read by id and become sidebar entries", async () => {
  const { api, calls } = fakeApi({ take_opened: [{ id: 4, name: "Letter.cwk" }], read_opened: () => new Uint8Array([9]).buffer });
  const entries = await takeOpened(api, (bytes, name) => ({ bytes, name }));
  assert.deepEqual(calls.map((c) => c.cmd), ["take_opened", "read_opened"]);
  assert.deepEqual(calls[1].args, { id: 4 });
  assert.equal(entries[0].path, "Letter.cwk");
  assert.equal(entries[0].fromFolder, false);
  assert.equal(entries[0].file.name, "Letter.cwk");
});

test("only links to the page's own blobs are taken over", () => {
  const blob = new Blob(["x"]);
  const urls = { blobFor: (url) => (url === "blob:mine" ? blob : null) };
  const link = (href) => ({ target: { closest: () => ({ getAttribute: (a) => (a === "href" ? href : "a.csv") }) } });
  assert.deepEqual(downloadTarget(link("blob:mine"), urls), { blob, name: "a.csv" });
  assert.equal(downloadTarget(link("blob:other"), urls), null);
  assert.equal(downloadTarget({ target: { closest: () => null } }, urls), null);
});

test("install: reports ready, pulls opened files, routes Save As and link clicks", async () => {
  const { api, calls, listeners } = fakeApi({ take_opened: [], save_as: null });
  const doc = new FakeTarget();
  const win = new FakeTarget();
  let saves = 0;
  const blob = new Blob(["a,b"]);
  const viewer = { addFiles: () => {}, download: () => saves++, urls: { blobFor: () => blob }, ready: Promise.resolve() };
  await installDesktop(api, viewer, assert.fail, doc, win);
  assert.deepEqual(calls.map((c) => c.cmd), ["report", "take_opened"]);
  assert.deepEqual(calls[0].args, { kind: "ready", detail: "wasm module compiled" });
  listeners["cwk-save"]();
  assert.equal(saves, 1);
  let prevented = false;
  doc.handlers.click({ preventDefault: () => (prevented = true),
    target: { closest: () => ({ getAttribute: (a) => (a === "href" ? "blob:x" : "t.csv") }) } });
  assert.ok(prevented);
  win.handlers["cwk:opened"]({ detail: { path: "a.cwk", error: "bad" } });
  await new Promise((r) => setTimeout(r, 0));
  assert.ok(calls.some((c) => c.cmd === "save_as" && c.options.headers["x-cwk-name"] === "t.csv"));
  assert.ok(calls.some((c) => c.cmd === "report" && c.args.kind === "error" && c.args.detail === "a.cwk: bad"));
});
