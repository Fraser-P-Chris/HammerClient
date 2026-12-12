//! The viewed level, cut-away levels and the square under the mouse
//! (CLIENT.md §4.4, §4.5). Pure data, no Bevy.

use crate::draw::{HALF_H, HALF_W, Placement, anchor};
use crate::map::Map;
use crate::tileset::{Layer, Tileset};

/// From a square's anchor to the top-left of its 128 × 64 floor diamond
/// **[data: the offset of 3,278 of the 15 tilesets' floor pictures, the
/// flat ones; unit `stand` frames are centred on 209 + 64, 322 + 32]**.
pub const FLOOR_ORIGIN: [i32; 2] = [209, 322];

/// Cut-away value when nothing covers a floor (CLIENT.md §4.5).
pub const NEVER_CUT: u8 = 7;

/// The centre of a square's floor diamond on screen (y down), zoom 1.
pub fn square_centre(x: i32, y: i32, level: i32) -> [i32; 2] {
    let a = anchor(x, y, level);
    [a[0] + FLOOR_ORIGIN[0] + HALF_W, a[1] + FLOOR_ORIGIN[1] + HALF_H]
}

/// Which square's floor diamond on `level` holds screen point (sx, sy):
/// `square_centre` run backwards. May lie outside the map.
///
/// One square along x moves the centre (+64, +32), one along y moves it
/// (−64, +32). So u = dx / 64 = x − y and v = dy / 32 = x + y, and a
/// square's diamond is where (u + v) / 2 and (v − u) / 2 round to its x, y.
pub fn square_at(sx: f32, sy: f32, level: i32) -> [i32; 2] {
    let c = square_centre(0, 0, level);
    let u = (sx - c[0] as f32) / HALF_W as f32;
    let v = (sy - c[1] as f32) / HALF_H as f32;
    [((u + v) / 2.0).round() as i32, ((v - u) / 2.0).round() as i32]
}

/// Cut-away value of every square (same index as `Map::slots`): from
/// which viewed level the square's floor is hidden because higher floors
/// cover it on screen (CLIENT.md §4.5).
///
/// For squares inside the play area: take four points 2 pixels inside
/// the floor diamond (top, bottom, right, left); go up from level + 1 to
/// 6; a point is covered (for good) once the square under it on that
/// level is in the play area and has a floor whose type is not
/// `transparent`. The value is the first level at which all four are
/// covered, 7 if never. Squares outside the play area get 7.
///
/// The original applies this to empty and flat floors only and kept a
/// saved value for sloped ones, which the data lacks; here sloped floors
/// get the same rule (user's decision, CLIENT.md §1).
pub fn cut_away(map: &Map, ts: &Tileset) -> Vec<u8> {
    let info = &map.info;
    let covers = |x: i32, y: i32, level: i32| -> bool {
        if !info.in_play_area(x, y) {
            return false;
        }
        match map.at(x, y, level).and_then(|s| s[Layer::Floor.index()]) {
            Some(tile) => !ts.terrain(tile).has_flag("transparent"),
            None => false,
        }
    };
    let mut out = vec![NEVER_CUT; map.slots.len()];
    for level in 0..info.levels {
        for y in 0..info.height {
            for x in 0..info.width {
                if !info.in_play_area(x, y) {
                    continue;
                }
                let c = square_centre(x, y, level);
                let points = [
                    [c[0], c[1] - HALF_H + 2],
                    [c[0], c[1] + HALF_H - 2],
                    [c[0] + HALF_W - 2, c[1]],
                    [c[0] - HALF_W + 2, c[1]],
                ];
                let mut covered = [false; 4];
                let mut value = NEVER_CUT;
                for up in level + 1..info.levels {
                    for (p, done) in points.iter().zip(covered.iter_mut()) {
                        if !*done {
                            let [qx, qy] = square_at(p[0] as f32, p[1] as f32, up);
                            *done = covers(qx, qy, up);
                        }
                    }
                    if covered.iter().all(|&d| d) {
                        value = up as u8;
                        break;
                    }
                }
                out[map.index(x, y, level).unwrap()] = value;
            }
        }
    }
    out
}

