//! Writes the spike's files into OUT (argument): `<case>.reference.pdf` (our PDF writer),
//! `<case>.ours.docx` (our DOCX writer), `<case>.docx-rs.docx` or `<case>.docx-rs.failed`,
//! and `determinism.txt` (whether each writer gives the same bytes twice).

use clarisworks_render::internals::fonts::FontSet;
use spike_docx_rs::{cases, with_docx_rs, Case};
use std::fmt::Write;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("usage: spike-docx-rs OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let fonts = FontSet::bundled().unwrap();
    let mut all: Vec<Case> = cases::text_cases(&fonts);
    all.extend(cases::placed_cases(&fonts));
    all.push(cases::table_case(&fonts));
    let red = clarisworks_render::model::RgbaImage {
        width: 100,
        height: 50,
        pixels: [255, 0, 0, 255].repeat(5000),
        jpeg: None,
        pdf: None,
    };
    let png = clarisworks_render::encode_png(&red).unwrap();
    let docx_rs: [fn(Vec<u8>) -> Result<Vec<u8>, String>; 5] = [
        |_| with_docx_rs::hanging(),
        |_| with_docx_rs::exact(),
        |_| with_docx_rs::text_box_over_shape(),
        with_docx_rs::anchored_picture,
        |_| with_docx_rs::table(),
    ];
    let mut report = String::new();
    for (case, write) in all.iter().zip(docx_rs) {
        let pdf = clarisworks_render::write_pdf(std::slice::from_ref(&case.reference)).unwrap();
        std::fs::write(out.join(format!("{}.reference.pdf", case.name)), pdf).unwrap();
        let ours = clarisworks_office::docx::write_docx(&case.ours).unwrap();
        let again = clarisworks_office::docx::write_docx(&case.ours).unwrap();
        std::fs::write(out.join(format!("{}.ours.docx", case.name)), &ours).unwrap();
        let _ = writeln!(report, "{} ours deterministic: {}", case.name, ours == again);
        match (write(png.clone()), write(png.clone())) {
            (Ok(a), Ok(b)) => {
                std::fs::write(out.join(format!("{}.docx-rs.docx", case.name)), &a).unwrap();
                let _ = writeln!(report, "{} docx-rs deterministic: {}", case.name, a == b);
            }
            (Err(reason), _) | (_, Err(reason)) => {
                std::fs::write(out.join(format!("{}.docx-rs.failed", case.name)), &reason).unwrap();
                let _ = writeln!(report, "{} docx-rs failed: {reason}", case.name);
            }
        }
    }
    std::fs::write(out.join("determinism.txt"), &report).unwrap();
    print!("{report}");
}
