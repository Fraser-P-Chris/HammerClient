//! Where each map picture goes and in which order (CLIENT.md §4.2, §4.3).
//! Pure data, no Bevy: `main.rs` turns the list into sprites, and the
//! fingerprint test compares it with the converter's check.
//!
//! Steps 1, 2.1, 2.3 and 2.4 of the drawing order: a square's character
//! comes after its walls and object (`order_key`). Step 2.2, redrawing a
//! character over the nearer floors that cover it, is not done yet.

use crate::map::Map;
use crate::tileset::{Layer, TileId, Tileset};

pub const HALF_W: i32 = 64;
pub const HALF_H: i32 = 32;
pub const LEVEL_H: i32 = 48;

/// Screen position of a square's anchor at zoom 1 (y grows downwards).
pub fn anchor(x: i32, y: i32, level: i32) -> [i32; 2] {
    [(x - y) * HALF_W - HALF_W, (x + y) * HALF_H - level * LEVEL_H - HALF_H]
}

/// One picture placed on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub square: [i32; 3],
    pub layer: Layer,
    pub tile: TileId,
    pub sheet: usize,
    /// The picture's top-left corner on screen (y down), zoom 1.
    pub left: i32,
    pub top: i32,
}

/// All squares in drawing order: by x + y, then x (CLIENT.md §4.3).
pub fn square_order(width: i32, height: i32) -> Vec<[i32; 2]> {
    let mut squares: Vec<[i32; 2]> = (0..width).flat_map(|x| (0..height).map(move |y| [x, y])).collect();
    squares.sort_by_key(|&[x, y]| (x + y, x));
    squares
}

/// Sort key of a picture in the drawing order (CLIENT.md §4.3): square
/// (by x + y, then x), level, then slot: 0 floor, 1 left wall, 2 right
/// wall, 3 object, 4 character.
pub fn order_key(square: [i32; 3], slot: u8) -> (i32, i32, i32, u8) {
    (square[0] + square[1], square[0], square[2], slot)
}

/// Slot of a character in `order_key`.
pub const CHARACTER_SLOT: u8 = 4;

/// Every drawn picture of the whole map, in drawing order: squares
/// further back first, each square from level 0 up, and on each level
/// floor, left wall, right wall, object. Tiles with no picture
/// (`image = none`) are left out.
pub fn placements(map: &Map, ts: &Tileset) -> Vec<Placement> {
    let mut out = Vec::new();
    for [x, y] in square_order(map.info.width, map.info.height) {
        for level in 0..map.info.levels {
            let slots = map.at(x, y, level).expect("square inside map");
            let a = anchor(x, y, level);
            for (layer, slot) in Layer::ALL.into_iter().zip(slots) {
                let Some(tile) = *slot else { continue };
                let t = ts.tile(tile);
                let Some(sheet) = t.sheet else { continue };
                out.push(Placement {
                    square: [x, y, level],
                    layer,
                    tile,
                    sheet,
                    left: a[0] + t.offset[0],
                    top: a[1] + t.offset[1],
                });
            }
        }
    }
    out
}

/// The screen box (left, top, right, bottom; y down, zoom 1) of the
/// play area's level-0 floors, for placing the camera.
pub fn play_area_box(map: &Map) -> [i32; 4] {
    let (f, t) = (map.info.play_from, map.info.play_to);
    let corners = [anchor(f[0], f[1], 0), anchor(t[0], f[1], 0), anchor(f[0], t[1], 0), anchor(t[0], t[1], 0)];
    let xs = corners.map(|c| c[0]);
    let ys = corners.map(|c| c[1]);
    [*xs.iter().min().unwrap(), *ys.iter().min().unwrap(), xs.iter().max().unwrap() + 2 * HALF_W, ys.iter().max().unwrap() + 2 * HALF_H]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors_follow_the_formula() {
        assert_eq!(anchor(0, 0, 0), [-64, -32]);
        assert_eq!(anchor(1, 0, 0), [0, 0]);
        assert_eq!(anchor(0, 1, 0), [-128, 0]);
        assert_eq!(anchor(0, 0, 1), [-64, -80]);
    }

    #[test]
    fn characters_come_after_their_square_and_before_the_next() {
        let unit = order_key([5, 5, 0], CHARACTER_SLOT);
        assert!(order_key([5, 5, 0], 3) < unit); // own object
        assert!(unit < order_key([5, 5, 1], 0)); // floor above
        assert!(unit < order_key([6, 5, 0], 0)); // next square in front
        assert!(order_key([4, 6, 6], 3) < unit); // same x + y, smaller x
    }

    #[test]
    fn squares_further_back_come_first() {
        let o = square_order(3, 2);
        assert_eq!(o, [[0, 0], [0, 1], [1, 0], [1, 1], [2, 0], [2, 1]]);
    }
}
