//! A small picture holding only some frames of a big sheet.
//!
//! The character sheets are up to 1,024 × 79,851 pixels, past the
//! largest texture the GPU takes (16,384 on this PC) and about 300 MB
//! each as colours. So the client copies just the frames it needs into
//! an atlas: rows of frames left to right, a 1-pixel gap, a new row past
//! `ATLAS_W`. Colours come from the sheet's palette; the transparent
//! index gets alpha 0. Pure data, no Bevy.

use std::collections::HashMap;

use crate::fingerprint::IndexedImage;

pub const ATLAS_W: usize = 1024;

pub struct Atlas {
    pub width: usize,
    pub height: usize,
    /// RGBA, row by row.
    pub rgba: Vec<u8>,
    /// Source rect (x y w h on the sheet) → its rect in the atlas.
    pub rects: HashMap<[i32; 4], [i32; 4]>,
}

impl Atlas {
    /// Copies the given rects of `sheet` (duplicates once). Parts of a
    /// rect outside the sheet stay transparent.
    pub fn build(sheet: &IndexedImage, transparent: u8, rects: &[[i32; 4]]) -> Atlas {
        let mut unique: Vec<[i32; 4]> = Vec::new();
        for r in rects {
            if !unique.contains(r) {
                unique.push(*r);
            }
        }
        // Place: shelf packing in the order given.
        let mut placed = HashMap::new();
        let (mut x, mut y, mut row_h) = (0usize, 0usize, 0usize);
        for r in &unique {
            let (w, h) = (r[2].max(0) as usize, r[3].max(0) as usize);
            if x > 0 && x + w > ATLAS_W {
                x = 0;
                y += row_h + 1;
                row_h = 0;
            }
            placed.insert(*r, [x as i32, y as i32, w as i32, h as i32]);
            x += w + 1;
            row_h = row_h.max(h);
        }
        let width = ATLAS_W.max(unique.iter().map(|r| r[2].max(0) as usize).max().unwrap_or(0));
        let height = (y + row_h).max(1);
        let mut rgba = vec![0u8; width * height * 4];
        for (src, dst) in &placed {
            for row in 0..dst[3] as usize {
                for col in 0..dst[2] as usize {
                    let (sx, sy) = (src[0] as usize + col, src[1] as usize + row);
                    if sx >= sheet.width || sy >= sheet.height {
                        continue;
                    }
                    let v = sheet.pixels[sy * sheet.width + sx];
                    if v == transparent {
                        continue;
                    }
                    let [r, g, b] = sheet.palette[v as usize];
                    let at = ((dst[1] as usize + row) * width + dst[0] as usize + col) * 4;
                    rgba[at..at + 4].copy_from_slice(&[r, g, b, 255]);
                }
            }
        }
        Atlas { width, height, rgba, rects: placed }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_copied_with_colours_and_transparency() {
        // A 4 × 2 sheet: index 0 red, 1 green, 9 transparent.
        let mut palette = vec![[0u8; 3]; 256];
        palette[0] = [255, 0, 0];
        palette[1] = [0, 255, 0];
        let sheet = IndexedImage { width: 4, height: 2, pixels: vec![0, 1, 9, 0, 1, 0, 0, 9], palette };
        let a = Atlas::build(&sheet, 9, &[[1, 0, 2, 2], [0, 0, 1, 1], [1, 0, 2, 2]]);
        assert_eq!(a.rects.len(), 2);
        let d = a.rects[&[1, 0, 2, 2]];
        assert_eq!(d, [0, 0, 2, 2]);
        assert_eq!(a.rects[&[0, 0, 1, 1]], [3, 0, 1, 1]); // after a 1-pixel gap
        let px = |x: usize, y: usize| &a.rgba[(y * a.width + x) * 4..(y * a.width + x) * 4 + 4];
        assert_eq!(px(0, 0), [0, 255, 0, 255]); // sheet (1, 0) = green
        assert_eq!(px(1, 0), [0, 0, 0, 0]); // sheet (2, 0) = transparent
        assert_eq!(px(0, 1), [255, 0, 0, 255]); // sheet (1, 1) = red
        assert_eq!(px(3, 0), [255, 0, 0, 255]); // second frame
    }

    #[test]
    fn rows_wrap_past_the_atlas_width() {
        let sheet = IndexedImage { width: 1, height: 1, pixels: vec![0], palette: vec![[0; 3]; 256] };
        let a = Atlas::build(&sheet, 255, &[[0, 0, 600, 10], [0, 1, 600, 20]]);
        assert_eq!(a.rects[&[0, 1, 600, 20]], [0, 11, 600, 20]);
        assert_eq!(a.height, 31);
    }
}
