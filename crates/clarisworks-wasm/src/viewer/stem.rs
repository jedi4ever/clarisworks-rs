//! Download names start with the document's file name without its extension.

/// `letter.cwk` → `letter`; a name without extension stays as it is.
pub fn file_stem(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = match base.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem,
        _ => base,
    };
    if stem.is_empty() {
        "document".into()
    } else {
        stem.into()
    }
}

#[cfg(test)]
mod tests {
    use super::file_stem;

    #[test]
    fn stems_drop_the_folder_and_the_extension() {
        assert_eq!(file_stem("a/b/letter.cwk"), "letter");
        assert_eq!(file_stem("Balance Sheet"), "Balance Sheet");
        assert_eq!(file_stem(".hidden"), ".hidden");
        assert_eq!(file_stem(""), "document");
    }
}
