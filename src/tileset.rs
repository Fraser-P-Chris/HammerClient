//! A tileset: `tilesets/<name>/tileset.txt` (DATA.md §4).
//!
//! Only what drawing needs is read so far: each tile's layer, code,
//! sheet, rect, offset, terrain type and next part, and each terrain
//! type's flags and slope. Other keys are decoded when a feature needs
//! them (CLIENT.md §1).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::text::{Document, LoadError, ints};

/// The four art slots of a square, in drawing order (CLIENT.md §4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    Floor,
    LeftWall,
    RightWall,
    Object,
}

impl Layer {
    pub const ALL: [Layer; 4] = [Layer::Floor, Layer::LeftWall, Layer::RightWall, Layer::Object];

    pub fn index(self) -> usize {
        self as usize
    }

    fn parse(s: &str) -> Option<Layer> {
        Some(match s {
            "floor" => Layer::Floor,
            "wall_left" => Layer::LeftWall,
            "wall_right" => Layer::RightWall,
            "object" => Layer::Object,
            _ => return None,
        })
    }
}

/// Index of a tile in `Tileset::tiles`.
pub type TileId = u16;

#[derive(Debug, Clone)]
pub struct Tile {
    pub name: String,
    pub layer: Layer,
    /// Index into `Tileset::sheets`; `None` for `image = none`.
    pub sheet: Option<usize>,
    /// x y width height on the sheet.
    pub rect: [i32; 4],
    /// From the square's anchor to the picture's top-left (CLIENT.md §4.2).
    pub offset: [i32; 2],
    /// The `[type N]` number.
    pub terrain_type: u16,
    /// Next part of a multi-square object: tile and step (dx, dy, dz).
    pub next_part: Option<(TileId, [i32; 3])>,
}

#[derive(Debug, Clone, Default)]
pub struct TerrainType {
    pub flags: Vec<String>,
    pub slope: String,
}

impl TerrainType {
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }
}

#[derive(Debug, Clone)]
pub struct Tileset {
    /// The tileset's folder.
    pub dir: PathBuf,
    pub title: String,
    pub transparent_index: u8,
    /// Sheet paths relative to `dir`, e.g. `images/jungtil.png`.
    pub sheets: Vec<String>,
    pub tiles: Vec<Tile>,
    pub by_name: HashMap<String, TileId>,
    /// Terrain codes per layer (floor, left wall, right wall).
    pub codes: [HashMap<String, TileId>; 3],
    pub types: HashMap<u16, TerrainType>,
}

impl Tileset {
    /// Reads `<data>/tilesets/<name>/tileset.txt`.
    pub fn load(data_dir: &Path, name: &str) -> Result<Tileset, LoadError> {
        let dir = data_dir.join("tilesets").join(name);
        let doc = Document::read(&dir.join("tileset.txt"))?;
        doc.check_format()?;
        let transparent_index = doc
            .need("transparent_index")?
            .parse()
            .map_err(|_| doc.error(0, "transparent_index is not 0–255".into()))?;
        let mut ts = Tileset {
            dir,
            title: doc.get("title").unwrap_or("").to_string(),
            transparent_index,
            sheets: Vec::new(),
            tiles: Vec::new(),
            by_name: HashMap::new(),
            codes: Default::default(),
            types: HashMap::new(),
        };
        let mut sheet_ids: HashMap<String, usize> = HashMap::new();
        // next_part names a tile that may come later: resolve afterwards.
        let mut next_parts: Vec<(usize, &str, usize)> = Vec::new();
        for b in &doc.blocks {
            match b.kind() {
                "type" => {
                    let n: u16 = b.id().parse().map_err(|_| doc.error(b.line, "bad type number".into()))?;
                    let t = TerrainType {
                        flags: b
                            .get("flags")
                            .unwrap_or("none")
                            .split_whitespace()
                            .filter(|f| *f != "none")
                            .map(str::to_string)
                            .collect(),
                        slope: b.get("slope").unwrap_or("flat").to_string(),
                    };
                    ts.types.insert(n, t);
                }
                "tile" => {
                    let bad = |key: &str| doc.error(b.line, format!("tile {}: bad '{key}'", b.id()));
                    let layer = Layer::parse(doc.need_in(b, "layer")?).ok_or_else(|| bad("layer"))?;
                    let image = doc.need_in(b, "image")?;
                    let sheet = if image == "none" {
                        None
                    } else {
                        let next = sheet_ids.len();
                        let id = *sheet_ids.entry(image.to_string()).or_insert(next);
                        if id == ts.sheets.len() {
                            ts.sheets.push(image.to_string());
                        }
                        Some(id)
                    };
                    let rect = match b.get("rect") {
                        Some(v) => ints::<4>(v).ok_or_else(|| bad("rect"))?,
                        None => [0; 4],
                    };
                    let offset = match b.get("offset") {
                        Some(v) => ints::<2>(v).ok_or_else(|| bad("offset"))?,
                        None => [0; 2],
                    };
                    let terrain_type = match b.get("type") {
                        Some(v) => v.parse().map_err(|_| bad("type"))?,
                        None => 0,
                    };
                    let id = ts.tiles.len();
                    if id > TileId::MAX as usize {
                        return Err(doc.error(b.line, "too many tiles".into()));
                    }
                    if let Some(code) = b.get("code") {
                        if layer == Layer::Object {
                            return Err(bad("code"));
                        }
                        ts.codes[layer.index()].insert(code.to_string(), id as TileId);
                    }
                    if let Some(np) = b.get("next_part") {
                        next_parts.push((id, np, b.line));
                    }
                    if ts.by_name.insert(b.id().to_string(), id as TileId).is_some() {
                        return Err(doc.error(b.line, format!("tile {} defined twice", b.id())));
                    }
                    ts.tiles.push(Tile {
                        name: b.id().to_string(),
                        layer,
                        sheet,
                        rect,
                        offset,
                        terrain_type,
                        next_part: None,
                    });
                }
                _ => {}
            }
        }
        for (id, value, line) in next_parts {
            let mut words = value.split_whitespace();
            let name = words.next().unwrap_or("");
            let step = ints::<3>(&words.collect::<Vec<_>>().join(" "));
            let (Some(&next), Some(step)) = (ts.by_name.get(name), step) else {
                return Err(doc.error(line, format!("bad next_part '{value}'")));
            };
            ts.tiles[id].next_part = Some((next, step));
        }
        Ok(ts)
    }

    pub fn tile(&self, id: TileId) -> &Tile {
        &self.tiles[id as usize]
    }

    /// The terrain type of a tile (a default one if the tileset lacks it).
    pub fn terrain(&self, id: TileId) -> TerrainType {
        self.types.get(&self.tile(id).terrain_type).cloned().unwrap_or_default()
    }

    /// Full path of sheet `i`.
    pub fn sheet_path(&self, i: usize) -> PathBuf {
        self.dir.join(&self.sheets[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_data_dir;

    /// Needs the private data (CLIENT.md §3: skip when it is missing).
    #[test]
    fn map01_tileset_loads() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let ts = Tileset::load(&data, "map01").unwrap();
        assert_eq!(ts.tiles.len(), 2808); // DATA.md §4
        assert_eq!(ts.transparent_index, 255);
        let floor = ts.tile(ts.codes[0]["01"]);
        assert_eq!(floor.layer, Layer::Floor);
        assert!(floor.sheet.is_some());
        assert!(ts.tiles.iter().any(|t| t.next_part.is_some()));
    }
}
