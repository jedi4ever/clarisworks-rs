use super::*;

#[test]
fn odd_pens_hang_half_a_point_up_and_left_hairlines_down_and_right() {
    assert_eq!(pen_shift(1.0), 0.5);
    assert_eq!(pen_shift(3.0), 0.5);
    assert_eq!(pen_shift(2.0), 0.0);
    assert_eq!(pen_shift(6.0), 0.0);
    assert_eq!(pen_shift(4.0 / 256.0), -0.5, "a hairline");
}

#[test]
fn moving_a_line_moves_both_ends() {
    let line = ShapeGeometry::Line {
        from: (1.0, 2.0),
        to: (3.0, 4.0),
    };
    assert_eq!(
        moved(line, -0.5, -0.5),
        ShapeGeometry::Line {
            from: (0.5, 1.5),
            to: (2.5, 3.5)
        }
    );
}

#[test]
fn a_slanted_pen_6_line_sweeps_the_hexagon_appleworks_prints() {
    // `347 183 -6 6 453 207 6 347 177 @a`: (347, 177) (353, 177) (453, 207) (453, 213)
    // (447, 213) (347, 183).
    let mut hull = pen_sweep((350.0, 180.0), (450.0, 210.0), 6.0);
    hull.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
    assert_eq!(
        hull,
        vec![
            (347.0, 177.0),
            (347.0, 183.0),
            (353.0, 177.0),
            (447.0, 213.0),
            (453.0, 207.0),
            (453.0, 213.0)
        ]
    );
}

#[test]
fn a_level_pen_3_line_covers_its_ends_plus_the_pen() {
    // `203 98 159.5 @c` with `3 lw`: x 98 to 301, y 158 to 161 for ends at (100, 160), (300, 160).
    let hull = pen_sweep((100.0, 160.0), (300.0, 160.0), 3.0);
    let xs = hull.iter().map(|p| p.0);
    let ys = hull.iter().map(|p| p.1);
    assert_eq!(xs.clone().fold(f32::INFINITY, f32::min), 98.0);
    assert_eq!(xs.fold(f32::NEG_INFINITY, f32::max), 301.0);
    assert_eq!(ys.clone().fold(f32::INFINITY, f32::min), 158.0);
    assert_eq!(ys.fold(f32::NEG_INFINITY, f32::max), 161.0);
    assert_eq!(hull.len(), 4, "a rectangle: {hull:?}");
}
