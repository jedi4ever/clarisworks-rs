//! The `cwk md` switches (kept apart from `args.rs`, which every command shares).

/// What `cwk md` was asked for besides `--out` and `--encoding`.
// Independent command-line switches.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MdFlags {
    /// `--images DIR`: write the pictures there and link them.
    pub images: Option<String>,
    /// `--no-images`: placeholders only, no files.
    pub no_images: bool,
    /// `--embed`: pictures as `data:` URIs.
    pub embed: bool,
    /// `--html-inline`: underline as `<u>`.
    pub html_inline: bool,
    /// `--no-heading-guess`: headings from named styles only.
    pub no_heading_guess: bool,
    /// `--headers`: include header and footer text.
    pub headers: bool,
    /// `--front-matter`: YAML front matter.
    pub front_matter: bool,
}

/// Applies `flag` if it is a `cwk md` switch; `Ok(false)` when it is not one.
pub fn apply(
    flag: &str,
    flags: &mut MdFlags,
    value: &mut dyn FnMut(&str) -> Result<String, String>,
) -> Result<bool, String> {
    match flag {
        "--images" => flags.images = Some(value("--images")?),
        "--no-images" => flags.no_images = true,
        "--embed" => flags.embed = true,
        "--html-inline" => flags.html_inline = true,
        "--no-heading-guess" => flags.no_heading_guess = true,
        "--headers" => flags.headers = true,
        "--front-matter" => flags.front_matter = true,
        _ => return Ok(false),
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_switch_and_leaves_others() {
        let mut flags = MdFlags::default();
        let mut value = |_: &str| Ok("pics".to_string());
        for flag in [
            "--images",
            "--no-images",
            "--embed",
            "--html-inline",
            "--no-heading-guess",
            "--headers",
            "--front-matter",
        ] {
            assert_eq!(apply(flag, &mut flags, &mut value), Ok(true), "{flag}");
        }
        assert_eq!(apply("--out", &mut flags, &mut value), Ok(false));
        assert_eq!(flags.images.as_deref(), Some("pics"));
        assert!(flags.no_images && flags.embed && flags.html_inline && flags.no_heading_guess);
        assert!(flags.headers && flags.front_matter);
    }
}
