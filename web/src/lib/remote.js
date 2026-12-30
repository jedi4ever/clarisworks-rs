// Fetching the file ?src= names (ADR 0050). One GET, started by the URL the reader opened:
// no cookies or credentials, no referrer, CORS mode; at most the viewer's file cap is read
// (Content-Length is checked first, then the bytes as they arrive). Failures become a
// message that says what the host has to do.
import { MAX_FILE_BYTES, nameFromUrl, overCap } from "./params.js";

/** What a fetch() TypeError means here: almost always a missing CORS header. */
export function networkHelp(url) {
  let host = url;
  try {
    host = new URL(url).host;
  } catch {
    host = url;
  }
  return `could not fetch ${url}: the network failed or ${host} does not allow other sites to read the file. `
    + "The host must send Access-Control-Allow-Origin (* or this site's origin); "
    + "raw.githubusercontent.com does (link to the raw file, not the github.com page). "
    + "Or download the file and drop it here.";
}

const tooBig = (bytes, cap) => new Error(`the file is ${bytes} bytes or more, over the limit of ${cap} bytes; not fetched`);

async function readCapped(response, cap, onProgress) {
  if (!response.body || typeof response.body.getReader !== "function") {
    const buffer = await response.arrayBuffer();
    if (overCap(buffer.byteLength, cap)) {
      throw tooBig(buffer.byteLength, cap);
    }
    return [new Uint8Array(buffer)];
  }
  const reader = response.body.getReader();
  const parts = [];
  let total = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) {
      return parts;
    }
    total += value.byteLength;
    if (overCap(total, cap)) {
      await reader.cancel();
      throw tooBig(total, cap);
    }
    parts.push(value);
    onProgress(`downloading ${(total / 1048576).toFixed(1)} MB`);
  }
}

/**
 * Fetches `url` (already checked by params.checkSource) and resolves a File named after
 * the URL's last path segment. `options`: {fetch, cap, onProgress, signal, makeFile}.
 */
export async function fetchRemote(url, options = {}) {
  const doFetch = options.fetch || globalThis.fetch.bind(globalThis);
  const cap = options.cap || MAX_FILE_BYTES;
  const onProgress = options.onProgress || (() => {});
  onProgress("connecting");
  let response;
  try {
    response = await doFetch(url, {
      method: "GET", mode: "cors", credentials: "omit", referrerPolicy: "no-referrer",
      redirect: "follow", cache: "no-store", signal: options.signal,
    });
  } catch (error) {
    if (error && error.name === "AbortError") {
      throw new Error("cancelled");
    }
    throw new Error(networkHelp(url));
  }
  if (!response.ok) {
    throw new Error(`could not fetch ${url}: HTTP ${response.status}${response.statusText ? ` ${response.statusText}` : ""}`);
  }
  const declared = Number(response.headers.get("content-length"));
  if (overCap(declared, cap)) {
    throw tooBig(declared, cap);
  }
  const parts = await readCapped(response, cap, onProgress);
  const makeFile = options.makeFile || ((data, name) => new File(data, name, { type: "application/octet-stream" }));
  return makeFile(parts, nameFromUrl(url));
}
