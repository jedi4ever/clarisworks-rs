// The link allow-list and escaping the viewer applies to untrusted document text.
import { test } from "node:test";
import assert from "node:assert/strict";
import { escapeHtml, safeUrl, allowedElement, allowedAttribute } from "../src/lib/safety.js";

test("escapeHtml escapes every markup character", () => {
  assert.equal(escapeHtml(`<a href="x" title='y'>&</a>`),
    "&lt;a href=&quot;x&quot; title=&#39;y&#39;&gt;&amp;&lt;/a&gt;");
  assert.equal(escapeHtml(""), "");
  assert.equal(escapeHtml(42), "42");
});

test("safeUrl keeps absolute http, https and mailto URLs, as cwk serve does", () => {
  assert.equal(safeUrl("http://e.org/x?a=1&b=2"), "http://e.org/x?a=1&b=2");
  assert.equal(safeUrl("  HTTPS://E.org  "), "HTTPS://E.org");
  assert.equal(safeUrl("mailto:m@e.org"), "mailto:m@e.org");
});

test("safeUrl refuses other schemes, relative URLs and odd characters", () => {
  for (const bad of [
    "javascript:alert(1)", "JaVaScRiPt:alert(1)", "data:text/html,x", "file:///etc/passwd",
    "vbscript:x", "blob:http://e.org/1", "relative.html", "/abs", "//e.org/x", "#top",
    "http://", "http:///x", "https://?q", "http://#f", "mailto:", "http://e.org/a b",
    "http://e.org/\"<x", "http://e.org/'", "http://e.org/`", "http://e.org/\\",
    "http://e.org/\u00e9", "java\tscript:x", "http://e.org/\nx", "", "   ",
    "http://e.org/" + "a".repeat(2048),
  ]) {
    assert.equal(safeUrl(bad), null, bad);
  }
  assert.equal(safeUrl(undefined), null);
});

test("the preview sanitizer allows plain document elements only", () => {
  for (const tag of ["p", "h1", "h6", "em", "strong", "a", "ul", "ol", "li", "table", "td", "pre", "code", "blockquote", "del", "sup", "hr", "br"]) {
    assert.ok(allowedElement(tag), tag);
  }
  for (const tag of ["script", "style", "iframe", "img", "object", "embed", "svg", "math", "form", "input", "link", "meta", "base", "template"]) {
    assert.ok(!allowedElement(tag), tag);
  }
});

test("attributes: only safe links, alignment and list starts survive", () => {
  assert.equal(allowedAttribute("a", "href", "https://e.org"), "https://e.org");
  assert.equal(allowedAttribute("a", "href", "javascript:x"), null);
  assert.equal(allowedAttribute("a", "onclick", "x"), null);
  assert.equal(allowedAttribute("p", "style", "x"), null);
  assert.equal(allowedAttribute("td", "style", "text-align: left"), null);
  assert.equal(allowedAttribute("td", "align", "left"), "left");
  assert.equal(allowedAttribute("td", "align", "evil"), null);
  assert.equal(allowedAttribute("ol", "start", "3"), "3");
  assert.equal(allowedAttribute("ol", "start", "3x"), null);
  assert.equal(allowedAttribute("a", "id", "x"), null);
});
