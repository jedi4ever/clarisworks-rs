//! Record pictures (`DataPict`) on the public stationery databases (`make corpus`); each
//! check is skipped when its file is absent.

use clarisworks::{parse, CellValue, Encoding};

fn corpus_file(relative: &str) -> Option<Vec<u8>> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files")
            .join(relative);
    let bytes = std::fs::read(&path).ok();
    if bytes.is_none() {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
    }
    bytes
}

#[test]
fn every_product_has_its_own_picture() {
    let Some(bytes) = corpus_file("infinite-mac/ClarisWorks Stationery__Product Brochure") else {
        return;
    };
    let doc = parse(&bytes).unwrap();
    let db = &doc.databases[0];
    assert_eq!(db.record_pictures.iter().flatten().count(), 5);
    let name = db
        .fields
        .iter()
        .position(|f| f.name == b"Product Name")
        .expect("name field");
    let picture = db
        .fields
        .iter()
        .position(|f| f.name == b"Picture")
        .expect("picture field");
    let size_of = |product: &str| {
        let record = db
            .records
            .iter()
            .position(|r| matches!(&r[name], CellValue::Text(t) if Encoding::MacRoman.decode(t) == product))
            .expect("product");
        let index = db.record_picture(record, picture).expect("a picture");
        (doc.pictures[index].width(), doc.pictures[index].height())
    };
    // Entry 0 (binoculars, 177 x 76) belongs to picture id 1, entry 1 (a photo) to id 2.
    assert_eq!(size_of("Binoculars"), (177, 76));
    assert_eq!(size_of("Oregon Coast Poster"), (180, 121));
    assert_eq!(size_of("Sunglasses"), (140, 107));
}

#[test]
fn the_photo_album_has_two_photos() {
    let Some(bytes) = corpus_file("infinite-mac/ClarisWorks Stationery__Photo Album") else {
        return;
    };
    let doc = parse(&bytes).unwrap();
    assert_eq!(doc.databases[0].record_pictures.iter().flatten().count(), 2);
}