/// The viewed level `delta` levels up (or down), kept within 0–6.
pub fn level_step(level: i32, delta: i32) -> i32 {
    (level + delta).clamp(0, 6)
}

/// Whether a placed picture is shown when viewing up to `viewed` (0–6):
/// nothing above the viewed level, and a floor only while its cut-away
/// value is above the viewed level (CLIENT.md §4.3, §4.4).
pub fn shown(p: &Placement, viewed: i32, cut: &[u8], map: &Map) -> bool {
    if p.square[2] > viewed {
        return false;
    }
    if p.layer != Layer::Floor {
        return true;
    }
    let i = map.index(p.square[0], p.square[1], p.square[2]).expect("placement inside map");
    cut[i] as i32 > viewed
}

/// The square the mouse points at: of the floors on levels 0 to `viewed`
/// whose diamond holds screen point (sx, sy) and that are shown and in
/// the play area, the one drawn last (in front). The same point lies on
/// a square further back on each lower level, so the key is the drawing
/// order: x + y, then x, then level.
pub fn floor_at(sx: f32, sy: f32, viewed: i32, map: &Map, ts: &Tileset, cut: &[u8]) -> Option<[i32; 3]> {
    let mut best: Option<((i32, i32, i32), [i32; 3])> = None;
    for level in 0..=viewed.min(map.info.levels - 1) {
        let [x, y] = square_at(sx, sy, level);
        if !map.info.in_play_area(x, y) {
            continue;
        }
        let Some(i) = map.index(x, y, level) else { continue };
        let has_picture = map.slots[i][Layer::Floor.index()].is_some_and(|t| ts.tile(t).sheet.is_some());
        if has_picture && cut[i] as i32 > viewed {
            let key = (x + y, x, level);
            if best.is_none_or(|(k, _)| key > k) {
                best = Some((key, [x, y, level]));
            }
        }
    }
    best.map(|(_, c)| c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{MapInfo, Slots};
    use crate::options::default_data_dir;
    use crate::tileset::{TerrainType, Tile};
    use std::collections::HashMap;

    #[test]
    fn level_steps_stay_in_range() {
        assert_eq!(level_step(6, 1), 6);
        assert_eq!(level_step(5, 1), 6);
        assert_eq!(level_step(0, -1), 0);
        assert_eq!(level_step(3, -1), 2);
    }

    #[test]
    fn every_square_centre_maps_back_to_its_square() {
        for level in 0..7 {
            for x in 0..130 {
                for y in 0..100 {
                    let c = square_centre(x, y, level);
                    assert_eq!(square_at(c[0] as f32, c[1] as f32, level), [x, y]);
                }
            }
        }
    }

    #[test]
    fn points_near_the_corners_stay_inside() {
        let c = square_centre(40, 30, 2).map(|v| v as f32);
        for (dx, dy) in [(0.0, -30.0), (62.0, 0.0), (0.0, 30.0), (-62.0, 0.0)] {
            assert_eq!(square_at(c[0] + dx, c[1] + dy, 2), [40, 30], "offset {dx},{dy}");
        }
        assert_eq!(square_at(c[0], c[1] - 34.0, 2), [39, 29]); // up
        assert_eq!(square_at(c[0] + 66.0, c[1], 2), [41, 29]); // right
        assert_eq!(square_at(c[0], c[1] + 34.0, 2), [41, 31]); // down
        assert_eq!(square_at(c[0] - 66.0, c[1], 2), [39, 31]); // left
    }

    /// A 6 × 6 map, all of it play area, with a solid floor on level 0
    /// everywhere and the given level-1 floors (`true` = transparent type).
    fn tiny(upper: &[([i32; 2], bool)]) -> (Map, Tileset) {
        let tile = |name: &str, t: u16| Tile {
            name: name.into(),
            layer: Layer::Floor,
            sheet: Some(0),
            rect: [0, 0, 128, 64],
            offset: FLOOR_ORIGIN,
            terrain_type: t,
            next_part: None,
        };
        let mut types = HashMap::new();
        types.insert(1, TerrainType { flags: vec![], slope: "flat".into() });
        types.insert(2, TerrainType { flags: vec!["transparent".into()], slope: "flat".into() });
        let ts = Tileset {
            dir: ".".into(),
            title: String::new(),
            transparent_index: 255,
            sheets: vec!["s.png".into()],
            tiles: vec![tile("solid", 1), tile("glass", 2)],
            by_name: HashMap::new(),
            codes: Default::default(),
            types,
        };
        let info = MapInfo {
            name: "tiny".into(),
            tileset: "t".into(),
            width: 6,
            height: 6,
            levels: 7,
            play_from: [0, 0],
            play_to: [5, 5],
        };
        let mut map = Map { slots: vec![[None; 4] as Slots; 6 * 6 * 7], info };
        for i in 0..36 {
            map.slots[i][0] = Some(0);
        }
        for &([x, y], glass) in upper {
            let i = map.index(x, y, 1).unwrap();
            map.slots[i][0] = Some(if glass { 1 } else { 0 });
        }
        (map, ts)
    }

    #[test]
    fn a_roof_cuts_away_the_floor_under_it() {
        // One level up, a floor covers the screen area of the square
        // (1, 1) behind-down: the point 48 px higher lies 1.5 squares
        // "up" the screen. A block of solid floors on level 1 covers it.
        let block: Vec<([i32; 2], bool)> = (0..6).flat_map(|x| (0..6).map(move |y| ([x, y], false))).collect();
        let (map, ts) = tiny(&block);
        let cut = cut_away(&map, &ts);
        // Square (3, 3) on level 0 sits well inside the block's screen area.
        assert_eq!(cut[map.index(3, 3, 0).unwrap()], 1);
        // Nothing above level 1: level-1 floors are never cut.
        assert_eq!(cut[map.index(3, 3, 1).unwrap()], NEVER_CUT);

        // The same block made of transparent floors covers nothing.
        let glass: Vec<([i32; 2], bool)> = block.iter().map(|&(p, _)| (p, true)).collect();
        let (map, ts) = tiny(&glass);
        assert_eq!(cut_away(&map, &ts)[map.index(3, 3, 0).unwrap()], NEVER_CUT);

        // No upper floors: nothing is cut.
        let (map, ts) = tiny(&[]);
        assert!(cut_away(&map, &ts).iter().all(|&c| c == NEVER_CUT));
    }

    #[test]
    fn floor_at_picks_the_front_floor() {
        let block: Vec<([i32; 2], bool)> = (0..6).flat_map(|x| (0..6).map(move |y| ([x, y], false))).collect();
        let (map, ts) = tiny(&block);
        let cut = cut_away(&map, &ts);
        let c = square_centre(2, 2, 1).map(|v| v as f32);
        // Viewing level 1: the level-1 floor is in front.
        assert_eq!(floor_at(c[0], c[1], 1, &map, &ts, &cut), Some([2, 2, 1]));
        // Viewing level 0 only: the level-0 floor under that point.
        let [x0, y0] = square_at(c[0], c[1], 0);
        assert_eq!(floor_at(c[0], c[1], 0, &map, &ts, &cut), Some([x0, y0, 0]));
        // Far off the map: nothing.
        assert_eq!(floor_at(-5000.0, -5000.0, 6, &map, &ts, &cut), None);
    }

    /// Map 1 (needs the private data): flat open ground is never cut, and
    /// some floors are (under the temple's upper floors).
    #[test]
    fn map01_cut_away() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let ts = Tileset::load(&data, "map01").unwrap();
        let map = Map::load(&data, "chapter01", &ts).unwrap();
        let cut = cut_away(&map, &ts);
        let level0: Vec<u8> = (0..100).flat_map(|y| (0..130).map(move |x| (x, y))).map(|(x, y)| cut[map.index(x, y, 0).unwrap()]).collect();
        let hidden = level0.iter().filter(|&&c| c < NEVER_CUT).count();
        assert!(hidden > 0 && hidden < level0.len() / 2, "{hidden} level-0 floors cut");
        // Outside the play area: never cut.
        assert_eq!(cut[map.index(0, 0, 0).unwrap()], NEVER_CUT);
    }
}
