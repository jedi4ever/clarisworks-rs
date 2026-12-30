// Page thumbnails for the grid and the info pane (ADR 0060): each page is the worker's
// screen SVG (pictures shrunk to their frames) shown in an <img> from a blob: URL, so it runs
// no script and loads nothing. Pages are drawn only when their cell scrolls into view
// (IntersectionObserver), one at a time; a cell that scrolls away before its turn is dropped
// from the queue, so a 100-page document costs only the pages looked at.

/** Thumbnails of one open document. `draw(page)` resolves its SVG text; `urls` a BlobUrls. */
export class Thumbnails {
  constructor(draw, urls, Observer = globalThis.IntersectionObserver) {
    this.draw = draw;
    this.urls = urls;
    this.done = new Map();
    this.queue = [];
    this.busy = false;
    this.generation = 0;
    this.observer = Observer ? new Observer((entries) => this.seen(entries), { rootMargin: "300px" }) : null;
  }

  /** Forgets every page (another file or encoding); the blob URLs go with `urls.revokeAll`. */
  reset(draw) {
    this.draw = draw || this.draw;
    this.generation += 1;
    this.done.clear();
    this.queue = [];
    if (this.observer) {
      this.observer.disconnect();
    }
  }

  /** An <img> for `page` that fills in when it is seen; `alt` its text. */
  image(page, alt) {
    const img = document.createElement("img");
    img.alt = alt;
    img.className = "thumb";
    img.decoding = "async";
    img.dataset.page = String(page);
    if (this.done.has(page)) {
      img.src = this.done.get(page);
    } else if (this.observer) {
      this.observer.observe(img);
    } else {
      setTimeout(() => this.want(img), 0);
    }
    return img;
  }

  seen(entries) {
    for (const entry of entries) {
      if (entry.isIntersecting) {
        this.want(entry.target);
      } else {
        this.queue = this.queue.filter((img) => img !== entry.target);
      }
    }
  }

  want(img) {
    if (!this.queue.includes(img)) {
      this.queue.push(img);
    }
    this.next();
  }

  async next() {
    this.queue = this.queue.filter((img) => img.isConnected);
    if (this.busy || this.queue.length === 0) {
      return;
    }
    this.busy = true;
    const img = this.queue.shift();
    const page = Number(img.dataset.page);
    const generation = this.generation;
    try {
      let url = this.done.get(page);
      if (!url) {
        const svg = await this.draw(page);
        if (generation !== this.generation) {
          return;
        }
        url = this.urls.make(svg, "image/svg+xml");
        this.done.set(page, url);
      }
      img.src = url;
      if (this.observer) {
        this.observer.unobserve(img);
      }
    } catch {
      if (generation === this.generation) {
        img.classList.add("failed");
        img.alt = `${img.alt} (not drawn)`;
      }
    } finally {
      this.busy = false;
      this.next();
    }
  }
}
