//! Animation groups: `animation/anim_NNN.txt` + `.png` (DATA.md §6).
//!
//! A group lists sequences, `[sequence A W D M]` with `frames = first
//! last`, and frames, `[frame N]` with `rect` and `offset` (like a sprite
//! bank). A sequence is looked up by its four keys, exact match on all
//! four **[code FUN_004f2410]**.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::bank::Frame;
use crate::text::{Document, LoadError, ints};

/// Action numbers: the columns of `rules/animations.txt` (DATA.md §6).
pub mod action {
    pub const ANIM: i32 = 1;
    pub const WALK: i32 = 2;
    pub const STAND: i32 = 16;
}

#[derive(Debug, Clone)]
pub struct AnimGroup {
    pub number: u32,
    /// Full path of the sheet.
    pub image: PathBuf,
    /// Palette index drawn see-through (253, 254 or 255 in the data).
    pub transparent_index: u8,
    /// Keys [A, W, D, M] → first and last frame.
    pub sequences: HashMap<[i32; 4], (usize, usize)>,
    pub frames: Vec<Frame>,
}

impl AnimGroup {
    /// Reads `<data>/animation/anim_NNN.txt`.
    pub fn load(data_dir: &Path, number: u32) -> Result<AnimGroup, LoadError> {
        let path = data_dir.join("animation").join(format!("anim_{number:03}.txt"));
        let doc = Document::read(&path)?;
        let image = path.parent().unwrap_or(Path::new(".")).join(doc.need("image")?);
        let transparent_index = match doc.get("transparent_index") {
            Some(v) => v.parse().map_err(|_| doc.error(0, "transparent_index is not 0–255".into()))?,
            None => 255,
        };
        let mut g = AnimGroup { number, image, transparent_index, sequences: HashMap::new(), frames: Vec::new() };
        for b in &doc.blocks {
            match b.kind() {
                "sequence" => {
                    let keys = ints::<4>(&b.words[1..].join(" "))
                        .ok_or_else(|| doc.error(b.line, "sequence needs 4 keys".into()))?;
                    let [first, last] = ints::<2>(doc.need_in(b, "frames")?)
                        .ok_or_else(|| doc.error(b.line, "bad 'frames'".into()))?;
                    if first < 0 || last < first {
                        return Err(doc.error(b.line, format!("bad frames {first} {last}")));
                    }
                    g.sequences.insert(keys, (first as usize, last as usize));
                }
                "frame" => {
                    let bad = |what: &str| doc.error(b.line, format!("frame {}: bad '{what}'", b.id()));
                    let n: usize = b.id().parse().map_err(|_| bad("number"))?;
                    if n != g.frames.len() {
                        return Err(doc.error(b.line, format!("frame {n} out of order")));
                    }
                    let rect = ints::<4>(doc.need_in(b, "rect")?).ok_or_else(|| bad("rect"))?;
                    let offset = ints::<2>(doc.need_in(b, "offset")?).ok_or_else(|| bad("offset"))?;
                    g.frames.push(Frame { rect, offset });
                }
                _ => {}
            }
        }
        if let Some((k, _)) = g.sequences.iter().find(|(_, (_, last))| *last >= g.frames.len()) {
            return Err(doc.error(0, format!("sequence {k:?} names a frame past the end")));
        }
        Ok(g)
    }

    /// First and last frame of the sequence with exactly these keys.
    pub fn sequence(&self, keys: [i32; 4]) -> Option<(usize, usize)> {
        self.sequences.get(&keys).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_data_dir;

    #[test]
    fn cultist_group_loads() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let g = AnimGroup::load(&data, 26).unwrap();
        assert!(g.image.is_file());
        // Walk with a laspistol (weapon 3 → W 4), facing up (D 1): frames 0–8.
        assert_eq!(g.sequence([action::WALK, 4, 1, 0]), Some((0, 8)));
        // Cultists have no stand (DATA.md §6).
        assert!(g.sequences.keys().all(|k| k[0] != action::STAND));
    }
}
