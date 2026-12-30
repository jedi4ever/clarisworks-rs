use super::*;

fn get(path: &str) -> Request {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    Request {
        method: "GET".into(),
        path: path.into(),
        query: query.into(),
    }
}

fn builder() -> SiteBuilder {
    let dist = crate::paths::scratch_dir("site");
    std::fs::write(dist.join("index.html"), "<p>viewer</p>").unwrap();
    Site::builder(dist)
        .file("a.cwk", b"bytes".to_vec())
        .page("host.html", "<p>host</p>")
}

#[test]
fn serves_dist_under_the_base_path_with_index_for_folders() {
    let site = builder();
    let index = site.route(&get("/clarisworks-rs/?src=x"));
    assert_eq!(
        (index.status, index.body.as_slice()),
        (200, &b"<p>viewer</p>"[..])
    );
    assert_eq!(site.route(&get("/index.html")).status, 404);
    assert_eq!(site.route(&get("/clarisworks-rs/../Cargo.toml")).status, 404);
    assert_eq!(site.route(&get("/clarisworks-rs/missing.js")).status, 404);
    std::fs::remove_dir_all(&site.dist).unwrap();
}

#[test]
fn serves_added_files_with_and_without_cors_and_host_pages() {
    let site = builder();
    let cors = site.route(&get("/files/a.cwk"));
    assert_eq!(cors.body, b"bytes");
    assert!(cors.headers.iter().any(|h| h == "Access-Control-Allow-Origin: *"));
    let plain = site.route(&get("/nocors/a.cwk"));
    assert_eq!(plain.body, b"bytes");
    assert_eq!(plain.headers.len(), 0);
    assert_eq!(site.route(&get("/pages/host.html")).body, b"<p>host</p>");
    assert_eq!(site.route(&get("/files/other.cwk")).status, 404);
    assert_eq!(site.route(&get("/favicon.ico")).status, 204);
    std::fs::remove_dir_all(&site.dist).unwrap();
}
