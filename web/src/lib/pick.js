// Getting files in: the file and folder pickers and drag and drop (folders too, through
// webkitGetAsEntry). Every file becomes {path, file, fromFolder}; nothing is uploaded.

/** Entries from an <input type=file> (webkitdirectory sets webkitRelativePath). */
export function entriesFromInput(input) {
  return Array.from(input.files || []).map((file) => ({
    path: file.webkitRelativePath || file.name,
    file,
    fromFolder: Boolean(file.webkitRelativePath),
  }));
}

function readAll(reader) {
  return new Promise((resolve, reject) => {
    const all = [];
    const next = () => reader.readEntries((batch) => {
      if (batch.length === 0) {
        resolve(all);
      } else {
        all.push(...batch);
        next();
      }
    }, reject);
    next();
  });
}

async function walk(entry, fromFolder, out) {
  if (entry.isFile) {
    const file = await new Promise((resolve, reject) => entry.file(resolve, reject));
    out.push({ path: entry.fullPath.replace(/^\//, ""), file, fromFolder });
  } else if (entry.isDirectory && !entry.name.startsWith(".")) {
    for (const child of await readAll(entry.createReader())) {
      await walk(child, true, out);
    }
  }
}

/** Entries from a drop: files as dropped, folders walked recursively. */
export async function entriesFromDrop(dataTransfer) {
  const items = Array.from(dataTransfer.items || []);
  const roots = items.map((item) => (item.webkitGetAsEntry ? item.webkitGetAsEntry() : null));
  if (roots.length === 0 || roots.some((root) => !root)) {
    return Array.from(dataTransfer.files || []).map((file) => ({ path: file.name, file, fromFolder: false }));
  }
  const out = [];
  for (const root of roots) {
    await walk(root, false, out);
  }
  return out;
}

/** Drag and drop anywhere on the page: the overlay while dragging, `onEntries` on a drop. */
export function installDrop(doc, onEntries) {
  doc.addEventListener("dragover", (event) => {
    event.preventDefault();
    doc.body.classList.add("dragging");
  });
  doc.addEventListener("dragleave", (event) => {
    if (!event.relatedTarget) {
      doc.body.classList.remove("dragging");
    }
  });
  doc.addEventListener("drop", async (event) => {
    event.preventDefault();
    doc.body.classList.remove("dragging");
    onEntries(await entriesFromDrop(event.dataTransfer));
  });
}

/** The first 8 bytes of a file (for the BOBO check). */
export async function fileHead(file) {
  return new Uint8Array(await file.slice(0, 8).arrayBuffer());
}
