//! A map's art: `map.txt`, `terrain.txt` and `objects.txt` (DATA.md §3),
//! turned into the four art slots of every square.

use std::path::Path;

use crate::text::{Document, LoadError, ints};
use crate::tileset::{Layer, TileId, Tileset};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapInfo {
    pub name: String,
    pub tileset: String,
    pub width: i32,
    pub height: i32,
    pub levels: i32,
    /// Play area: first and last column/row, both included (DATA.md §3).
    pub play_from: [i32; 2],
    pub play_to: [i32; 2],
}

impl MapInfo {
    pub fn in_play_area(&self, x: i32, y: i32) -> bool {
        (self.play_from[0]..=self.play_to[0]).contains(&x) && (self.play_from[1]..=self.play_to[1]).contains(&y)
    }
}

/// The four slots of one square on one level (floor, left wall, right
/// wall, object), in `Layer` order.
pub type Slots = [Option<TileId>; 4];

#[derive(Debug, Clone)]
pub struct Map {
    pub info: MapInfo,
    /// Every square on every level, at `index(x, y, level)`.
    pub slots: Vec<Slots>,
}

impl Map {
    /// Reads `<data>/maps/<name>/` with its tileset (already loaded).
    pub fn load(data_dir: &Path, name: &str, ts: &Tileset) -> Result<Map, LoadError> {
        let dir = data_dir.join("maps").join(name);
        let info = load_info(&dir.join("map.txt"))?;
        let mut map = Map {
            slots: vec![[None; 4]; (info.width * info.height * info.levels) as usize],
            info,
        };
        map.load_terrain(&dir.join("terrain.txt"), ts)?;
        map.load_objects(&dir.join("objects.txt"), ts)?;
        Ok(map)
    }

    pub fn index(&self, x: i32, y: i32, level: i32) -> Option<usize> {
        let i = &self.info;
        let inside = (0..i.width).contains(&x) && (0..i.height).contains(&y) && (0..i.levels).contains(&level);
        inside.then(|| ((level * i.height + y) * i.width + x) as usize)
    }

    pub fn at(&self, x: i32, y: i32, level: i32) -> Option<&Slots> {
        self.index(x, y, level).map(|i| &self.slots[i])
    }

    fn put(&mut self, doc: &Document, line: usize, p: [i32; 3], layer: Layer, tile: TileId) -> Result<(), LoadError> {
        let i = self
            .index(p[0], p[1], p[2])
            .ok_or_else(|| doc.error(line, format!("square {p:?} is outside the map")))?;
        let slot = &mut self.slots[i][layer.index()];
        if slot.is_some() {
            return Err(doc.error(line, format!("two pictures in one slot at {p:?} ({layer:?})")));
        }
        *slot = Some(tile);
        Ok(())
    }

    fn load_terrain(&mut self, path: &Path, ts: &Tileset) -> Result<(), LoadError> {
        let doc = Document::read(path)?;
        doc.check_format()?;
        let mut seen = vec![false; self.info.levels as usize];
        for b in doc.blocks.iter().filter(|b| b.kind() == "grid") {
            let level = match (b.words.get(1).map(String::as_str), b.words.get(2).and_then(|v| v.parse::<i32>().ok())) {
                (Some("level"), Some(l)) if (0..self.info.levels).contains(&l) => l,
                _ => return Err(doc.error(b.line, format!("unexpected grid [{}]", b.words.join(" ")))),
            };
            seen[level as usize] = true;
            if b.rows.len() != self.info.height as usize {
                return Err(doc.error(b.line, format!("level {level} has {} rows, expected {}", b.rows.len(), self.info.height)));
            }
            for (y, row) in b.rows.iter().enumerate() {
                let line = b.line + 1 + y;
                if row.len() != self.info.width as usize {
                    return Err(doc.error(line, format!("{} cells, expected {}", row.len(), self.info.width)));
                }
                for (x, cell) in row.iter().enumerate() {
                    if cell.len() != 6 || !cell.is_ascii() {
                        return Err(doc.error(line, format!("cell {x} '{cell}' is not 6 characters")));
                    }
                    for (s, layer) in Layer::ALL[..3].iter().enumerate() {
                        let code = &cell[2 * s..2 * s + 2];
                        if code == ".." {
                            continue;
                        }
                        let tile = *ts.codes[s]
                            .get(code)
                            .ok_or_else(|| doc.error(line, format!("cell {x}: no {layer:?} tile with code '{code}'")))?;
                        self.put(&doc, line, [x as i32, y as i32, level], *layer, tile)?;
                    }
                }
            }
        }
        if let Some(l) = seen.iter().position(|s| !s) {
            return Err(doc.error(0, format!("no grid for level {l}")));
        }
        Ok(())
    }

