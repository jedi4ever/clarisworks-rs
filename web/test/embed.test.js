// The postMessage protocol and the embed script's URLs and snippets (ADR 0050).
import { test } from "node:test";
import assert from "node:assert/strict";
import { failedMessage, isViewerMessage, openRequest, openedMessage, pageCount, readyMessage } from "../src/lib/messages.js";
import { SANDBOX, VIEWER_URL, elementSnippet, frameHeight, httpsUrl, iframeSnippet, viewerUrl } from "../src/embed.js";
import { shareSnippets } from "../src/lib/share.js";
import { sampleUrl } from "../src/lib/landing.js";

const bytes = () => new Uint8Array([0, 0, 0, 0, 0x42, 0x4f, 0x42, 0x4f]).buffer;

test("an open message has exactly type, name and bytes", () => {
  const ok = openRequest({ type: "clarisworks:open", name: "letter.cwk", bytes: bytes() });
  assert.equal(ok.name, "letter.cwk");
  assert.equal(ok.bytes.byteLength, 8);
  const bad = [
    null, "clarisworks:open", [], { type: "clarisworks:other", name: "a", bytes: bytes() },
    { type: "clarisworks:open", name: "a", bytes: bytes(), extra: 1 },
    { type: "clarisworks:open", name: "a" },
    { type: "clarisworks:open", name: "", bytes: bytes() },
    { type: "clarisworks:open", name: "../a.cwk", bytes: bytes() },
    { type: "clarisworks:open", name: "a\u0000", bytes: bytes() },
    { type: "clarisworks:open", name: "x".repeat(256), bytes: bytes() },
    { type: "clarisworks:open", name: 7, bytes: bytes() },
    { type: "clarisworks:open", name: "a", bytes: new Uint8Array(4) },
    { type: "clarisworks:open", name: "a", bytes: "BOBO" },
    { type: "clarisworks:open", name: "a", bytes: new ArrayBuffer(0) },
  ];
  bad.forEach((data, i) => assert.equal(openRequest(data), null, `case ${i}`));
  assert.equal(openRequest({ type: "clarisworks:open", name: "a", bytes: new ArrayBuffer(11) }, 10), null);
});

test("objects with another prototype are not messages", () => {
  class Fake {
    constructor() {
      this.type = "clarisworks:open";
      this.name = "a";
      this.bytes = bytes();
    }
  }
  assert.equal(openRequest(new Fake()), null);
});

test("outgoing messages carry no document content", () => {
  assert.deepEqual(readyMessage(), { type: "clarisworks:ready", protocol: 1 });
  assert.deepEqual(openedMessage({ kind: "WordProcessing", summary: { title: "secret" } }, 2),
    { type: "clarisworks:opened", kind: "WordProcessing", pages: 2 });
  assert.deepEqual(openedMessage({ kind: "<b>x</b>" }, -1), { type: "clarisworks:opened", kind: null, pages: null });
  assert.deepEqual(failedMessage(), { type: "clarisworks:failed" });
  assert.equal(pageCount('<section class="page" a><section class="page" b>'), 2);
  assert.equal(pageCount(undefined), null);
  assert.equal(isViewerMessage({ type: "clarisworks:ready" }), true);
  assert.equal(isViewerMessage({ type: "other" }), false);
});

test("the custom element's iframe URL", () => {
  const src = "https://raw.githubusercontent.com/o/r/main/a b.cwk";
  const url = new URL(viewerUrl(VIEWER_URL, { src, view: "PDF", page: "3" }));
  assert.equal(url.origin + url.pathname, "https://jedi4ever.github.io/clarisworks-rs/");
  assert.equal(url.searchParams.get("embed"), "1");
  assert.equal(url.searchParams.get("src"), "https://raw.githubusercontent.com/o/r/main/a%20b.cwk");
  assert.equal(url.searchParams.get("view"), "pdf");
  assert.equal(url.searchParams.get("page"), "3");
  const dropped = new URL(viewerUrl(`${VIEWER_URL}?old=1#x`, { src: "http://example.com/a.cwk", view: "evil", page: "0", embed: false }));
  assert.equal(dropped.search, "");
  assert.equal(dropped.hash, "");
  assert.equal(httpsUrl("javascript:alert(1)"), null);
  assert.equal(httpsUrl("files/a.cwk", "https://host.example/blog/"), "https://host.example/blog/files/a.cwk");
  assert.equal(httpsUrl("https://u:p@host.example/a.cwk"), null);
});

test("height attribute and snippets", () => {
  assert.equal(frameHeight("480"), 480);
  for (const bad of [null, "50", "abc", "600px", "99999"]) {
    assert.equal(frameHeight(bad), 600, String(bad));
  }
  const frame = iframeSnippet('https://x.example/?src="><script>', 400);
  assert.ok(frame.includes("&quot;&gt;&lt;script&gt;"));
  assert.ok(frame.includes(`sandbox="${SANDBOX}"`));
  assert.ok(frame.includes('height="400"'));
  assert.equal(SANDBOX.split(" ").sort().join(" "),
    "allow-downloads allow-popups allow-popups-to-escape-sandbox allow-same-origin allow-scripts");
  const element = elementSnippet({ src: "https://x.example/a.cwk", view: "text", height: 500 });
  assert.match(element, /<script type="module" src="https:\/\/jedi4ever\.github\.io\/clarisworks-rs\/embed\.js"><\/script>/);
  assert.match(element, /<clarisworks-viewer src="https:\/\/x\.example\/a\.cwk" view="text" height="500"><\/clarisworks-viewer>/);
});

test("share panel snippets point at this viewer", () => {
  const s = shareSnippets("https://jedi4ever.github.io/clarisworks-rs/", { src: "https://x.example/a.cwk", view: "pdf", page: null });
  assert.equal(s.link, "https://jedi4ever.github.io/clarisworks-rs/?src=https%3A%2F%2Fx.example%2Fa.cwk&view=pdf");
  assert.ok(s.iframe.includes("?embed=1&amp;src="));
  assert.ok(s.element.includes("clarisworks-rs/embed.js"));
});

test("the sample sits beside the page, under any base path", () => {
  assert.equal(sampleUrl("https://jedi4ever.github.io/clarisworks-rs/"), "https://jedi4ever.github.io/clarisworks-rs/sample.cwk");
  assert.equal(sampleUrl("https://jedi4ever.github.io/clarisworks-rs/?src=x"), "https://jedi4ever.github.io/clarisworks-rs/sample.cwk");
});
