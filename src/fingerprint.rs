//! Drawing fingerprint (CLIENT.md §4.7, DATA.md §9): checks that our
//! drawing list paints the same pictures as the original, without drawing.
//!
//! The same calculation as the converter's `fingerprint.py`: for every
//! placement in drawing order, the line "left top digest\n", where left
//! and top are the screen position of the picture's visible part (fully
//! transparent rows and columns cut away) and digest is the SHA-256 of
//! that part ("w h\n", then per pixel the bytes 1, index, or 0, 0 if
//! transparent). Pictures with no visible pixel are left out. The
//! fingerprint is the SHA-256 of all lines together.

use std::collections::HashMap;
use std::io::BufReader;
use std::path::Path;

use crate::draw::Placement;
use crate::tileset::{TileId, Tileset};

/// An 8-bit palette PNG as palette indexes, row by row.
pub struct IndexedImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    /// The PNG's palette: 256 colours as R, G, B.
    pub palette: Vec<[u8; 3]>,
}

/// Reads a 256-colour PNG without turning it into colours.
pub fn read_indexed_png(path: &Path) -> Result<IndexedImage, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().map_err(|e| format!("{}: {e}", path.display()))?;
    let info = reader.info();
    if info.color_type != png::ColorType::Indexed || info.bit_depth != png::BitDepth::Eight {
        return Err(format!("{}: not an 8-bit palette PNG", path.display()));
    }
    let (width, height) = (info.width as usize, info.height as usize);
    let mut palette: Vec<[u8; 3]> = info.palette.as_deref().unwrap_or(&[]).chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    palette.resize(256, [0, 0, 0]);
    let mut buf = vec![0; reader.output_buffer_size().ok_or("PNG too large")?];
    let out = reader.next_frame(&mut buf).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut pixels = Vec::with_capacity(width * height);
    for row in buf.chunks(out.line_size).take(height) {
        pixels.extend_from_slice(&row[..width]);
    }
    Ok(IndexedImage { width, height, pixels, palette })
}

/// The visible part of a picture: its position inside the rect and the
/// digest, or `None` if every pixel is transparent.
pub fn picture_digest(img: &IndexedImage, rect: [i32; 4], transparent: u8) -> Option<(i32, i32, String)> {
    let [rx, ry, w, h] = rect.map(|v| v.max(0) as usize);
    let at = |c: usize, r: usize| -> Option<u8> {
        let (x, y) = (rx + c, ry + r);
        if x >= img.width || y >= img.height {
            return None;
        }
        let v = img.pixels[y * img.width + x];
        (v != transparent).then_some(v)
    };
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    for r in 0..h {
        for c in 0..w {
            if at(c, r).is_some() {
                x0 = x0.min(c);
                x1 = x1.max(c + 1);
                y0 = y0.min(r);
                y1 = y1.max(r + 1);
            }
        }
    }
    if x0 == usize::MAX {
        return None;
    }
    let mut bytes = format!("{} {}\n", x1 - x0, y1 - y0).into_bytes();
    for r in y0..y1 {
        for c in x0..x1 {
            match at(c, r) {
                Some(v) => bytes.extend_from_slice(&[1, v]),
                None => bytes.extend_from_slice(&[0, 0]),
            }
        }
    }
    Some((x0 as i32, y0 as i32, hex(&sha256(&bytes))))
}

/// The fingerprint lines of a drawing list.
pub fn lines(placements: &[Placement], ts: &Tileset) -> Result<Vec<String>, String> {
    let mut sheets: HashMap<usize, IndexedImage> = HashMap::new();
    let mut pictures: HashMap<TileId, Option<(i32, i32, String)>> = HashMap::new();
    let mut out = Vec::new();
    for p in placements {
        if !pictures.contains_key(&p.tile) {
            if !sheets.contains_key(&p.sheet) {
                sheets.insert(p.sheet, read_indexed_png(&ts.sheet_path(p.sheet))?);
            }
            let d = picture_digest(&sheets[&p.sheet], ts.tile(p.tile).rect, ts.transparent_index);
            pictures.insert(p.tile, d);
        }
        if let Some((dx, dy, digest)) = &pictures[&p.tile] {
            out.push(format!("{} {} {digest}", p.left + dx, p.top + dy));
        }
    }
    Ok(out)
}

/// SHA-256 of all lines, each followed by "\n".
pub fn fingerprint(lines: &[String]) -> String {
    let mut all = Vec::new();
    for l in lines {
        all.extend_from_slice(l.as_bytes());
        all.push(b'\n');
    }
    hex(&sha256(&all))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 (FIPS 180-4). Our own few lines instead of another crate; it
/// only checks the drawing in tests.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[4 * i..4 * i + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(v);
        }
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::placements;
    use crate::map::Map;
    use crate::options::default_data_dir;
    use crate::text::Document;

    #[test]
    fn sha256_known_values() {
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(hex(&sha256(long)), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }

    /// Our drawing list of `chapter` against `logs/<chapter>.fingerprint.txt`.
    fn check(data: &Path, chapter: &str) {
        let info = Document::read(&data.join("maps").join(chapter).join("map.txt")).unwrap();
        let ts = Tileset::load(data, info.get("tileset").unwrap()).unwrap();
        let map = Map::load(data, chapter, &ts).unwrap();
        let lines = lines(&placements(&map, &ts), &ts).unwrap();
        let want = Document::read(&data.join("logs").join(format!("{chapter}.fingerprint.txt"))).unwrap();
        assert_eq!(lines.len().to_string(), want.get("pictures").unwrap(), "{chapter}: picture count");
        assert_eq!(fingerprint(&lines), want.get("sha256").unwrap(), "{chapter}: fingerprint");
    }

    /// Map 1 draws exactly as the original (needs the private data).
    #[test]
    fn chapter01_matches_the_original() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        check(&data, "chapter01");
    }

    /// All 15 campaign maps; slower, so run with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn all_chapters_match_the_original() {
        let data = default_data_dir();
        for n in 1..=15 {
            check(&data, &format!("chapter{n:02}"));
        }
    }
}
