//! The application's 20 built-in wallpapers (fill kind 1), as their mean colours.
//!
//! Facts (`docs/format/graphics.md`): with fill kind 1 (record byte 1 bits 2..) the fill
//! pattern byte is a 1-based wallpaper id; the wallpapers are built-in textures (16×16 or
//! 32×32 colour pictures, never stored in the file). libmwaw's default wallpaper list
//! (`ClarisWksStyleManager`, `setDefaultWallPaperList`) gives each one a representative
//! colour, used here. The textures themselves are the application's artwork and are not
//! reproduced (ADR 0030).

/// Representative colour of wallpapers 1..=20, as `0xRRGGBB`.
const WALLPAPER_COLOURS: [u32; 20] = [
    0x00dc_dcdc,
    0x0000_00cd,
    0x00ee_eeee,
    0x00ee_dd8e,
    0x00c7_1585,
    0x00c9_c9c9,
    0x00cd_853f,
    0x0069_6969,
    0x00fa_8072,
    0x0064_95ed,
    0x0046_82b4,
    0x00da_a520,
    0x00cd_5c5c,
    0x00b2_2222,
    0x008b_8682,
    0x00b0_3060,
    0x00ee_eee0,
    0x0046_82b4,
    0x00fa_8072,
    0x0050_5050,
];

/// The mean colour of wallpaper `id` (1-based) as `(r, g, b)`, `None` for an unknown id.
#[must_use]
pub fn wallpaper_colour(id: u8) -> Option<(u8, u8, u8)> {
    let index = usize::from(id).checked_sub(1)?;
    WALLPAPER_COLOURS.get(index).map(|&rgb| {
        let [_, r, g, b] = rgb.to_be_bytes();
        (r, g, b)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_wallpapers_from_one() {
        assert_eq!(wallpaper_colour(1), Some((0xdc, 0xdc, 0xdc)));
        assert_eq!(wallpaper_colour(2), Some((0, 0, 0xcd)));
        assert_eq!(wallpaper_colour(20), Some((0x50, 0x50, 0x50)));
        assert_eq!(wallpaper_colour(0), None);
        assert_eq!(wallpaper_colour(21), None);
    }
}
