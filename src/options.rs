//! Command-line options.
//!
//! Usage:
//!   hammer_client [--data <dir>] [--map <name>] [--frames <n>] [--screenshot <file.png>]
//!
//! `--data` points at the converted game data; by default it is the
//! `data` folder next to this repo (`../data`, CLIENT.md §1).
//! `--map` is the map folder under `maps/` (default `chapter01`).
//! `--frames` quits after that many frames; for automatic tests.
//! `--screenshot` saves the window to a PNG shortly before `--frames`
//! quits (needs `--frames`).

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub data_dir: PathBuf,
    pub map: String,
    pub quit_after_frames: Option<u32>,
    pub screenshot: Option<PathBuf>,
}

pub const USAGE: &str = "usage: hammer_client [--data <dir>] [--map <name>] [--frames <n>] [--screenshot <file.png>]";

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
        Options { data_dir: default_data_dir(), map: "chapter01".into(), quit_after_frames: None, screenshot: None };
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
            "--map" => options.map = args.next().ok_or("--map needs a map name")?,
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
        assert_eq!(o.screenshot, None);
    }

    #[test]
    fn map_and_screenshot() {
        let o = parse(["--map", "chapter05", "--frames", "9", "--screenshot", "a.png"]).unwrap();
        assert_eq!(o.map, "chapter05");
        assert_eq!(o.screenshot, Some(PathBuf::from("a.png")));
        assert!(parse(["--screenshot", "a.png"]).is_err());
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
