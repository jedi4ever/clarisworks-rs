mod support;

use clarisworks::{parse, TokenKind};
use support::tokens::{token_blocks, TokenSpec};
use support::{document, text_frame, TextFrameSpec};

fn frame_with_tokens(generation: u8, text: &'static [u8], tokens: &[TokenSpec]) -> Vec<u8> {
    let mut spec = TextFrameSpec::main(generation, vec![text]);
    spec.tokens = token_blocks(generation, tokens);
    text_frame(&spec)
}

#[test]
fn reads_each_token_type_in_every_generation() {
    for generation in [1u8, 2, 4, 5, 6] {
        let mut page = TokenSpec::new(3, 2, 0);
        page.variant = 3;
        let tokens = [
            TokenSpec::new(0, 0, 7),
            TokenSpec::new(1, 1, 9),
            TokenSpec::new(2, 2, 0),
            page,
            TokenSpec::new(4, 12, 0),
        ];
        let frame = frame_with_tokens(generation, b"\x02\x03\x06\x06x\0", &tokens);
        let doc = parse(&document(generation, &[frame])).unwrap();
        let main = doc.main_text_frame().expect("frame still parses");
        let kinds: Vec<_> = main.tokens.iter().map(|t| t.kind.clone()).collect();
        let expected = [
            TokenKind::Footnote { zone_id: 7 },
            TokenKind::Graphic { zone_id: 9 },
            TokenKind::PageNumber,
            TokenKind::PageCount,
            TokenKind::Unknown(12),
        ];
        assert_eq!(kinds, expected, "generation {generation}");
        assert_eq!(main.tokens[1].position, 1);
    }
}

#[test]
fn reads_field_names_stored_after_the_token_block() {
    let tokens = [
        TokenSpec::field(5, b"student name"),
        TokenSpec::field(6, b"grade"),
    ];
    let frame = frame_with_tokens(5, b"Dear \x02\x02:\0", &tokens);
    let doc = parse(&document(5, &[frame])).unwrap();
    let main = doc.main_text_frame().expect("frame");
    assert_eq!(main.text, b"Dear \x02\x02:");
    let names: Vec<_> = main
        .tokens
        .iter()
        .map(|t| match &t.kind {
            TokenKind::Field { name } => name.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(names, [b"student name".to_vec(), b"grade".to_vec()]);
}

#[test]
fn a_token_block_of_the_wrong_size_is_skipped_but_the_frame_is_kept() {
    let mut spec = TextFrameSpec::main(5, vec![b"text\0"]);
    spec.tokens = vec![0, 0, 0, 5, 1, 2, 3, 4, 5];
    let doc = parse(&document(5, &[text_frame(&spec)])).unwrap();
    let main = doc.main_text_frame().expect("frame");
    assert_eq!(main.text, b"text");
    assert_eq!(main.tokens, vec![]);
}

#[test]
fn never_panics_on_truncated_token_data() {
    let tokens = [TokenSpec::new(0, 0, 2), TokenSpec::field(1, b"name")];
    let bytes = document(6, &[frame_with_tokens(6, b"\x02\x02\0", &tokens)]);
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}
