//! The same five cases written with docx-rs 0.4.22, or the reason it cannot write them.

use docx_rs::{
    AlignmentType, Docx, Drawing, IndentLevel, LineSpacing, LineSpacingType, Paragraph, Pic, RelativeFromHType,
    RelativeFromVType, Run, RunChild, SpecialIndentType, Tab, TabValueType, Table, TableCell, TableRow, TextBox,
    WidthType,
};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn pack(docx: Docx) -> Result<Vec<u8>, String> {
    let mut out = std::io::Cursor::new(Vec::new());
    // US Letter with one-inch margins, as the reference (docx-rs defaults to other margins).
    let margin = docx_rs::PageMargin::new().top(1440).bottom(1440).left(1440).right(1440);
    let docx = docx
        .page_size(12240, 15840)
        .page_margin(margin)
        .created_at("2026-01-01T00:00:00Z")
        .updated_at("2026-01-01T00:00:00Z");
    catch_unwind(AssertUnwindSafe(|| docx.build().pack(&mut out)))
        .map_err(|panic| {
            panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_else(|| "panic".into())
        })?
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

fn text(t: &str) -> Run {
    Run::new().add_text(t).fonts(docx_rs::RunFonts::new().ascii("Times New Roman").hi_ansi("Times New Roman")).size(24)
}

fn tabbed(number: &str, rest: &str) -> Run {
    text(number).add_tab().add_text(rest)
}

/// Case 1: left indent 2 in, hanging 1 in, a left tab at 2 in.
pub fn hanging() -> Result<Vec<u8>, String> {
    let item = |n: &str, t: &str| {
        Paragraph::new()
            .add_run(tabbed(n, t))
            .indent(Some(2880), Some(SpecialIndentType::Hanging(1440)), None, None)
            .add_tab(Tab::new().val(TabValueType::Left).pos(2880))
            .line_spacing(LineSpacing::new().after(120))
    };
    pack(Docx::new()
        .add_paragraph(item("1.", "A hanging indent: the number sits at the first line's indent, the text at the tab stop, and every wrapped line lines up under the text, not under the number."))
        .add_paragraph(item("2.", "A second item, to show that the indent and the tab stop repeat from paragraph to paragraph.")))
}

/// Case 2: exact 18 pt lines, 10 pt before, 6 pt after.
pub fn exact() -> Result<Vec<u8>, String> {
    let long = "Exact line spacing of eighteen points, ten points before and six after each paragraph, so every baseline lands on the same place in Word as in the PDF, line after line after line.";
    let p = || {
        Paragraph::new()
            .add_run(text(long))
            .line_spacing(LineSpacing::new().line_rule(LineSpacingType::Exact).line(360).before(200).after(120))
    };
    pack(Docx::new().add_paragraph(p()).add_paragraph(p()))
}

/// Case 3: docx-rs has no shape writer and its text box writer is `unimplemented!`.
pub fn text_box_over_shape() -> Result<Vec<u8>, String> {
    let mut run = Run::new();
    run.children.push(RunChild::Drawing(Box::new(Drawing::new().text_box(TextBox::new()))));
    pack(Docx::new().add_paragraph(Paragraph::new().add_run(run)))
}

/// Case 4: a 100 x 50 pt picture at (300, 500) pt from the page's corner.
pub fn anchored_picture(png: Vec<u8>) -> Result<Vec<u8>, String> {
    let emu = |pt: u32| pt * 12_700;
    let pic = Pic::new_with_dimensions(png, 100, 50)
        .size(emu(100), emu(50))
        .floating()
        .relative_from_h(RelativeFromHType::Page)
        .relative_from_v(RelativeFromVType::Page)
        .offset_x(i32::try_from(emu(300)).unwrap())
        .offset_y(i32::try_from(emu(500)).unwrap());
    pack(Docx::new().add_paragraph(
        Paragraph::new().add_run(text("Body text; the red picture below is anchored to the page, not to this line.")).add_run(Run::new().add_image(pic)),
    ))
}

/// Case 5: a 3 x 3 table of fixed widths between two paragraphs.
pub fn table() -> Result<Vec<u8>, String> {
    let widths = [2000, 3000, 4000];
    let texts = [["Item", "Quantity", "Note"], ["Apples", "12", "Red ones"], ["Pears", "7", "Ripe"]];
    let rows = texts
        .iter()
        .map(|line| {
            TableRow::new(
                line.iter()
                    .zip(widths)
                    .map(|(t, w)| TableCell::new().add_paragraph(Paragraph::new().add_run(text(t))).width(w, WidthType::Dxa))
                    .collect(),
            )
            .row_height(360.0)
            .height_rule(docx_rs::HeightRule::Exact)
        })
        .collect();
    let _ = (AlignmentType::Left, IndentLevel::new(0));
    pack(Docx::new()
        .add_paragraph(Paragraph::new().add_run(text("Before the table.")))
        .add_table(Table::new(rows).set_grid(widths.to_vec()))
        .add_paragraph(Paragraph::new().add_run(text("After the table."))))
}
