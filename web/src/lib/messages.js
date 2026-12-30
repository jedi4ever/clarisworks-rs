// The postMessage protocol between a host page and the viewer in its iframe (ADR 0050,
// docs/embedding.md). Data flows in: the host sends a file's bytes, or a page to go to
// (clarisworks:goto, ADR 0060). Out go only the
// readiness note and, for a file the host sent or the URL named, its kind and page count:
// never text, names or bytes of a document. Shapes are checked exactly; anything else is
// ignored. Nothing in a message is ever run or put into the page as HTML.
import { MAX_FILE_BYTES } from "./params.js";

export const PROTOCOL = 1;
const OPEN_KEYS = ["bytes", "name", "type"];
const MAX_NAME = 255;

/** {type: "clarisworks:ready", protocol}: the viewer listens now. */
export function readyMessage() {
  return { type: "clarisworks:ready", protocol: PROTOCOL };
}

/** {type: "clarisworks:opened", kind, pages}: kind is the header's kind name, pages a count or null. */
export function openedMessage(summary, pages) {
  const kind = summary && typeof summary.kind === "string" && /^[A-Za-z_]{1,40}$/.test(summary.kind) ? summary.kind : null;
  return { type: "clarisworks:opened", kind, pages: Number.isInteger(pages) && pages >= 0 ? pages : null };
}

/** {type: "clarisworks:failed"}: the file did not open (no reason: it could quote the file). */
export function failedMessage() {
  return { type: "clarisworks:failed" };
}

/** The pages of the document tab's HTML (`<section class="page"` per page). */
export function pageCount(html) {
  return typeof html === "string" ? (html.match(/<section class="page"/g) || []).length : null;
}

function plainObject(value) {
  if (value === null || typeof value !== "object" || Array.isArray(value)) {
    return false;
  }
  const proto = Object.getPrototypeOf(value);
  return proto === Object.prototype || proto === null;
}

/**
 * The file in a `clarisworks:open` message, {name, bytes}, or null for anything else:
 * exactly the keys type, name, bytes; name a string of 1 to 255 characters without
 * control characters or slashes; bytes an ArrayBuffer of 1 byte up to the file cap.
 */
export function openRequest(data, cap = MAX_FILE_BYTES) {
  if (!plainObject(data) || data.type !== "clarisworks:open") {
    return null;
  }
  const keys = Object.keys(data).sort();
  if (keys.length !== OPEN_KEYS.length || keys.some((key, i) => key !== OPEN_KEYS[i])) {
    return null;
  }
  const { name, bytes } = data;
  if (typeof name !== "string" || name.length === 0 || name.length > MAX_NAME || /[\u0000-\u001f\u007f/\\]/.test(name)) {
    return null;
  }
  if (!(bytes instanceof ArrayBuffer) || bytes.byteLength === 0 || bytes.byteLength > cap) {
    return null;
  }
  return { name, bytes };
}

/**
 * The page in a `clarisworks:goto` message, or null: exactly the keys type and page, page a
 * whole number from 1 to 100000 (past the document's end it is clamped, with a notice).
 */
export function gotoRequest(data) {
  if (!plainObject(data) || data.type !== "clarisworks:goto") {
    return null;
  }
  const keys = Object.keys(data).sort();
  if (keys.length !== 2 || keys[0] !== "page" || keys[1] !== "type") {
    return null;
  }
  const { page } = data;
  return Number.isInteger(page) && page >= 1 && page <= 100000 ? page : null;
}

/** Whether a message is a viewer message at all (type starting clarisworks:), for hosts. */
export function isViewerMessage(data) {
  return plainObject(data) && typeof data.type === "string" && data.type.startsWith("clarisworks:");
}
