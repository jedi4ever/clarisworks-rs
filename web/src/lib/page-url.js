// The page in the address and the page grid's keyboard (ADR 0060). Pure, so it is tested.
// The current page is `?page=N` (as params.js reads it; page 1 drops it), written with
// history.replaceState so paging never floods the back button; every other parameter (src,
// view, embed) and the hash are kept as they are.

/** `href` with `?page=` set to `page`, or without it for page 1 or no page. */
export function pageHref(href, page) {
  const url = new URL(href);
  if (Number.isInteger(page) && page > 1) {
    url.searchParams.set("page", String(page));
  } else {
    url.searchParams.delete("page");
  }
  return url.href;
}

/**
 * `page` clamped to 1..count: {page, note}; `note` says what happened when the page asked
 * for is past the end (null when it was in range). Without a count, the page stays.
 */
export function clampPage(page, count) {
  const wanted = Number.isInteger(page) && page >= 1 ? page : 1;
  if (!Number.isInteger(count) || count < 1) {
    return { page: wanted, note: null };
  }
  if (wanted <= count) {
    return { page: wanted, note: null };
  }
  const pages = count === 1 ? "1 page" : `${count} pages`;
  return { page: count, note: `page ${wanted} is past the end (the document has ${pages}): showing page ${count}` };
}

/**
 * The grid cell (0-based) the key moves the focus to from `index`, in a grid of `count`
 * cells, `columns` per row; null for keys the grid does not move on.
 */
export function gridStep(index, key, columns, count) {
  const across = Math.max(1, columns | 0);
  const steps = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: across, ArrowUp: -across, PageDown: across * 3, PageUp: -across * 3 };
  if (count < 1) {
    return null;
  }
  if (key === "Home") {
    return 0;
  }
  if (key === "End") {
    return count - 1;
  }
  if (!(key in steps)) {
    return null;
  }
  return Math.max(0, Math.min(count - 1, index + steps[key]));
}

/** How many cells the first row of `cells` holds (equal offsetTop), at least 1. */
export function columnsOf(cells) {
  if (cells.length === 0) {
    return 1;
  }
  const top = cells[0].offsetTop;
  let columns = 0;
  while (columns < cells.length && cells[columns].offsetTop === top) {
    columns += 1;
  }
  return Math.max(1, columns);
}
