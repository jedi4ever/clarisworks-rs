// Reads the CSV the parser writes (RFC 4180: quotes double, cells may hold newlines).

/** `{rows, truncated}`: at most `maxRows` rows of cells. */
export function parseCsv(text, maxRows = Infinity) {
  const rows = [];
  let row = [];
  let cell = "";
  let quoted = false;
  let started = false;
  let i = 0;
  const endRow = () => {
    row.push(cell);
    rows.push(row);
    row = [];
    cell = "";
    started = false;
  };
  while (i < text.length) {
    if (rows.length >= maxRows) {
      return { rows, truncated: true };
    }
    const c = text[i];
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') {
        cell += '"';
        i += 1;
      } else if (c === '"') {
        quoted = false;
      } else {
        cell += c;
      }
    } else if (c === '"') {
      quoted = true;
      started = true;
    } else if (c === ",") {
      row.push(cell);
      cell = "";
      started = true;
    } else if (c === "\n" || c === "\r") {
      if (c === "\r" && text[i + 1] === "\n") {
        i += 1;
      }
      endRow();
    } else {
      cell += c;
      started = true;
    }
    i += 1;
  }
  if (started || cell !== "" || row.length > 0) {
    endRow();
  }
  return { rows: rows.slice(0, maxRows), truncated: rows.length > maxRows };
}
