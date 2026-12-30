// The engine contract the views use, so another backend can replace the wasm worker.
import { test } from "node:test";
import assert from "node:assert/strict";
import { ENGINE_CALLS, isEngine, wasmEngine } from "../src/lib/engine.js";

class FakeClient {
  constructor(url, wasm) {
    this.args = [url, wasm];
    this.module = Promise.resolve("module");
    this.log = [];
  }
  start() {
    this.log.push("start");
  }
  open(key, file) {
    return Promise.resolve({ key, file });
  }
  tab(tab, encoding) {
    return Promise.resolve({ tab, encoding });
  }
  page(page, encoding) {
    return Promise.resolve({ svg: `${page}|${encoding}` });
  }
  restart(reason) {
    this.log.push(reason);
  }
}

test("the wasm engine forwards open, tab and cancel to its worker client", async () => {
  const engine = wasmEngine("worker.js", "m.wasm", FakeClient);
  assert.ok(isEngine(engine));
  assert.equal(engine.name, "wasm");
  assert.equal(await engine.ready, "module");
  assert.deepEqual(await engine.open(2, "f"), { key: 2, file: "f" });
  assert.deepEqual(await engine.tab("pdf", "auto"), { tab: "pdf", encoding: "auto" });
  assert.deepEqual(await engine.page(3, "auto"), { svg: "3|auto" });
  engine.cancel("cancelled");
});

test("an object without the calls is not an engine", () => {
  assert.deepEqual(ENGINE_CALLS, ["open", "tab", "page", "cancel"]);
  assert.ok(!isEngine({ name: "x", ready: Promise.resolve(), open() {} }));
  assert.ok(!isEngine(null));
});
