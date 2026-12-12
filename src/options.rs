//! Command-line options.
//!
//! Usage:
//!   hammer_client [--data <dir>] [--map <name>] [--level <1-7>] [--cursor <x> <y> <level 1-7>]
//!                 [--frames <n>] [--screenshot <file.png>]
//!
//! `--data` points at the converted game data; by default it is the
//! `data` folder next to this repo (`../data`, CLIENT.md §1).
//! `--map` is the map folder under `maps/` (default `chapter01`).
//! `--level` is the viewed level at the start, 1–7 as the player counts
//! them (default 7, everything shown).
//! `--cursor` pins the 3D cursor to a square and ignores the mouse; for
//! screenshot tests.
//! `--frames` quits after that many frames; for automatic tests.
//! `--screenshot` saves the window to a PNG shortly before `--frames`
//! quits (needs `--frames`).

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub data_dir: PathBuf,
    pub map: String,
    /// Viewed level at the start, 0–6 (shown to the player as 1–7).
    pub level: i32,
    /// Square (x, y, level 0–6) the cursor is pinned to, if any.
    pub cursor: Option<[i32; 3]>,
    pub quit_after_frames: Option<u32>,
    pub screenshot: Option<PathBuf>,
}

pub const USAGE: &str =
    "usage: hammer_client [--data <dir>] [--map <name>] [--level <1-7>] [--cursor <x> <y> <level 1-7>] [--frames <n>] [--screenshot <file.png>]";

/// The data folder used when `--data` is not given: `../data` from the
/// repo root (where `cargo run` starts).
pub fn default_data_dir() -> PathBuf {
    PathBuf::from("..").join("data")
}

/// Reads the options from the arguments after the program name.
pub fn parse<I, S>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut options =
        Options { data_dir: default_data_dir(), map: "chapter01".into(), level: 6, cursor: None, quit_after_frames: None, screenshot: None };
    let mut args = args.into_iter().map(Into::into);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data" => {
                let dir = args.next().ok_or("--data needs a folder")?;
                options.data_dir = PathBuf::from(dir);
            }
            "--frames" => {
                let n = args.next().ok_or("--frames needs a number")?;
                let n = n.parse().map_err(|_| format!("--frames: '{n}' is not a number"))?;
                options.quit_after_frames = Some(n);
            }
            "--cursor" => {
                let mut n = [0; 3];
                for v in n.iter_mut() {
                    let w = args.next().ok_or("--cursor needs x y level")?;
                    *v = w.parse().map_err(|_| format!("--cursor: '{w}' is not a number"))?;
                }
                if !(1..=7).contains(&n[2]) {
                    return Err(format!("--cursor: level {} is not 1–7", n[2]));
                }
                options.cursor = Some([n[0], n[1], n[2] - 1]);
            }
            "--map" => options.map = args.next().ok_or("--map needs a map name")?,
            "--level" => {
                let n = args.next().ok_or("--level needs a number")?;
                match n.parse::<i32>() {
                    Ok(l) if (1..=7).contains(&l) => options.level = l - 1,
                    _ => return Err(format!("--level: '{n}' is not 1–7")),
                }
            }
            "--screenshot" => {
                let file = args.next().ok_or("--screenshot needs a file name")?;
                options.screenshot = Some(PathBuf::from(file));
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    if options.screenshot.is_some() && options.quit_after_frames.is_none() {
        return Err("--screenshot needs --frames".into());
    }
    Ok(options)
}

/// Checks that the data folder looks like the converted data: it must
/// exist and hold the `maps`, `rules` and `tilesets` folders.
pub fn check_data_dir(dir: &std::path::Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("data folder not found: {}", dir.display()));
    }
    for sub in ["maps", "rules", "tilesets"] {
        if !dir.join(sub).is_dir() {
            return Err(format!("data folder {} has no '{sub}' folder", dir.display()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let o = parse(Vec::<String>::new()).unwrap();
        assert_eq!(o.data_dir, default_data_dir());
        assert_eq!(o.quit_after_frames, None);
        assert_eq!(o.map, "chapter01");
        assert_eq!(o.level, 6);
        assert_eq!(o.screenshot, None);
    }

    #[test]
    fn map_and_screenshot() {
        let o = parse(["--map", "chapter05", "--frames", "9", "--screenshot", "a.png"]).unwrap();
        assert_eq!(o.map, "chapter05");
        assert_eq!(o.screenshot, Some(PathBuf::from("a.png")));
        assert!(parse(["--screenshot", "a.png"]).is_err());
        assert_eq!(parse(["--level", "1"]).unwrap().level, 0);
        assert_eq!(parse(["--cursor", "40", "30", "1"]).unwrap().cursor, Some([40, 30, 0]));
        assert!(parse(["--cursor", "40", "30"]).is_err());
        assert!(parse(["--level", "8"]).is_err());
    }

    #[test]
    fn data_and_frames() {
        let o = parse(["--data", "x/y", "--frames", "5"]).unwrap();
        assert_eq!(o.data_dir, PathBuf::from("x/y"));
        assert_eq!(o.quit_after_frames, Some(5));
    }

    #[test]
    fn errors() {
        assert!(parse(["--data"]).is_err());
        assert!(parse(["--frames", "abc"]).is_err());
        assert!(parse(["--bogus"]).is_err());
    }

    #[test]
    fn missing_data_dir_is_reported() {
        assert!(check_data_dir(std::path::Path::new("no/such/folder")).is_err());
    }

    /// Needs the private data (CLIENT.md §3: skip when it is missing).
    #[test]
    fn real_data_dir_is_accepted() {
        let dir = default_data_dir();
        if !dir.is_dir() {
            eprintln!("skipped: {} not found", dir.display());
            return;
        }
        check_data_dir(&dir).unwrap();
    }
}
