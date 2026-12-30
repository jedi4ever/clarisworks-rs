//! The PDF writer's text faces: underline, double underline and strike-through bars, hollow
//! (outline) and shadowed letters, narrow fonts and turned text blocks, drawn back to pixels.

mod pdf_raster;

use clarisworks_render::model::{RenderItem, Rotation, TextBlock};
use clarisworks_render::style::{Rgb, TextStyle};
use pdf_raster::{ink_box, inked, is, page, pixels, text_block};

fn style(change: impl FnOnce(&mut TextStyle)) -> TextStyle {
    let mut style = TextStyle {
        size: 40.0,
        ..TextStyle::default()
    };
    change(&mut style);
    style
}

fn one(block: TextBlock) -> Vec<RenderItem> {
    vec![RenderItem::TextBlock(block)]
}

/// Inked pixels in the pixel row through `y` points.
fn row_ink(pixels: &[[u8; 4]], y: f32) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a point on the page
    let row = (y * 2.0) as usize;
    pixels[row * 200..(row + 1) * 200]
        .iter()
        .filter(|&&p| inked(p))
        .count()
}

#[test]
fn underline_double_underline_and_strike_through_draw_bars_under_and_through_the_text() {
    // Size 40: bars 2 points thick, the underline 4.8 points under the baseline (50), the
    // second bar 4 points lower, the strike 12 points above the baseline. "HH" has no ink
    // below its baseline of its own.
    let draw =
        |change: fn(&mut TextStyle)| pixels(page(one(text_block("HH", 10.0, 50.0, style(change))), None));
    let plain = draw(|_| {});
    assert_eq!(row_ink(&plain, 55.8) + row_ink(&plain, 59.8), 0);
    let under = draw(|s| s.underline = true);
    assert!(row_ink(&under, 55.8) > 100 && row_ink(&under, 59.8) == 0);
    let double = draw(|s| {
        s.underline = true;
        s.double_underline = true;
    });
    assert!(row_ink(&double, 55.8) > 100 && row_ink(&double, 57.8) == 0 && row_ink(&double, 59.8) > 100);
    let strike = draw(|s| s.strike_through = true);
    assert!(row_ink(&strike, 39.0) > row_ink(&plain, 39.0) + 50);
    // A segment of spaces only (the end of an underlined line) gets no bar.
    let spaces = text_block("   ", 10.0, 50.0, style(|s| s.underline = true));
    assert_eq!(row_ink(&pixels(page(one(spaces), None)), 55.8), 0);
}

fn count(pixels: &[[u8; 4]], test: impl Fn([u8; 4]) -> bool) -> usize {
    pixels.iter().filter(|&&p| test(p)).count()
}

#[test]
fn hollow_letters_are_outlined_and_shadowed_ones_white_inside_over_a_shadow() {
    let draw = |change: fn(&mut TextStyle)| {
        let style = TextStyle {
            size: 80.0,
            ..style(change)
        };
        pixels(page(one(text_block("H", 10.0, 90.0, style)), None))
    };
    let plain = draw(|_| {});
    let outline = draw(|s| s.outline = true);
    let shadow = draw(|s| s.shadow = true);
    let white = is(Rgb::WHITE);
    let hollow = (0..plain.len())
        .filter(|&i| inked(plain[i]) && outline[i][3] == 0)
        .count();
    assert!(
        hollow > 200,
        "an outline leaves the letters' insides empty: {hollow}"
    );
    assert_eq!(count(&outline, &white), 0, "nothing inside an outline");
    assert!(count(&shadow, &white) > 100, "white letters");
    let ((plain_right, plain_bottom), (shadow_right, shadow_bottom)) =
        (right_bottom(&plain), right_bottom(&shadow));
    assert!(
        shadow_right > plain_right && shadow_bottom > plain_bottom,
        "the shadow sits down and right"
    );
}

fn right_bottom(pixels: &[[u8; 4]]) -> (usize, usize) {
    let (_, right, _, bottom) = ink_box(pixels).unwrap();
    (right, bottom)
}

#[test]
fn narrow_fonts_squeeze_the_letters_towards_the_segment_start() {
    let wide = ink_box(&pixels(page(
        one(text_block("HHH", 10.0, 70.0, style(|s| s.size = 20.0))),
        None,
    )))
    .unwrap();
    let narrow = ink_box(&pixels(page(
        one(text_block(
            "HHH",
            10.0,
            70.0,
            style(|s| {
                s.size = 20.0;
                s.width = 0.5;
            }),
        )),
        None,
    )))
    .unwrap();
    assert!(narrow.0.abs_diff(wide.0) <= 2, "same start: {narrow:?} {wide:?}");
    assert!(narrow.1 + 5 < wide.1, "ends sooner: {narrow:?} {wide:?}");
}

#[test]
fn a_turned_block_draws_its_line_upright() {
    let mut block = text_block("HHH", 10.0, 55.0, style(|s| s.size = 20.0));
    block.rotation = Rotation::about(90.0, (50.0, 50.0));
    let (left, right, top, bottom) = ink_box(&pixels(page(one(block), None))).unwrap();
    assert!(
        bottom - top > 2 * (right - left),
        "taller than wide: {left} {right} {top} {bottom}"
    );
}
