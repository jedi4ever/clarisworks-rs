//! Baseline uncompressed TIFF, the image data of QuickTime `'tiff'`
//! pictures (AppleWorks 6 stores pasted photos this way). Only what those
//! pictures use is read: one IFD, 8-bit samples, no compression, chunky
//! RGB (3 or 4 samples), grey or palette (1 sample), any number of strips.
//! Tags and types: TIFF 6.0 specification, sections 2 and 8. Corpus: the
//! private `'tiff'` pictures are big-endian, one strip, 3 × 8-bit RGB
//! (124) or 8-bit palette with a 768-entry `ColorMap` (1).

/// Decoded pixels, `width × height × 4` bytes R G B A.
pub struct TiffImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Larger images are refused (the PICT decoder's raster budget is
/// smaller still).
const MAX_PIXELS: u64 = 64 * 1024 * 1024;

/// The image, or `None` when the TIFF is not a baseline uncompressed
/// 8-bit RGB or grey image or does not validate.
#[must_use]
pub fn decode_uncompressed_tiff(data: &[u8]) -> Option<TiffImage> {
    let tiff = Tiff::new(data)?;
    let ifd = tiff.u32(4)? as usize;
    let mut fields = Fields::default();
    for index in 0..usize::from(tiff.u16(ifd)?) {
        fields.read(&tiff, ifd + 2 + 12 * index)?;
    }
    fields.decode(&tiff)
}

struct Tiff<'a> {
    data: &'a [u8],
    big_endian: bool,
}

impl<'a> Tiff<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        let big_endian = match data.get(..4)? {
            b"MM\x00\x2a" => true,
            b"II\x2a\x00" => false,
            _ => return None,
        };
        Some(Tiff { data, big_endian })
    }

    fn bytes<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.data.get(at..at.checked_add(N)?)?.try_into().ok()
    }

    fn u16(&self, at: usize) -> Option<u16> {
        let b = self.bytes::<2>(at)?;
        Some(if self.big_endian {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let b = self.bytes::<4>(at)?;
        Some(if self.big_endian {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    }

    /// Value `index` of the SHORT (3) or LONG (4) field at `entry`: the
    /// values sit in the entry when they fit in 4 bytes, else at the
    /// offset stored there.
    fn value(&self, entry: usize, index: usize) -> Option<u32> {
        let (kind, count) = (self.u16(entry + 2)?, self.u32(entry + 4)? as usize);
        let size = match kind {
            3 => 2,
            4 => 4,
            _ => return None,
        };
        if index >= count {
            return None;
        }
        let inline = count.checked_mul(size)? <= 4;
        let base = if inline {
            entry + 8
        } else {
            self.u32(entry + 8)? as usize
        };
        let at = base.checked_add(size * index)?;
        if size == 2 {
            self.u16(at).map(u32::from)
        } else {
            self.u32(at)
        }
    }
}

/// The IFD fields a baseline image needs; strip fields keep their entry
/// offset (they are arrays).
#[derive(Default)]
struct Fields {
    width: u32,
    height: u32,
    bits: u32,
    compression: u32,
    photometric: u32,
    samples: u32,
    planar: u32,
    strip_offsets: Option<usize>,
    strip_counts: Option<usize>,
    /// Entry offset of the `ColorMap` (320): 256 red, then green, then
    /// blue 16-bit values.
    color_map: Option<usize>,
}

impl Fields {
    fn read(&mut self, tiff: &Tiff, entry: usize) -> Option<()> {
        let first = || tiff.value(entry, 0);
        match tiff.u16(entry)? {
            256 => self.width = first()?,
            257 => self.height = first()?,
            258 => self.bits = first()?,
            259 => self.compression = first()?,
            262 => self.photometric = first()?,
            273 => self.strip_offsets = Some(entry),
            277 => self.samples = first()?,
            279 => self.strip_counts = Some(entry),
            284 => self.planar = first()?,
            320 => self.color_map = Some(entry),
            _ => {}
        }
        Some(())
    }

    fn decode(&self, tiff: &Tiff) -> Option<TiffImage> {
        let palette = match (self.photometric, self.samples, self.color_map) {
            (1, 1, _) => Some(grey_palette()),
            (3, 1, Some(map)) => Some(color_palette(tiff, map)?),
            _ => None,
        };
        let rgb = self.photometric == 2 && matches!(self.samples, 3 | 4);
        let baseline = self.bits == 8 && self.compression == 1 && self.planar <= 1;
        let pixels = u64::from(self.width) * u64::from(self.height);
        if !(palette.is_some() || rgb) || !baseline || pixels == 0 || pixels > MAX_PIXELS {
            return None;
        }
        let samples = self.samples as usize;
        let needed = usize::try_from(pixels).ok()?.checked_mul(samples)?;
        let (offsets, counts) = (self.strip_offsets?, self.strip_counts?);
        let mut raw = Vec::with_capacity(needed.min(tiff.data.len()));
        let mut strip = 0;
        while raw.len() < needed {
            let at = tiff.value(offsets, strip)? as usize;
            let len = tiff.value(counts, strip)? as usize;
            raw.extend_from_slice(tiff.data.get(at..at.checked_add(len)?)?);
            strip += 1;
        }
        let rgba = raw[..needed]
            .chunks_exact(samples)
            .flat_map(|p| match &palette {
                Some(colors) => colors[usize::from(p[0])],
                None => [p[0], p[1], p[2], 255],
            })
            .collect();
        Some(TiffImage {
            width: self.width,
            height: self.height,
            rgba,
        })
    }
}

fn grey_palette() -> Vec<[u8; 4]> {
    (0..=255).map(|v| [v, v, v, 255]).collect()
}

/// The 256 colours of a `ColorMap`, keeping the high byte of each value.
fn color_palette(tiff: &Tiff, map: usize) -> Option<Vec<[u8; 4]>> {
    let high = |index: usize| tiff.value(map, index).map(|v| (v >> 8).to_be_bytes()[3]);
    (0..256)
        .map(|i| Some([high(i)?, high(256 + i)?, high(512 + i)?, 255]))
        .collect()
}
