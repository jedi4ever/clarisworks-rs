//! Laid-out documents for the page grid, the pager and the info pane (ADR 0065): a document
//! is parsed and laid out once per file version (mtime and size) and encoding, and kept in a
//! small least-recently-used cache, so every page thumbnail and `/info.json` share one
//! layout. Pages are written as SVG only when a thumbnail asks for them.

use super::cache::ByteLru;
use super::conversions::file_version;
use super::convert::open_document;
use clarisworks::{Document, Encoding, EncodingChoice};
use clarisworks_render::{write_svg_page, Converter, HtmlImages, RenderPage};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// One document, laid out for one encoding.
pub struct Laid {
    pub doc: Document,
    pub pages: Vec<RenderPage>,
    pub encoding: Encoding,
    /// Page Setup's Reduce or Enlarge (1 when not set), as every writer applies it.
    scale: f32,
}

impl Laid {
    /// Parses `path` (untrusted, [`clarisworks::Limits::default`]) and lays it out with the
    /// encoding named `encoding` and the conversion moment of the other tabs.
    ///
    /// # Errors
    ///
    /// The read, parse or layout message.
    pub fn open(path: &Path, encoding: &str) -> Result<Laid, String> {
        let doc = open_document(path)?;
        let chosen = EncodingChoice::from_name(encoding)
            .unwrap_or_default()
            .resolve(&doc);
        let options = crate::clock::render_options()?;
        let pages = Converter::new(&doc)
            .encoding(chosen)
            .render_options(options)
            .pages()
            .map_err(|e| e.to_string())?;
        let scale = (doc.page.as_ref())
            .and_then(|page| page.print.as_ref()?.print_scale())
            .unwrap_or(1.0);
        Ok(Laid {
            doc,
            pages,
            encoding: chosen,
            scale,
        })
    }

    /// Page `page` (from 1) as the web viewer's `pageSvg` draws it: the `cwk svg` page with
    /// pictures shrunk to their frames; `None` past the end.
    #[must_use]
    pub fn page_svg(&self, page: usize) -> Option<String> {
        let one = self.pages.get(page.checked_sub(1)?)?;
        Some(write_svg_page(one, self.scale, HtmlImages::FitToFrame))
    }

    /// The web viewer's `documentInfo` JSON ([`clarisworks_render::viewer_info_json`]).
    #[must_use]
    pub fn info_json(&self) -> String {
        clarisworks_render::viewer_info_json(&self.doc, self.encoding, self.pages.len())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Key {
    path: PathBuf,
    modified_ns: u128,
    size: u64,
    encoding: &'static str,
}

/// Filled once by whichever request comes first; the others wait for it.
type Slot = OnceLock<Result<Laid, String>>;

/// The last few laid-out documents.
pub struct Layouts {
    cache: Mutex<ByteLru<Key, Slot>>,
}

impl Layouts {
    /// Keeps at most `documents` layouts (each counts 1; a layout's size is not measured).
    #[must_use]
    pub fn new(documents: usize) -> Self {
        Layouts {
            cache: Mutex::new(ByteLru::new(documents.max(1))),
        }
    }

    /// Runs `with` on the layout of `path` (canonical, inside the root) for `encoding`, laid
    /// out now unless this version of the file is cached.
    ///
    /// # Errors
    ///
    /// The file cannot be read, parsed or laid out.
    pub fn with<T>(
        &self,
        path: &Path,
        encoding: &'static str,
        with: impl FnOnce(&Laid) -> T,
    ) -> Result<T, String> {
        let (modified_ns, size) = file_version(path).ok_or("cannot read the file")?;
        let key = Key {
            path: path.to_path_buf(),
            modified_ns,
            size,
            encoding,
        };
        let slot = {
            let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            cache.get(&key).unwrap_or_else(|| {
                let slot = Arc::new(Slot::new());
                cache.insert(key, Arc::clone(&slot), 1);
                slot
            })
        };
        let laid = slot.get_or_init(|| Laid::open(path, encoding));
        laid.as_ref().map(with).map_err(Clone::clone)
    }

    /// How many layouts are kept.
    #[cfg(test)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}
