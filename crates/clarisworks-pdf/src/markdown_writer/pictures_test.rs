use super::*;

#[test]
fn keeps_plain_destinations_and_brackets_the_others() {
    assert_eq!(link_destination("letter-picture-1.png"), "letter-picture-1.png");
    assert_eq!(
        link_destination("my letter (2)-picture-1.png"),
        "<my letter (2)-picture-1.png>"
    );
    assert_eq!(link_destination("a<b>.png"), "<a\\<b\\>.png>");
    assert_eq!(link_destination("100%.png"), "100%25.png");
    assert_eq!(link_destination("images/a b.png"), "<images/a b.png>");
}

#[test]
fn links_images_and_offers_other_files_as_plain_links() {
    let png = Some("x.png".to_string());
    assert_eq!(
        link_or_placeholder("picture 1", Some(&png), true),
        "![picture 1](x.png)"
    );
    let pict = Some("x.pct".to_string());
    assert_eq!(
        link_or_placeholder("picture 2", Some(&pict), true),
        "[picture 2](x.pct)"
    );
    let eps = Some("x.eps".to_string());
    assert_eq!(link_or_placeholder("EPS 1", Some(&eps), false), "[EPS 1](x.eps)");
    assert_eq!(link_or_placeholder("picture 3", None, true), "\\[picture 3\\]");
    assert_eq!(
        link_or_placeholder("picture 3", Some(&None), true),
        "\\[picture 3\\]"
    );
}
