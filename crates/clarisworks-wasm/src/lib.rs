//! WebAssembly bindings: hand the file's bytes in, get JSON or text out.
//!
//! Build: `cargo build -p clarisworks-wasm --target wasm32-unknown-unknown --release`
//! then `wasm-bindgen --target web` on the `.wasm` for the JS glue.

mod convert;

use wasm_bindgen::prelude::*;

/// The whole parsed document as pretty-printed JSON.
#[wasm_bindgen(js_name = parseToJson)]
pub fn parse_to_json(bytes: &[u8]) -> Result<String, JsError> {
    convert::to_json(bytes).map_err(|e| JsError::new(&e))
}

/// The body text; `encoding` is `mac-roman`, `windows-1252` or `shift-jis`.
#[wasm_bindgen(js_name = plainText)]
pub fn plain_text(bytes: &[u8], encoding: &str) -> Result<String, JsError> {
    convert::to_plain_text(bytes, encoding).map_err(|e| JsError::new(&e))
}
