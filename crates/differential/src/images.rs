//! Compares the pictures we find with the ones libmwaw's debug build dumps
//! (`corpus/oracle-images/<source>/<file>/`, from `make image-oracle`).
//! Our side is every PICT picture plus every embedded EPS program.

use clarisworks::parse;
use std::collections::BTreeSet;
use std::path::Path;

/// Picture counts for one corpus file.
pub struct ImageResult {
    pub name: String,
    /// Pictures both sides found (byte-identical).
    pub shared: usize,
    /// Pictures only libmwaw found.
    pub missed: usize,
    /// Pictures only we found.
    pub extra: usize,
}

pub fn compare_all(root: &Path, names: &[String]) -> Vec<ImageResult> {
    names.iter().map(|name| compare_file(root, name)).collect()
}

fn compare_file(root: &Path, name: &str) -> ImageResult {
    let ours: BTreeSet<Vec<u8>> = std::fs::read(root.join("files").join(name))
        .ok()
        .and_then(|bytes| parse(&bytes).ok())
        .map_or_else(BTreeSet::new, |doc| {
            // libmwaw dumps embedded EPS as a picture too (`PICT-<n>`).
            // libmwaw dumps a QuickTime record's image data alone (`readNamedPict`).
            let pictures = doc.pictures.into_iter().map(|p| match p.format {
                clarisworks::PictureFormat::QuickTimeRecord => {
                    p.quicktime_payload().unwrap_or_default().to_vec()
                }
                clarisworks::PictureFormat::Pict => p.data,
            });
            pictures
                .chain(doc.postscript.into_iter().map(|p| p.data))
                .collect()
        });
    let oracle = oracle_pictures(&root.join("oracle-images").join(name));
    ImageResult {
        name: name.to_string(),
        shared: ours.intersection(&oracle).count(),
        missed: oracle.difference(&ours).count(),
        extra: ours.difference(&oracle).count(),
    }
}

/// libmwaw may dump one picture twice (two references); the set removes repeats.
fn oracle_pictures(dir: &Path) -> BTreeSet<Vec<u8>> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return BTreeSet::new();
    };
    entries
        .filter_map(|e| std::fs::read(e.ok()?.path()).ok())
        .collect()
}
