//! The conversions behind the bindings, kept free of wasm types so they
//! can be tested natively.

use clarisworks::{parse, Encoding};

pub fn to_json(bytes: &[u8]) -> Result<String, String> {
    let doc = parse(bytes).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())
}

pub fn to_plain_text(bytes: &[u8], encoding: &str) -> Result<String, String> {
    let encoding = Encoding::from_name(encoding).ok_or(format!("unknown encoding '{encoding}'"))?;
    Ok(parse(bytes).map_err(|e| e.to_string())?.plain_text(encoding))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_header() -> Vec<u8> {
        let mut bytes = vec![0u8; 300];
        bytes[0] = 6;
        bytes[4..8].copy_from_slice(b"BOBO");
        bytes[278] = 1;
        bytes
    }

    #[test]
    fn converts_a_header_only_file() {
        let json = to_json(&minimal_header()).unwrap();
        assert!(json.contains("\"AppleWorks6\""), "{json}");
        assert_eq!(to_plain_text(&minimal_header(), "mac-roman").unwrap(), "");
    }

    #[test]
    fn reports_errors_as_text() {
        assert!(to_json(b"not a cwk file").unwrap_err().contains("BOBO"));
        assert!(to_plain_text(&minimal_header(), "ebcdic").is_err());
    }
}
