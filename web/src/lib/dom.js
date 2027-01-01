// Small DOM builders. Text always goes in through textContent, never through HTML.

/** <tag attrs...>children</tag>; strings become text nodes. */
export function el(tag, attrs, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs || {})) {
    if (value !== null && value !== undefined && value !== false) {
      element.setAttribute(name, value === true ? "" : String(value));
    }
  }
  for (const child of children.flat()) {
    if (child !== null && child !== undefined) {
      element.append(child instanceof Node ? child : document.createTextNode(String(child)));
    }
  }
  return element;
}

/** The blob: URLs of the file on screen; all revoked when another file opens. */
export class BlobUrls {
  constructor() {
    this.urls = [];
    this.blobs = new Map();
  }

  make(data, mime) {
    const blob = data instanceof Blob ? data : new Blob([data], { type: mime });
    const url = URL.createObjectURL(blob);
    this.urls.push(url);
    this.blobs.set(url, blob);
    return url;
  }

  /** The Blob behind a URL this made (the desktop app saves it natively), or null. */
  blobFor(url) {
    return this.blobs.get(url) || null;
  }

  revokeAll() {
    this.urls.forEach((url) => URL.revokeObjectURL(url));
    this.urls = [];
    this.blobs.clear();
  }
}

/** <a href=blob: download=name>label</a>. */
export function downloadLink(urls, data, mime, name, label) {
  return el("a", { href: urls.make(data, mime), download: name, class: "button" }, label || `download ${name}`);
}

/** Saves `data` as `name` now (the download menu's computed downloads). */
export function saveNow(urls, data, mime, name) {
  const link = downloadLink(urls, data, mime, name);
  document.body.append(link);
  link.click();
  link.remove();
}

/** A red box with the message, like cwk serve's errors. */
export function errorBox(message) {
  return el("pre", { class: "error" }, message);
}

/** Warnings above a tab's content (layout problems), or nothing. */
export function warningsBox(warnings) {
  if (!warnings || warnings.length === 0) {
    return null;
  }
  return el("details", { class: "warnings" }, el("summary", null, `${warnings.length} layout warning(s)`),
    el("pre", null, warnings.map((w) => `warning: ${w}`).join("\n")));
}