    /// Places each object and, unless `expand = no`, its other parts by
    /// following `next_part` from square to square until the chain comes
    /// back to the anchor (DATA.md §3).
    fn load_objects(&mut self, path: &Path, ts: &Tileset) -> Result<(), LoadError> {
        let doc = Document::read(path)?;
        doc.check_format()?;
        for b in doc.blocks.iter().filter(|b| b.kind() == "object") {
            let name = doc.need_in(b, "tile")?;
            let anchor = *ts
                .by_name
                .get(name)
                .ok_or_else(|| doc.error(b.line, format!("object {}: no tile '{name}'", b.id())))?;
            let pos = ints::<3>(doc.need_in(b, "pos")?)
                .ok_or_else(|| doc.error(b.line, format!("object {}: bad pos", b.id())))?;
            self.put(&doc, b.line, pos, Layer::Object, anchor)?;
            if b.get("expand") == Some("no") {
                continue;
            }
            let (mut cur, mut p) = (anchor, pos);
            let mut closed = false;
            for _ in 0..200 {
                let Some((next, step)) = ts.tile(cur).next_part else {
                    closed = true;
                    break;
                };
                p = [p[0] + step[0], p[1] + step[1], p[2] + step[2]];
                if next == anchor && p == pos {
                    closed = true;
                    break;
                }
                self.put(&doc, b.line, p, Layer::Object, next)?;
                cur = next;
            }
            if !closed {
                return Err(doc.error(b.line, format!("object {}: parts never lead back to the anchor", b.id())));
            }
        }
        Ok(())
    }
}

fn load_info(path: &Path) -> Result<MapInfo, LoadError> {
    let doc = Document::read(path)?;
    doc.check_format()?;
    let pair = |key: &str| -> Result<[i32; 2], LoadError> {
        ints::<2>(doc.need(key)?).ok_or_else(|| doc.error(0, format!("bad '{key}'")))
    };
    let [width, height, levels] = ints::<3>(doc.need("size")?).ok_or_else(|| doc.error(0, "bad 'size'".into()))?;
    if width <= 0 || height <= 0 || !(1..=7).contains(&levels) {
        return Err(doc.error(0, format!("bad size {width} {height} {levels}")));
    }
    Ok(MapInfo {
        name: doc.need("name")?.to_string(),
        tileset: doc.need("tileset")?.to_string(),
        width,
        height,
        levels,
        play_from: pair("play_from")?,
        play_to: pair("play_to")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_data_dir;

    #[test]
    fn map01_loads() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let ts = Tileset::load(&data, "map01").unwrap();
        let map = Map::load(&data, "chapter01", &ts).unwrap();
        assert_eq!(map.info.tileset, "map01");
        assert_eq!((map.info.width, map.info.height, map.info.levels), (130, 100, 7));
        assert_eq!((map.info.play_from, map.info.play_to), ([26, 20], [103, 79]));
        // DATA.md §3: level 0 has a floor on every square.
        for y in 0..100 {
            for x in 0..130 {
                assert!(map.at(x, y, 0).unwrap()[0].is_some(), "no floor at {x} {y}");
            }
        }
        // 3,871 objects, of which 293 multi-square cover 2,862 squares:
        // 3,871 − 293 + 2,862 = 6,440 object slots (DATA.md §3).
        let objects = map.slots.iter().filter(|s| s[3].is_some()).count();
        assert_eq!(objects, 6440);
    }
}
