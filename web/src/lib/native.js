// The desktop app (docs/desktop.md, ADR 0043). Inside the Tauri shell (window.__TAURI__) files
// the OS opens (double-click, File > Open, the command line) come in through two commands,
// and every download link and the download menu save through the native save panel. In a browser
// nothing here runs: desktopApi() is null and the page downloads as before.

/** The Tauri API when the page runs in the desktop app, else null. */
export function desktopApi(win) {
  const api = win && win.__TAURI__;
  return api && api.core && typeof api.core.invoke === "function" && api.event ? api : null;
}

const message = (error) => String((error && error.message) || error);

/** Bytes of a string, Blob or byte array. */
export async function toBytes(data) {
  if (typeof data === "string") {
    return new TextEncoder().encode(data);
  }
  if (data && typeof data.arrayBuffer === "function") {
    return new Uint8Array(await data.arrayBuffer());
  }
  return data instanceof Uint8Array ? data : new Uint8Array(data);
}

/** Save As: the bytes as the request body, the suggested name in a header. Resolves the
 * saved file name, or null when the user cancelled. */
export async function nativeSave(api, data, name) {
  const bytes = await toBytes(data);
  return api.core.invoke("save_as", bytes, { headers: { "x-cwk-name": encodeURIComponent(name) } });
}

/** The files the app was asked to open since the last call, as viewer entries. */
export async function takeOpened(api, makeFile = (bytes, name) => new File([bytes], name)) {
  const out = [];
  for (const doc of await api.core.invoke("take_opened")) {
    const bytes = await api.core.invoke("read_opened", { id: doc.id });
    out.push({ path: doc.name, file: makeFile(bytes, doc.name), fromFolder: false });
  }
  return out;
}

/** The blob behind a clicked `a[download]` link that the page made, or null. */
export function downloadTarget(event, urls) {
  const link = event.target && event.target.closest ? event.target.closest("a[download]") : null;
  const blob = link ? urls.blobFor(link.getAttribute("href")) : null;
  return blob ? { blob, name: link.getAttribute("download") } : null;
}

/**
 * Wires the app. `viewer`: {addFiles(entries), download(), urls (BlobUrls), ready (the
 * engine's promise)}; `onError(text)` shows a message.
 */
export function installDesktop(api, viewer, onError, doc = document, win = window) {
  const report = (kind, detail) => api.core.invoke("report", { kind, detail }).catch(() => {});
  const pull = () => takeOpened(api).then((entries) => entries.length && viewer.addFiles(entries))
    .catch((error) => onError(`open: ${message(error)}`));
  doc.addEventListener("click", (event) => {
    const target = downloadTarget(event, viewer.urls);
    if (target) {
      event.preventDefault();
      nativeSave(api, target.blob, target.name).catch((error) => onError(`save: ${message(error)}`));
    }
  }, true);
  win.addEventListener("cwk:opened", (event) => {
    const { path, error } = event.detail;
    report(error ? "error" : "opened", error ? `${path}: ${error}` : path);
  });
  const listening = Promise.all([api.event.listen("cwk-opened", pull), api.event.listen("cwk-save", () => viewer.download())]);
  return Promise.all([listening, viewer.ready])
    .then(() => report("ready", "wasm module compiled"), (error) => report("error", message(error)))
    .then(pull);
}
