// The tables tab reads the CSV the parser writes (RFC 4180 quoting).
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseCsv } from "../src/lib/csv.js";

test("plain rows and quoted cells", () => {
  assert.deepEqual(parseCsv("a,b\n1,2\n").rows, [["a", "b"], ["1", "2"]]);
  assert.deepEqual(parseCsv('"x, y","say ""hi""",z').rows, [["x, y", 'say "hi"', "z"]]);
  assert.deepEqual(parseCsv('"multi\nline",2\r\n3,4').rows, [["multi\nline", "2"], ["3", "4"]]);
  assert.deepEqual(parseCsv("").rows, []);
  assert.deepEqual(parseCsv("a,,\n").rows, [["a", "", ""]]);
});

test("stops after maxRows and says so", () => {
  const big = Array.from({ length: 10 }, (_, i) => `${i}`).join("\n");
  const table = parseCsv(big, 3);
  assert.deepEqual(table.rows, [["0"], ["1"], ["2"]]);
  assert.equal(table.truncated, true);
  assert.equal(parseCsv(big).truncated, false);
});

test("an unterminated quote keeps the rest as one cell", () => {
  assert.deepEqual(parseCsv('a,"open\nrest').rows, [["a", "open\nrest"]]);
});
