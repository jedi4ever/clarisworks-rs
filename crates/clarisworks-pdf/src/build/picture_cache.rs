//! Decoded pictures, kept while one document is laid out so a picture placed several
//! times (repeated on every page, or shown by two frames) is decoded once. The cache lives
//! on the laying-out thread and is emptied when the layout ends.

use crate::model::RgbaImage;
use crate::pict::decode_picture;
use clarisworks::Picture;
use std::cell::RefCell;
use std::collections::HashMap;

/// (file offset, data length) of a picture.
type Key = (usize, usize);

thread_local! {
    static CACHE: RefCell<Option<HashMap<Key, Option<RgbaImage>>>> = const { RefCell::new(None) };
}

/// Runs `layout` with the cache on; nested calls share the outer cache.
pub fn with_picture_cache<T>(layout: impl FnOnce() -> T) -> T {
    let outer = CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let outer = cache.is_some();
        if !outer {
            *cache = Some(HashMap::new());
        }
        outer
    });
    let result = layout();
    if !outer {
        CACHE.with(|cache| cache.borrow_mut().take());
    }
    result
}

/// [`decode_picture`], through the cache when one is on.
#[must_use]
pub fn decode_cached(picture: &Picture) -> Option<RgbaImage> {
    let key = (picture.offset, picture.data.len());
    let hit = CACHE.with(|cache| cache.borrow().as_ref().map(|map| map.get(&key).cloned()));
    match hit {
        Some(Some(image)) => image,
        Some(None) => {
            let image = decode_picture(picture);
            CACHE.with(|cache| {
                if let Some(map) = cache.borrow_mut().as_mut() {
                    map.insert(key, image.clone());
                }
            });
            image
        }
        None => decode_picture(picture),
    }
}

/// Pictures decoded in the current cache (tests).
#[cfg(test)]
fn cached_count() -> usize {
    CACHE.with(|cache| cache.borrow().as_ref().map_or(0, HashMap::len))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clarisworks::{Frame, PictureFormat, PictureKind};

    fn picture(offset: usize) -> Picture {
        Picture {
            offset,
            kind: PictureKind::Embedded,
            format: PictureFormat::QuickTimeRecord,
            version: 0,
            frame: Frame {
                top: 0,
                left: 0,
                bottom: 1,
                right: 1,
            },
            quicktime: None,
            data: vec![0; 4],
        }
    }

    #[test]
    fn a_picture_used_twice_is_decoded_once() {
        with_picture_cache(|| {
            let _ = decode_cached(&picture(10));
            let _ = decode_cached(&picture(10));
            assert_eq!(cached_count(), 1);
            let _ = decode_cached(&picture(20));
            with_picture_cache(|| assert_eq!(cached_count(), 2, "nested layouts share the cache"));
        });
        assert_eq!(cached_count(), 0, "emptied when the layout ends");
        let _ = decode_cached(&picture(10));
        assert_eq!(cached_count(), 0, "no cache outside a layout");
    }
}
