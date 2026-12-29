// Which dropped or picked files the sidebar lists, in which order, and their names.

const DOCUMENT_EXTENSION = /\.(cwk|cws|cwd)$/i;
const BOBO = [0x42, 0x4f, 0x42, 0x4f];

/** Whether `path` ends in .cwk, .cws or .cwd (any case). */
export function hasDocumentExtension(path) {
  return DOCUMENT_EXTENSION.test(path);
}

/** Whether the first bytes hold "BOBO" at offset 4 (the ClarisWorks signature). */
export function hasBoboMagic(head) {
  return head.length >= 8 && BOBO.every((byte, i) => head[4 + i] === byte);
}

/** Whether a segment of `path` starts with a dot (.DS_Store, .git/...). */
export function isHiddenPath(path) {
  return path.split("/").some((segment) => segment.startsWith("."));
}

/**
 * Whether to list a file. Files from a folder are listed when they have a document
 * extension or the BOBO magic (most Mac files have no extension), like cwk serve; a file
 * picked or dropped on its own is always listed, so a parse error can say what is wrong.
 */
export function keepFile(path, head, fromFolder) {
  if (!fromFolder) {
    return true;
  }
  if (isHiddenPath(path)) {
    return false;
  }
  return hasDocumentExtension(path) || hasBoboMagic(head);
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** Entries ({path}) sorted by path: case-insensitive, numbers by value, then exact. */
export function sortEntries(entries) {
  return [...entries].sort((a, b) => collator.compare(a.path, b.path) || (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
}

/** 512 B, 1.5 KB, 100.0 MB. */
export function formatBytes(bytes) {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  const units = ["KB", "MB", "GB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(1)} ${units[unit]}`;
}

/** The file name without folder and extension (the base of download names). */
export function fileStem(path) {
  const base = path.split("/").pop() || "document";
  const dot = base.lastIndexOf(".");
  return dot > 0 ? base.slice(0, dot) : base;
}
