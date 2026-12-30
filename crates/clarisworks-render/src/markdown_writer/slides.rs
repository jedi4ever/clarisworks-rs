//! A presentation as Markdown: per slide in show order a `## Slide N: name` heading, the
//! slide's text boxes (the master's left out) and, when its notes page has text, an
//! italic *Notes:* line and the notes. Pictures follow at the end with the others.

use super::paragraphs::{frame_paragraphs, Face, Inline, MdParagraph};
use super::placement::PicturePlaces;
use clarisworks::{Document, Encoding};

/// The parts of a presentation, or `None` for a document without slides.
pub fn slide_parts(doc: &Document, encoding: Encoding) -> Option<Vec<(Vec<MdParagraph>, PicturePlaces)>> {
    let show = doc.presentation.as_ref().filter(|s| !s.slides.is_empty())?;
    let mut parts = Vec::new();
    for (index, slide) in show.slides.iter().enumerate() {
        let name = encoding.decode(&slide.entry.name);
        let title = if name.trim().is_empty() {
            format!("Slide {}", index + 1)
        } else {
            format!("Slide {}: {}", index + 1, name.trim())
        };
        parts.push((
            vec![labelled(title, Face::default(), Some("Heading 2"))],
            PicturePlaces::default(),
        ));
        parts.extend(texts(doc, slide.entry.zone_id, encoding));
        let notes = slide
            .notes_zone
            .map(|zone| texts(doc, zone, encoding))
            .unwrap_or_default();
        if notes.iter().any(|(paragraphs, _)| has_text(paragraphs)) {
            let italic = Face {
                italic: true,
                ..Face::default()
            };
            parts.push((
                vec![labelled("Notes:".into(), italic, None)],
                PicturePlaces::default(),
            ));
            parts.extend(notes);
        }
    }
    Some(parts)
}

/// The paragraphs of every text box zone `zone` shows.
fn texts(doc: &Document, zone: u16, encoding: Encoding) -> Vec<(Vec<MdParagraph>, PicturePlaces)> {
    doc.slide_text_zones(zone)
        .into_iter()
        .filter_map(|id| doc.text_frames.iter().find(|f| f.zone_id == id))
        .map(|frame| (frame_paragraphs(doc, frame, encoding), PicturePlaces::default()))
        .collect()
}

fn has_text(paragraphs: &[MdParagraph]) -> bool {
    paragraphs.iter().any(|p| !p.plain().trim().is_empty())
}

/// A one-line paragraph; a heading when `style` names one (`headings::level_from_style_name`).
fn labelled(text: String, face: Face, style: Option<&str>) -> MdParagraph {
    MdParagraph {
        inlines: vec![Inline::Text {
            text,
            face,
            size: 12.0,
        }],
        style_name: style.map(str::to_owned),
        ..MdParagraph::default()
    }
}
