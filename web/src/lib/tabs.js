// The eight tabs, in cwk serve's order (keys 1 to 8), and per-tab facts.

/** id, label, and whether the tab depends on the text encoding. */
export const TABS = [
  { id: "document", label: "document", encoded: true },
  { id: "info", label: "info", encoded: false },
  { id: "text", label: "text", encoded: true },
  { id: "tables", label: "tables", encoded: true },
  { id: "pictures", label: "pictures", encoded: false },
  { id: "pdf", label: "pdf", encoded: true },
  { id: "json", label: "json", encoded: false },
  { id: "markdown", label: "markdown", encoded: true },
];

/** Tabs with nothing to show for a document, from its summary counts. */
export function emptyTabs(summary) {
  if (!summary || !summary.counts) {
    return [];
  }
  const empty = [];
  if (summary.counts.tables === 0) {
    empty.push("tables");
  }
  if (summary.counts.pictures === 0) {
    empty.push("pictures");
  }
  return empty;
}

/** The cache key of one tab's result: file, tab, and encoding when the tab uses it. */
export function cacheKey(fileIndex, tab, encoding) {
  const spec = TABS.find((t) => t.id === tab);
  return `${fileIndex}|${tab}|${spec && spec.encoded ? encoding : ""}`;
}
