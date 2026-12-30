use super::*;
use crate::model::ImageItem;
use crate::model::RgbaImage;

fn image_at(x: f32, y: f32) -> PlacedItem {
    PlacedItem {
        page: 0,
        item: RenderItem::Image(ImageItem {
            rect: Rect {
                x,
                y,
                width: 50.0,
                height: 40.0,
            },
            image: RgbaImage {
                width: 1,
                height: 1,
                pixels: vec![0; 4],
                jpeg: None,
                pdf: None,
            },
            rotation: None,
            mirrored: false,
        }),
    }
}

fn page(page: usize, x: f32, y: f32, cells: (f32, f32)) -> SheetPage {
    SheetPage {
        page,
        sheet: Rect {
            x,
            y,
            width: 500.0,
            height: 700.0,
        },
        cells,
    }
}

#[test]
fn an_object_right_of_the_first_band_goes_on_the_next_page_at_its_offset() {
    let pages = [page(0, 0.0, 0.0, (36.0, 36.0)), page(1, 500.0, 0.0, (36.0, 36.0))];
    let moved = place_on_pages(
        vec![image_at(36.0 + 530.0, 36.0 + 10.0)],
        &pages,
        (36.0, 36.0),
        None,
    );
    assert_eq!(moved[0].page, 1);
    assert_eq!(item_box(&moved[0].item).map(|r| (r.x, r.y)), Some((66.0, 46.0)));
}

#[test]
fn an_object_outside_a_saved_print_range_is_left_out() {
    // The page's part of the sheet is 500 points wide, the saved range only 480: the
    // object starts inside it, its centre past it.
    let pages = [page(0, 0.0, 0.0, (36.0, 36.0))];
    let past_range = || vec![image_at(36.0 + 470.0, 36.0 + 10.0)];
    let inside = vec![image_at(36.0 + 400.0, 36.0 + 10.0)];
    assert_eq!(place_on_pages(inside, &pages, (36.0, 36.0), Some(480.0)).len(), 1);
    assert_eq!(
        place_on_pages(past_range(), &pages, (36.0, 36.0), Some(480.0)).len(),
        0
    );
    assert_eq!(place_on_pages(past_range(), &pages, (36.0, 36.0), None).len(), 1);
}

#[test]
fn headings_shift_objects_with_the_cells() {
    let pages = [page(0, 0.0, 0.0, (66.0, 50.0))];
    let moved = place_on_pages(vec![image_at(46.0, 46.0)], &pages, (36.0, 36.0), None);
    assert_eq!(item_box(&moved[0].item).map(|r| (r.x, r.y)), Some((76.0, 60.0)));
}

#[test]
fn the_extent_is_the_farthest_corner_from_a1() {
    let items = [image_at(36.0, 36.0), image_at(600.0, 100.0)];
    assert_eq!(objects_extent(&items, (36.0, 36.0)), Some((614.0, 104.0)));
    assert_eq!(objects_extent(&[], (0.0, 0.0)), None);
}
