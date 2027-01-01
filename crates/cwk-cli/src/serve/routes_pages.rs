//! The data routes of the file page's script (ADR 0065), every one read-only and behind
//! [`super::listing::Catalogue::document`]: `/page.svg` (one page, as the web viewer's
//! `pageSvg`), `/info.json` (the web viewer's `summaryJson` and `documentInfo`, from the same
//! functions, plus the file's size and date), `/media.json` (the pictures tab's files with
//! their `/asset` URLs) and `/json` (the whole model).

use super::convert::Step;
use super::http::Response;
use super::paths::percent_encode;
use super::routes::{disposition, App, Params};
use serde_json::{json, Value};
use std::path::Path;
use std::time::UNIX_EPOCH;

const JSON: &str = "application/json; charset=utf-8";

fn json_response(value: &Value) -> Response {
    Response::new(200, JSON, value.to_string().into_bytes())
}

/// Parsed JSON text (our own functions' output), `null` if it ever were not.
fn value(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

impl App {
    /// `/page.svg?p=…&n=N[&enc=…]`: page N (from 1) as `image/svg+xml`; 400 for a missing
    /// or non-numeric page, 404 past the end, 500 when the document cannot be laid out.
    pub(super) fn page_svg(&self, params: &Params, path: &Path) -> Response {
        let page = params.get("n").and_then(|n| n.parse::<usize>().ok());
        let Some(page) = page.filter(|n| *n >= 1) else {
            return Response::text(400, "page.svg: n must be a page number from 1");
        };
        let svg = self.layouts.with(path, self.encoding(params), |laid| {
            laid.page_svg(page).ok_or(laid.pages.len())
        });
        match svg {
            Ok(Ok(svg)) => Response::new(200, "image/svg+xml; charset=utf-8", svg.into_bytes()),
            Ok(Err(count)) => {
                Response::text(404, &format!("no page {page}: the document has {count} page(s)"))
            }
            Err(problem) => Response::text(500, &format!("pages: failed\n{problem}")),
        }
    }

    /// `/info.json?p=…[&enc=…]`: `{summary, info, file: {size, lastModified}}`.
    pub(super) fn info_json(&self, params: &Params, path: &Path) -> Response {
        let facts = self.layouts.with(path, self.encoding(params), |laid| {
            (
                clarisworks_render::viewer_summary_json(&laid.doc),
                laid.info_json(),
            )
        });
        let (summary, info) = match facts {
            Ok(facts) => facts,
            Err(problem) => return Response::text(500, &format!("info: failed\n{problem}")),
        };
        let metadata = std::fs::metadata(path).ok();
        let modified = (metadata.as_ref())
            .and_then(|m| m.modified().ok()?.duration_since(UNIX_EPOCH).ok())
            .map(|at| u64::try_from(at.as_millis()).unwrap_or(u64::MAX));
        json_response(&json!({
            "summary": value(&summary),
            "info": value(&info),
            "file": { "size": metadata.map(|m| m.len()), "lastModified": modified },
        }))
    }

    /// `/media.json?p=…`: `{files: [{name, mime, note, url}]}`, the pictures tab's files.
    pub(super) fn media_json(&self, params: &Params, path: &Path) -> Response {
        let output = self.conversions.get(path, Step::Pictures);
        if output.failed {
            return Response::text(500, &format!("pictures: failed\n{}", output.problems.join("\n")));
        }
        let document = percent_encode(params.get("p").map_or("", String::as_str));
        let files: Vec<Value> = (output.assets.iter())
            .map(|asset| {
                let url = format!(
                    "/asset?p={document}&step=pictures&name={}",
                    percent_encode(&asset.name)
                );
                json!({ "name": asset.name, "mime": asset.content_type, "note": asset.note, "url": url })
            })
            .collect();
        json_response(&json!({ "files": files }))
    }

    /// `/json?p=…[&download=1]`: the whole model (`cwk json`), with `download` an attachment.
    pub(super) fn json(&self, params: &Params, path: &Path) -> Response {
        let output = self.conversions.get(path, Step::Json);
        if output.failed {
            return Response::text(500, &format!("json: failed\n{}", output.problems.join("\n")));
        }
        let response = Response::new(200, JSON, output.text.clone().into_bytes());
        if !params.contains_key("download") {
            return response;
        }
        let stem = path
            .file_stem()
            .map_or("document".into(), |s| s.to_string_lossy());
        response.with_header("Content-Disposition", &disposition(&format!("{stem}.json"), true))
    }
}
