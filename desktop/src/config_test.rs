//! The bundle configuration agrees with the rest of the repository.

use std::path::Path;

fn read(relative: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).expect(relative)
}

fn conf() -> serde_json::Value {
    serde_json::from_str(&read("tauri.conf.json")).unwrap()
}

#[test]
fn version_matches_the_workspace() {
    let root = read("../Cargo.toml");
    let line = root.lines().find(|l| l.starts_with("version = ")).unwrap();
    assert_eq!(line, format!("version = \"{}\"", env!("CARGO_PKG_VERSION")));
}

/// The web viewer's meta policy, directive by directive.
fn web_policy() -> Vec<(String, String)> {
    let html = read("../web/src/index.html");
    let start = html.find("Content-Security-Policy\" content=\"").unwrap() + 34;
    let end = start + html[start..].find('"').unwrap();
    html[start..end]
        .split(';')
        .map(|d| d.trim().split_once(' ').unwrap())
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}

#[test]
fn csp_is_the_web_viewers_plus_only_the_ipc_endpoints() {
    let conf = conf();
    let csp = conf["app"]["security"]["csp"].as_object().unwrap();
    let web = web_policy();
    assert_eq!(csp.len(), web.len(), "same directives");
    for (key, value) in web {
        let ours = csp[&key].as_str().unwrap();
        let want = if key == "connect-src" {
            // The web page also allows `https:` for `?src=` links (ADR 0050); the app opens
            // only files the OS hands it, so it keeps no network access.
            let local = value.replace(" https:", "");
            format!("{local} ipc: http://ipc.localhost")
        } else {
            value
        };
        assert_eq!(ours, want, "{key}");
    }
}

#[test]
fn no_remote_content_and_no_plugin_permissions() {
    let conf = conf();
    assert_eq!(
        conf["build"]["frontendDist"], "dist",
        "bundled files, never a URL"
    );
    assert!(conf["build"].get("devUrl").is_none());
    let caps: serde_json::Value = serde_json::from_str(&read("capabilities/default.json")).unwrap();
    assert!(caps.get("remote").is_none(), "no remote URL gets the IPC");
    for permission in caps["permissions"].as_array().unwrap() {
        let p = permission.as_str().unwrap();
        assert!(
            p.starts_with("allow-") || p.starts_with("core:event:allow-"),
            "unexpected permission {p}"
        );
    }
}
