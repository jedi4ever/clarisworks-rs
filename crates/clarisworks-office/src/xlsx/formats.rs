//! Cell formats: ClarisWorks number formats as Excel format codes, and each cell's font,
//! alignment, wrap, borders and fill as an Excel format.
//!
//! Fonts get the same metric-compatible stand-ins as the DOCX (Times New Roman, Arial,
//! Courier New); a cell without a font run uses Arial 9 pt (AppleWorks' Geneva 9).

use clarisworks::{
    CellAlignment, CellFormat, CharRun, DateFormat, Document, Encoding, NumberFormat, TimeFormat,
    BORDER_BOTTOM, BORDER_LEFT, BORDER_RIGHT, BORDER_TOP,
};
use clarisworks_render::internals::fonts::family_for_font_name;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, FormatUnderline};

/// The Excel format code of `format`; `None` for General.
#[must_use]
pub fn number_format(format: &CellFormat) -> Option<String> {
    let digits = usize::from(format.digits.min(15));
    let decimals = if digits == 0 {
        String::new()
    } else {
        format!(".{}", "0".repeat(digits))
    };
    let signed = |body: String| {
        if format.negative_in_parentheses {
            format!("{body};({body})")
        } else {
            body
        }
    };
    let grouped = if format.thousands { "#,##0" } else { "0" };
    Some(match format.number {
        NumberFormat::General | NumberFormat::Other(_) => return None,
        NumberFormat::Currency => signed(format!("$#,##0{decimals}")),
        NumberFormat::Percent => signed(format!("0{decimals}%")),
        NumberFormat::Scientific => format!("0{decimals}E+00"),
        NumberFormat::Fixed => signed(format!("{grouped}{decimals}")),
        NumberFormat::Date(date) => date_code(date).to_string(),
        NumberFormat::Time(time) => time_code(time).to_string(),
    })
}

/// Whether numbers in `format` are dates (days since 1904, to be moved to Excel's 1900 days).
#[must_use]
pub fn is_date(format: &CellFormat) -> bool {
    matches!(format.number, NumberFormat::Date(_))
}

fn date_code(date: DateFormat) -> &'static str {
    match date {
        DateFormat::Numeric => "mm/dd/yy",
        DateFormat::MonthNameShortYear => "mmmm d, yy",
        DateFormat::MonthName => "mmmm d, yyyy",
        DateFormat::AbbreviatedWeekday => "ddd, mmm d yy",
        DateFormat::Weekday => "dddd, mmmm d yyyy",
    }
}

fn time_code(time: TimeFormat) -> &'static str {
    match time {
        TimeFormat::HourMinute12 => "hh:mm AM/PM",
        TimeFormat::HourMinuteSecond12 => "hh:mm:ss AM/PM",
        TimeFormat::HourMinute24 => "hh:mm",
        TimeFormat::HourMinuteSecond24 => "hh:mm:ss",
    }
}

/// What a cell looks like, gathered from the document.
#[derive(Debug, Clone, Copy, Default)]
pub struct CellLook<'a> {
    /// The number format.
    pub format: CellFormat,
    /// The cell's font run.
    pub font: Option<&'a CharRun>,
    /// The cell's fill colour.
    pub fill: Option<clarisworks::Rgb>,
    /// Bold regardless of the font run (database field names).
    pub bold: bool,
}

/// The Excel format for a cell.
#[must_use]
pub fn cell_format(doc: &Document, encoding: Encoding, look: &CellLook) -> Format {
    let mut format = Format::new().set_font_name("Arial").set_font_size(9);
    if let Some(run) = look.font {
        if let Some(name) = doc.font_name(run.font_id) {
            let family = family_for_font_name(&encoding.decode(name));
            format = format.set_font_name(crate::docx::font_name(family));
        }
        if run.size > 0 {
            format = format.set_font_size(f64::from(run.size));
        }
        if run.face.bold() {
            format = format.set_bold();
        }
        if run.face.italic() {
            format = format.set_italic();
        }
        if run.strike_through() {
            format = format.set_font_strikethrough();
        }
        if run.double_underline() {
            format = format.set_underline(FormatUnderline::Double);
        } else if run.underline() {
            format = format.set_underline(FormatUnderline::Single);
        }
        if let Some(c) = run.color.filter(|c| (c.r, c.g, c.b) != (0, 0, 0)) {
            format = format.set_font_color(rgb(c.r, c.g, c.b));
        }
    }
    if look.bold {
        format = format.set_bold();
    }
    if let Some(code) = number_format(&look.format) {
        format = format.set_num_format(code);
    }
    format = match look.format.alignment {
        CellAlignment::General => format,
        CellAlignment::Left => format.set_align(FormatAlign::Left),
        CellAlignment::Center => format.set_align(FormatAlign::Center),
        CellAlignment::Right => format.set_align(FormatAlign::Right),
    };
    if look.format.wrap {
        format = format.set_text_wrap();
    }
    let sides = look.format.borders;
    let border = |bit: u8| {
        if sides & bit != 0 {
            FormatBorder::Thin
        } else {
            FormatBorder::None
        }
    };
    format = format
        .set_border_left(border(BORDER_LEFT))
        .set_border_top(border(BORDER_TOP))
        .set_border_right(border(BORDER_RIGHT))
        .set_border_bottom(border(BORDER_BOTTOM));
    if let Some(fill) = look.fill.filter(|c| (c.r, c.g, c.b) != (255, 255, 255)) {
        format = format.set_background_color(rgb(fill.r, fill.g, fill.b));
    }
    format
}

fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::RGB((u32::from(red) << 16) | (u32::from(green) << 8) | u32::from(blue))
}

#[cfg(test)]
#[path = "formats_test.rs"]
mod tests;
