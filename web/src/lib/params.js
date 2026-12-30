// What the viewer's URL may ask for (docs/embedding.md, ADR 0050): ?src= a remote file to
// open (https only), view= the first tab, page= the PDF page, embed=1 the minimal chrome.
// Everything else in the query is ignored; a bad value is dropped with a note, never used.
import { TABS } from "./tabs.js";

/** The viewer's file cap: Limits::default().max_file_bytes (512 MiB), as the worker checks. */
export const MAX_FILE_BYTES = 512 * 1024 * 1024;
const MAX_SRC = 2048;
const MAX_PAGE = 100000;

/**
 * The https URL `raw` names, normalised, or an error: {url} or {error}. Rejected: other
 * schemes (http, javascript:, data:, blob:, file:), user names or passwords in the URL,
 * control characters and spaces, more than 2048 characters.
 */
export function checkSource(raw) {
  if (typeof raw !== "string" || raw.length === 0) {
    return { error: "src is empty" };
  }
  if (raw.length > MAX_SRC) {
    return { error: `src is longer than ${MAX_SRC} characters` };
  }
  if (/[\u0000-\u0020\u007f-\u009f]/.test(raw)) {
    return { error: "src contains spaces or control characters" };
  }
  let url;
  try {
    url = new URL(raw);
  } catch {
    return { error: "src is not an absolute URL" };
  }
  if (url.protocol !== "https:") {
    return { error: `src must be an https:// URL (not ${url.protocol})` };
  }
  if (url.username || url.password) {
    return { error: "src may not carry a user name or password" };
  }
  if (!url.hostname) {
    return { error: "src has no host" };
  }
  return { url: url.href };
}

/** The tab id for `view`, or null (the viewer's own tab names, case-insensitive). */
export function checkView(raw) {
  const id = String(raw || "").toLowerCase();
  return TABS.some((tab) => tab.id === id) ? id : null;
}

/** A page number 1..100000 from `page`, or null. */
export function checkPage(raw) {
  if (!/^[0-9]{1,6}$/.test(String(raw || ""))) {
    return null;
  }
  const page = Number(raw);
  return page >= 1 && page <= MAX_PAGE ? page : null;
}

/** Whether a byte count (Content-Length or a read so far) is over the file cap. */
export function overCap(bytes, cap = MAX_FILE_BYTES) {
  return Number.isFinite(bytes) && bytes > cap;
}

/**
 * The viewer's parameters from `search` (location.search): {src, view, page, embed,
 * problems}. `problems` lists, as text, every parameter that was given but dropped.
 */
export function viewerParams(search) {
  const query = new URLSearchParams(search || "");
  const problems = [];
  const out = { src: null, view: null, page: null, embed: false, problems };
  if (query.has("src")) {
    const checked = checkSource(query.get("src"));
    if (checked.url) {
      out.src = checked.url;
    } else {
      problems.push(checked.error);
    }
  }
  if (query.has("view")) {
    out.view = checkView(query.get("view"));
    if (!out.view) {
      problems.push(`view must be one of ${TABS.map((t) => t.id).join(", ")}`);
    }
  }
  if (query.has("page")) {
    out.page = checkPage(query.get("page"));
    if (!out.page) {
      problems.push("page must be a whole number from 1");
    }
  }
  out.embed = ["1", "true", "yes"].includes(String(query.get("embed") || "").toLowerCase());
  return out;
}

/** The file name a remote URL gives (its last path segment, decoded), or document.cwk. */
export function nameFromUrl(href) {
  let segment = "";
  try {
    segment = decodeURIComponent(new URL(href).pathname.split("/").pop() || "");
  } catch {
    segment = "";
  }
  const clean = segment.replace(/[\u0000-\u001f\u007f/\\]/g, "").trim().slice(0, 200);
  return clean || "document.cwk";
}
