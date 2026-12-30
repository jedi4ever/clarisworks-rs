// The page's side of the worker: requests as promises, progress callbacks, cancel, and a
// fresh worker after a trap or a cancel (the open document is then opened again). The wasm
// module is fetched and compiled once, while the page loads, and handed to every worker, so
// nothing is fetched after loading (a restarted worker only re-reads its scripts from cache).

async function compile(url) {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`cannot load ${url}: HTTP ${response.status}`);
  }
  if ((response.headers.get("content-type") || "").startsWith("application/wasm")) {
    return WebAssembly.compileStreaming(response);
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

export class WorkerClient {
  constructor(url, wasmUrl) {
    this.url = url;
    this.module = compile(wasmUrl);
    this.module.catch(() => {});
    this.worker = null;
    this.ready = null;
    this.pending = new Map();
    this.nextId = 1;
    this.opened = null;
  }

  start() {
    const worker = new Worker(this.url, { type: "module" });
    this.worker = worker;
    this.ready = this.module.then((module) => worker.postMessage({ op: "init", module }));
    this.worker.onmessage = (event) => this.receive(event.data);
    this.worker.onerror = (event) => {
      event.preventDefault();
      this.restart(`the worker failed: ${event.message || "could not load the wasm module"}`);
    };
  }

  receive(message) {
    const request = this.pending.get(message.id);
    if (!request) {
      return;
    }
    if (message.progress) {
      request.onProgress(message.progress);
      return;
    }
    this.pending.delete(message.id);
    if ("result" in message) {
      request.resolve(message.result);
    } else {
      request.reject(new Error(message.error));
      if (message.fatal) {
        this.restart(null);
      }
    }
  }

  /** Stops the worker; pending requests fail with `reason` (if given). */
  restart(reason) {
    if (this.worker) {
      this.worker.terminate();
      this.worker = null;
    }
    for (const request of this.pending.values()) {
      request.reject(new Error(reason || "cancelled"));
    }
    this.pending.clear();
    this.opened = null;
  }

  async send(message, onProgress) {
    if (!this.worker) {
      this.start();
    }
    const worker = this.worker;
    await this.ready;
    if (this.worker !== worker) {
      throw new Error("cancelled");
    }
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject, onProgress: onProgress || (() => {}) });
      worker.postMessage({ ...message, id });
    });
  }

  /** Parses `file` (key: its list index) unless it is the one open; resolves the summary. */
  async open(key, file, onProgress) {
    if (this.opened && this.opened.key === key) {
      return this.opened.summary;
    }
    const d = new Date();
    const now = [d.getFullYear(), d.getMonth() + 1, d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds()];
    this.opened = null;
    const summary = await this.send({ op: "open", file, now }, onProgress);
    this.opened = { key, summary };
    return summary;
  }

  /** One tab's result for the open document. */
  tab(tab, encoding, onProgress) {
    return this.send({ op: "tab", tab, encoding }, onProgress);
  }

  /** Page `page` (from 1) of the open document as a screen SVG: {svg}. */
  page(page, encoding) {
    return this.send({ op: "page", page, encoding });
  }
}
