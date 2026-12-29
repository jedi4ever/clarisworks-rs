use super::PageCursor;
use crate::model::Rect;

fn area() -> Rect {
    Rect {
        x: 72.0,
        y: 72.0,
        width: 200.0,
        height: 30.0,
    }
}

#[test]
fn oversized_content_is_placed_on_an_empty_page_without_looping() {
    let mut cursor = PageCursor::new(area());
    assert_eq!(cursor.reserve(500.0), (0, 72.0));
    assert_eq!(cursor.reserve(5.0), (1, 72.0));
}

#[test]
fn columns_fill_left_to_right_then_the_next_page() {
    let mut cursor = PageCursor::new(area());
    cursor.start_section(&[(0.0, 90.0), (110.0, 90.0)], false);
    assert_eq!(cursor.column(), (72.0, 90.0));
    assert_eq!(cursor.reserve(20.0), (0, 72.0));
    // Does not fit below: the second column starts at the section's top.
    assert_eq!(cursor.reserve(20.0), (0, 72.0));
    assert_eq!(cursor.column(), (182.0, 90.0));
    assert_eq!(cursor.reserve(20.0), (1, 72.0));
    assert_eq!(cursor.column(), (72.0, 90.0));
    cursor.next_column();
    assert_eq!((cursor.page(), cursor.column().0), (1, 182.0));
}

#[test]
fn a_section_starts_below_the_page_content_or_on_a_new_page() {
    let mut cursor = PageCursor::new(area());
    cursor.reserve(10.0);
    cursor.start_section(&[(0.0, 95.0), (105.0, 95.0)], false);
    assert_eq!(cursor.reserve(15.0), (0, 82.0));
    assert_eq!(
        cursor.reserve(10.0),
        (0, 82.0),
        "second column from the section top"
    );
    cursor.start_section(&[(0.0, 200.0)], false);
    assert_eq!(cursor.reserve(1.0), (0, 97.0), "below the deeper column");
    cursor.start_section(&[(0.0, 200.0)], true);
    assert_eq!(cursor.reserve(1.0), (1, 72.0));
    // An empty page is not skipped for a section that starts a page.
    let mut fresh = PageCursor::new(area());
    fresh.start_section(&[(0.0, 100.0)], true);
    assert_eq!(fresh.reserve(1.0), (0, 72.0));
}

#[test]
fn columns_wider_than_the_area_are_scaled_and_bad_ones_ignored() {
    let mut cursor = PageCursor::new(area());
    cursor.start_section(&[(0.0, 200.0), (200.0, 200.0)], false);
    assert_eq!(cursor.column(), (72.0, 100.0));
    cursor.start_section(&[(0.0, -5.0)], false);
    assert_eq!(cursor.column(), (72.0, 200.0));
    cursor.start_section(&[], false);
    assert_eq!(cursor.column(), (72.0, 200.0));
}

#[test]
fn a_reserve_at_the_page_bottom_shortens_that_page_only() {
    let mut cursor = PageCursor::new(area());
    cursor.set_reserve(0, 12.0);
    assert!((cursor.bottom() - 90.0).abs() < 0.001);
    assert_eq!(cursor.reserve(15.0), (0, 72.0));
    // 72 + 15 + 5 > 102 - 12: the next page, which has no reserve.
    assert_eq!(cursor.reserve(5.0), (1, 72.0));
    assert!((cursor.bottom() - 102.0).abs() < 0.001);
}
