//! The GitHub release we update from: its tag and assets, and which archive fits this
//! binary's target (the names `release.yml` publishes, ADR 0055).

/// One downloadable file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
}

/// The parts of `GET /repos/{owner}/{repo}/releases/latest` we use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    /// The release's web page.
    pub page: String,
    pub assets: Vec<Asset>,
}

/// The checksum file every release carries.
pub const SUMS: &str = "SHA256SUMS";

impl Release {
    /// Reads the GitHub API's JSON.
    pub fn from_json(text: &str) -> Result<Release, String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| format!("release metadata: {e}"))?;
        let field = |v: &serde_json::Value, name: &str| v[name].as_str().map(str::to_string);
        let tag = field(&value, "tag_name").ok_or("release metadata has no tag_name")?;
        let assets = value["assets"]
            .as_array()
            .map(|list| {
                list.iter()
                    .filter_map(|a| {
                        Some(Asset {
                            name: field(a, "name")?,
                            url: field(a, "browser_download_url")?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Release {
            tag,
            page: field(&value, "html_url").unwrap_or_default(),
            assets,
        })
    }

    /// The asset called `name`.
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }

    /// The `cwk` archive for `target`, or an error naming the archives there are.
    pub fn archive_for(&self, target: &str) -> Result<&Asset, String> {
        let platform =
            platform(target).ok_or_else(|| format!("no release archives are built for {target}"))?;
        let name = archive_name(&self.tag, platform);
        self.asset(&name).ok_or_else(|| {
            let built: Vec<&str> = self
                .assets
                .iter()
                .map(|a| a.name.as_str())
                .filter(|n| n.starts_with("cwk-") && n.ends_with(".tar.gz"))
                .collect();
            format!(
                "release {} has no {name} (archives: {})",
                self.tag,
                if built.is_empty() {
                    "none".to_string()
                } else {
                    built.join(", ")
                }
            )
        })
    }
}

/// The archive's platform word for a Rust target triple.
pub fn platform(target: &str) -> Option<&'static str> {
    let arch = target.split('-').next()?;
    if target.contains("-apple-darwin") {
        Some("macos-universal")
    } else if target.contains("-linux-") {
        match arch {
            "x86_64" => Some("linux-x86_64"),
            "aarch64" => Some("linux-aarch64"),
            _ => None,
        }
    } else if target.contains("-windows-") && arch == "x86_64" {
        Some("windows-x86_64")
    } else {
        None
    }
}

/// `cwk-<tag>-<platform>.tar.gz`, as `scripts/package-dist.sh` names it.
pub fn archive_name(tag: &str, platform: &str) -> String {
    format!("cwk-{tag}-{platform}.tar.gz")
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"{"tag_name":"v0.2.0","html_url":"https://example/r","assets":[
        {"name":"cwk-v0.2.0-linux-x86_64.tar.gz","browser_download_url":"https://example/l"},
        {"name":"cwk-v0.2.0-macos-universal.tar.gz","browser_download_url":"https://example/m"},
        {"name":"SHA256SUMS","browser_download_url":"https://example/s"},
        {"name":"broken"}]}"#;

    #[test]
    fn reads_the_release_metadata() {
        let release = Release::from_json(JSON).unwrap();
        assert_eq!(release.tag, "v0.2.0");
        assert_eq!(release.assets.len(), 3);
        assert_eq!(release.asset(SUMS).unwrap().url, "https://example/s");
        assert!(Release::from_json("{}").is_err());
        assert!(Release::from_json("not json").is_err());
    }

    #[test]
    fn picks_the_archive_per_target() {
        let release = Release::from_json(JSON).unwrap();
        for (target, url) in [
            ("x86_64-unknown-linux-musl", "https://example/l"),
            ("x86_64-unknown-linux-gnu", "https://example/l"),
            ("aarch64-apple-darwin", "https://example/m"),
            ("x86_64-apple-darwin", "https://example/m"),
        ] {
            assert_eq!(release.archive_for(target).unwrap().url, url, "{target}");
        }
        let missing = release.archive_for("aarch64-unknown-linux-gnu").unwrap_err();
        assert!(missing.contains("cwk-v0.2.0-linux-aarch64.tar.gz"), "{missing}");
        assert!(missing.contains("cwk-v0.2.0-linux-x86_64.tar.gz"), "{missing}");
        assert!(release.archive_for("x86_64-pc-windows-msvc").is_err());
        assert!(release.archive_for("riscv64gc-unknown-linux-gnu").is_err());
        assert_eq!(platform("x86_64-pc-windows-msvc"), Some("windows-x86_64"));
    }
}
