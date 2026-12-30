// URL parameters (?src, view, page, embed) and the remote fetch (ADR 0050).
import { test } from "node:test";
import assert from "node:assert/strict";
import { MAX_FILE_BYTES, checkPage, checkSource, checkView, nameFromUrl, overCap, viewerParams } from "../src/lib/params.js";
import { fetchRemote, networkHelp } from "../src/lib/remote.js";

test("src accepts https URLs only", () => {
  assert.equal(checkSource("https://raw.githubusercontent.com/o/r/main/a.cwk").url, "https://raw.githubusercontent.com/o/r/main/a.cwk");
  for (const bad of ["http://example.com/a.cwk", "javascript:alert(1)", "JAVASCRIPT:alert(1)", "data:application/octet-stream,BOBO",
    "blob:https://example.com/x", "file:///etc/passwd", "ftp://example.com/a.cwk", "//example.com/a.cwk", "a.cwk", ""]) {
    assert.ok(checkSource(bad).error, bad);
  }
});

test("src rejects credentials, spaces, control characters and very long URLs", () => {
  assert.ok(checkSource("https://user:pw@example.com/a.cwk").error);
  assert.ok(checkSource("https://user@example.com/a.cwk").error);
  assert.ok(checkSource("https://example.com/a b.cwk").error);
  assert.ok(checkSource("https://example.com/\n.cwk").error);
  assert.ok(checkSource(" https://example.com/a.cwk").error);
  assert.ok(checkSource(`https://example.com/${"a".repeat(2100)}`).error);
  assert.ok(checkSource(null).error);
});

test("view takes the viewer's tab names; page a whole number from 1", () => {
  for (const tab of ["document", "info", "text", "tables", "pictures", "pdf", "json", "markdown"]) {
    assert.equal(checkView(tab), tab);
  }
  assert.equal(checkView("PDF"), "pdf");
  assert.equal(checkView("source"), null);
  assert.equal(checkPage("3"), 3);
  for (const bad of ["0", "-1", "1.5", "2e3", "x", "", "1000000"]) {
    assert.equal(checkPage(bad), null, bad);
  }
});

test("viewerParams keeps good values and lists the dropped ones", () => {
  const ok = viewerParams("?src=https%3A%2F%2Fexample.com%2Fa.cwk&view=pdf&page=2&embed=1");
  assert.deepEqual(ok, { src: "https://example.com/a.cwk", view: "pdf", page: 2, embed: true, problems: [] });
  const bad = viewerParams("?src=javascript:alert(1)&view=evil&page=0");
  assert.equal(bad.src, null);
  assert.equal(bad.view, null);
  assert.equal(bad.page, null);
  assert.equal(bad.embed, false);
  assert.equal(bad.problems.length, 3);
  assert.deepEqual(viewerParams(""), { src: null, view: null, page: null, embed: false, problems: [] });
});

test("the cap is Limits::default's 512 MiB file size", () => {
  assert.equal(MAX_FILE_BYTES, 536870912);
  assert.equal(overCap(MAX_FILE_BYTES), false);
  assert.equal(overCap(MAX_FILE_BYTES + 1), true);
  assert.equal(overCap(Number.NaN), false);
});

test("file names come from the URL's last segment", () => {
  assert.equal(nameFromUrl("https://example.com/files/My%20Letter.cwk?x=1"), "My Letter.cwk");
  assert.equal(nameFromUrl("https://example.com/"), "document.cwk");
  assert.equal(nameFromUrl("https://example.com/a%2Fb.cwk"), "ab.cwk");
});

const makeFile = (parts, name) => ({ name, parts });
const reply = (body, headers = {}, status = 200) => new Response(body, { status, headers });

test("fetchRemote omits credentials and the referrer and names the file", async () => {
  let seen = null;
  const file = await fetchRemote("https://example.com/a.cwk", {
    makeFile, fetch: async (url, init) => { seen = init; return reply(new Uint8Array([1, 2, 3])); },
  });
  assert.equal(seen.credentials, "omit");
  assert.equal(seen.referrerPolicy, "no-referrer");
  assert.equal(seen.mode, "cors");
  assert.equal(file.name, "a.cwk");
  assert.equal(file.parts.reduce((n, p) => n + p.byteLength, 0), 3);
});

test("fetchRemote refuses files over the cap, by header and by bytes read", async () => {
  await assert.rejects(fetchRemote("https://example.com/a.cwk", { makeFile, cap: 10,
    fetch: async () => reply("x", { "content-length": "11" }) }), /over the limit of 10 bytes/);
  await assert.rejects(fetchRemote("https://example.com/a.cwk", { makeFile, cap: 10,
    fetch: async () => reply(new Uint8Array(20)) }), /over the limit/);
});

test("fetchRemote explains CORS on a network error and reports HTTP errors", async () => {
  await assert.rejects(fetchRemote("https://example.com/a.cwk", { makeFile,
    fetch: async () => { throw new TypeError("Failed to fetch"); } }), /Access-Control-Allow-Origin.*raw\.githubusercontent\.com/);
  await assert.rejects(fetchRemote("https://example.com/a.cwk", { makeFile,
    fetch: async () => reply("no", {}, 404) }), /HTTP 404/);
  assert.match(networkHelp("https://example.com/a.cwk"), /example\.com does not allow/);
});
