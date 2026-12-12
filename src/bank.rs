//! A sprite bank: a sheet plus its frame list, as in `shared/`, `menus/`,
//! `fonts/` and `cursors/` (DATA.md §5):
//!
//! ```text
//! image = specials.png
//! transparent_index = 255
//!
//! [frame 0]
//! rect = 0 0 128 112
//! offset = 209 273
//! ```

use std::path::{Path, PathBuf};

use crate::text::{Document, LoadError, ints};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// x y width height on the sheet.
    pub rect: [i32; 4],
    /// Where the frame is drawn, from the sprite's position (for map
    /// sprites: the square's anchor, CLIENT.md §4.2).
    pub offset: [i32; 2],
}

#[derive(Debug, Clone)]
pub struct Bank {
    /// Full path of the sheet.
    pub image: PathBuf,
    /// Frames by number; `None` where the list skips a number.
    pub frames: Vec<Option<Frame>>,
}

impl Bank {
    /// Reads a frame list such as `<data>/shared/specials.txt`.
    pub fn load(path: &Path) -> Result<Bank, LoadError> {
        let doc = Document::read(path)?;
        let image = path.parent().unwrap_or(Path::new(".")).join(doc.need("image")?);
        let mut frames: Vec<Option<Frame>> = Vec::new();
        for b in doc.blocks.iter().filter(|b| b.kind() == "frame") {
            let bad = |what: &str| doc.error(b.line, format!("frame {}: bad '{what}'", b.id()));
            let n: usize = b.id().parse().map_err(|_| bad("number"))?;
            let rect = ints::<4>(doc.need_in(b, "rect")?).ok_or_else(|| bad("rect"))?;
            let offset = ints::<2>(doc.need_in(b, "offset")?).ok_or_else(|| bad("offset"))?;
            if frames.len() <= n {
                frames.resize(n + 1, None);
            }
            frames[n] = Some(Frame { rect, offset });
        }
        Ok(Bank { image, frames })
    }

    pub fn frame(&self, n: usize) -> Option<Frame> {
        self.frames.get(n).copied().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_data_dir;

    /// Needs the private data (CLIENT.md §3: skip when it is missing).
    #[test]
    fn specials_bank_loads() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let bank = Bank::load(&data.join("shared").join("specials.txt")).unwrap();
        assert_eq!(bank.frames.len(), 52);
        assert!(bank.image.ends_with("specials.png") && bank.image.is_file());
        // The 3D cursor: its box ends on the floor diamond's bottom edge
        // (offset y + height = 322 + 63, as a flat floor picture).
        let f = bank.frame(0).unwrap();
        assert_eq!(f.rect[2..], [128, 112]);
        assert_eq!(f.offset[1] + f.rect[3], 322 + 63);
    }
}
