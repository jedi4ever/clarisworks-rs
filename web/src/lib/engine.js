// The viewer's one door to the parser (ADR 0043): open a file, get one tab's result, cancel.
// The views only see the results. v1 is the wasm module in a module worker (WorkerClient);
// a native backend (desktop commands calling clarisworks-render, binary IPC responses) would
// implement the same calls and nothing else would change.
import { WorkerClient } from "./worker-client.js";

/** The calls every engine has, besides `name` and the `ready` promise. */
export const ENGINE_CALLS = ["open", "tab", "page", "cancel"];

/**
 * The wasm engine: the module is fetched and compiled once, a worker parses.
 * - `ready`: resolves when the module compiled (rejects when it did not load);
 * - `open(key, file, onProgress)`: parses `file` (a File or Blob) unless `key` is open;
 *   resolves the summary (the info tab);
 * - `tab(tab, encoding, onProgress)`: one tab's result for the open document (also
 *   `pages`: {count}, and `facts`: {info}, the info pane's documentInfo);
 * - `page(page, encoding)`: page `page` (from 1) as a screen SVG, {svg} (ADR 0060);
 * - `cancel(reason)`: stops the work; pending calls reject with `reason`.
 */
export function wasmEngine(workerUrl, wasmUrl, Client = WorkerClient) {
  const client = new Client(workerUrl, wasmUrl);
  client.start();
  return {
    name: "wasm",
    ready: client.module,
    open: (key, file, onProgress) => client.open(key, file, onProgress),
    tab: (tab, encoding, onProgress) => client.tab(tab, encoding, onProgress),
    page: (page, encoding) => client.page(page, encoding),
    cancel: (reason) => client.restart(reason),
  };
}

/** Whether `engine` has the contract above (for tests of another backend). */
export function isEngine(engine) {
  return Boolean(engine) && typeof engine.name === "string" && engine.ready instanceof Promise
    && ENGINE_CALLS.every((call) => typeof engine[call] === "function");
}
