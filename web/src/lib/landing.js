// The landing state (no file open): the drop zone's "choose a file" button and "try a
// sample", which opens sample.cwk, a synthetic document the repository's own test builder
// made (crates/clarisworks/tests/fixture_test.rs), served beside the page.

/** The sample's URL, beside the page (works under any base path such as /clarisworks-rs/). */
export function sampleUrl(pageUrl) {
  return new URL("sample.cwk", pageUrl).href;
}

/** Wires #choose (opens the file picker) and #try-sample; `open(entries)` opens files. */
export function installLanding(doc, open, onError, fetchFile = (url) => fetch(url, { credentials: "omit" })) {
  const choose = doc.getElementById("choose");
  if (choose) {
    choose.addEventListener("click", () => doc.getElementById("pick-files").click());
  }
  const sample = doc.getElementById("try-sample");
  if (!sample) {
    return;
  }
  sample.addEventListener("click", async () => {
    sample.disabled = true;
    try {
      const response = await fetchFile(sampleUrl(doc.baseURI));
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}`);
      }
      const file = new File([await response.arrayBuffer()], "sample.cwk", { type: "application/octet-stream" });
      await open([{ path: "sample.cwk", file, fromFolder: false }]);
    } catch (error) {
      onError(`the sample did not load: ${error.message}`);
    } finally {
      sample.disabled = false;
    }
  });
}
