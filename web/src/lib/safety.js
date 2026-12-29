// What the viewer lets through from untrusted documents (ADR 0032). safeUrl is the same
// allow-list as clarisworks_render::links::safe_url (cwk serve, ADR 0028): absolute http,
// https and mailto URLs of plain printable ASCII, at most 2048 characters.

const MAX_URL = 2048;
const FORBIDDEN_URL_CHARACTERS = /[<>"'\\`]/;

/** `text` with &, <, >, " and ' escaped for HTML text and quoted attributes. */
export function escapeHtml(text) {
  return String(text)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/** The trimmed URL when it may become a link target, else null. */
export function safeUrl(raw) {
  if (typeof raw !== "string") {
    return null;
  }
  const url = raw.trim();
  if (url.length === 0 || url.length > MAX_URL) {
    return null;
  }
  for (const character of url) {
    const code = character.codePointAt(0);
    if (code < 0x21 || code > 0x7e) {
      return null;
    }
  }
  if (FORBIDDEN_URL_CHARACTERS.test(url)) {
    return null;
  }
  const lower = url.toLowerCase();
  let allowed = false;
  for (const scheme of ["http://", "https://"]) {
    if (lower.startsWith(scheme)) {
      const first = lower.charAt(scheme.length);
      allowed = first !== "" && !"/?#".includes(first);
    }
  }
  if (lower.startsWith("mailto:")) {
    allowed = lower.length > "mailto:".length;
  }
  return allowed ? url : null;
}

// The elements pulldown-cmark writes for CommonMark + GFM tables, footnotes and
// strikethrough, minus images (the preview loads nothing).
const ELEMENTS = new Set([
  "p", "h1", "h2", "h3", "h4", "h5", "h6", "em", "strong", "del", "a", "code", "pre",
  "blockquote", "ul", "ol", "li", "hr", "br", "table", "thead", "tbody", "tr", "th", "td",
  "sup", "div", "span", "section",
]);

/** Whether an element (lower-case tag name) may stay in the markdown preview. */
export function allowedElement(tag) {
  return ELEMENTS.has(tag);
}

/** The value an attribute keeps in the preview, or null to drop it. */
export function allowedAttribute(tag, name, value) {
  if (tag === "a" && name === "href") {
    return safeUrl(value);
  }
  if ((tag === "td" || tag === "th") && name === "align") {
    return ["left", "center", "right"].includes(value) ? value : null;
  }
  if (tag === "ol" && name === "start") {
    return /^[0-9]{1,9}$/.test(value) ? value : null;
  }
  return null;
}
