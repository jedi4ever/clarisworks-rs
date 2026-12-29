//! Where inline markers go inside one output line.
//!
//! Markers open and close as a stack around text that is not white space. CommonMark only
//! takes `*` and `~` runs as markers when they "flank" the text, so three rules keep every
//! marker effective:
//!
//! - white space at a face change moves outside the markers (`** bold **` is not bold);
//! - a piece with no letter or digit (`.`, `:`, `"`) keeps the faces already open: a style
//!   change on punctuation alone is not shown;
//! - punctuation next to a marker that touches a letter on its other side moves outside
//!   it: `word**"x**` becomes `word"**x**`, and a closing marker after punctuation and
//!   before a letter (`**Note:**Text`) is written before that punctuation.

use super::escape::{escape_line_start, escape_text};

/// One inline marker kind, in nesting order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    Bold,
    Italic,
    Strike,
    Underline,
}

impl Marker {
    fn open(self) -> &'static str {
        match self {
            Marker::Bold => "**",
            Marker::Italic => "*",
            Marker::Strike => "~~",
            Marker::Underline => "<u>",
        }
    }

    fn close(self) -> &'static str {
        match self {
            Marker::Underline => "</u>",
            other => other.open(),
        }
    }
}

fn is_punctuation(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace()
}

/// The writer's state across the pieces of one paragraph.
#[derive(Default)]
pub struct Line {
    pub out: String,
    pub open: Vec<Marker>,
    /// White space waiting for the next visible text (dropped at line start and end).
    pending: String,
    /// Trailing punctuation of the last text, not written yet (raw).
    tail: String,
    pub at_line_start: bool,
    /// Just after a link's `[` (at this byte): white space before the next text moves in
    /// front of the bracket.
    trim_next: Option<usize>,
}

impl Line {
    /// A line at the start of a paragraph.
    #[must_use]
    pub fn new() -> Line {
        Line {
            at_line_start: true,
            ..Line::default()
        }
    }

    fn close_to(&mut self, keep: usize) {
        while self.open.len() > keep {
            let marker = self.open.pop().unwrap_or(Marker::Bold);
            self.out.push_str(marker.close());
        }
    }

    fn flush_tail(&mut self) {
        self.out.push_str(&escape_text(&self.tail));
        self.tail.clear();
    }

    /// Writes ready Markdown (a footnote reference, a picture) in the open faces.
    pub fn markup(&mut self, markdown: &str) {
        self.flush_tail();
        if !self.at_line_start {
            self.out.push_str(&self.pending);
        }
        self.pending.clear();
        self.out.push_str(markdown);
        self.at_line_start = false;
    }

    /// Writes document text in the faces `wanted`.
    pub fn text(&mut self, text: &str, wanted: &[Marker]) {
        let trimmed = text.trim_start();
        self.pending.push_str(&text[..text.len() - trimmed.len()]);
        let core = trimmed.trim_end();
        if core.is_empty() {
            return;
        }
        if let Some(bracket) = self.trim_next.take() {
            let line_start = self.out[..bracket].is_empty() || self.out[..bracket].ends_with('\n');
            if !line_start {
                self.out.insert_str(bracket, &self.pending);
            }
            self.pending.clear();
        }
        let wanted: Vec<Marker> = if core.chars().any(char::is_alphanumeric) {
            wanted.to_vec()
        } else {
            self.open.clone()
        };
        self.emit(&wanted, core);
        self.pending.push_str(&trimmed[core.len()..]);
    }

    fn emit(&mut self, wanted: &[Marker], core: &str) {
        let keep = self.open.iter().zip(wanted).take_while(|(a, b)| a == b).count();
        let touching = self.pending.is_empty();
        let starts_alphanumeric = core.chars().next().is_some_and(char::is_alphanumeric);
        if self.open.len() > keep && touching && starts_alphanumeric {
            self.close_to(keep);
            self.flush_tail();
        } else {
            self.flush_tail();
            self.close_to(keep);
        }
        if !self.at_line_start {
            self.out.push_str(&self.pending);
        }
        self.pending.clear();
        let mut rest = core;
        let opening = wanted.len() > keep;
        let after_letter = self.out.chars().last().is_some_and(char::is_alphanumeric);
        if opening && touching && after_letter {
            let lead = core.len() - core.trim_start_matches(is_punctuation).len();
            self.out.push_str(&escape_text(&core[..lead]));
            rest = &core[lead..];
        }
        for marker in &wanted[keep..] {
            self.out.push_str(marker.open());
            self.open.push(*marker);
        }
        let body = rest.trim_end_matches(is_punctuation);
        let whole = escape_text(rest);
        let marker_like = self.at_line_start && escape_line_start(&whole) != whole;
        if self.at_line_start && (body.is_empty() || marker_like) {
            self.out.push_str(&escape_line_start(&whole));
        } else {
            let escaped = escape_text(body);
            let escaped = if self.at_line_start {
                escape_line_start(&escaped)
            } else {
                escaped
            };
            self.out.push_str(&escaped);
            self.tail.push_str(&rest[body.len()..]);
        }
        self.at_line_start = false;
    }

    /// Closes every open marker, then writes `markdown` as [`Line::markup`] does (a link's
    /// opening bracket, so faces reopen inside the link).
    pub fn open_with(&mut self, markdown: &str) {
        self.flush_tail();
        self.close_to(0);
        self.markup(markdown);
        self.trim_next = Some(self.out.len() - markdown.len());
    }

    /// Closes every open marker and writes `markdown` right after the text, keeping the
    /// white space that follows for the next text (a link's end).
    pub fn close_with(&mut self, markdown: &str) {
        self.flush_tail();
        self.close_to(0);
        self.out.push_str(markdown);
    }

    /// Closes every open marker (end of line or paragraph); white space after is dropped.
    pub fn close_all(&mut self) {
        self.flush_tail();
        self.close_to(0);
        self.pending.clear();
    }
}
