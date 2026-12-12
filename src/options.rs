//! Command-line options.
//!
//! Usage:
//!   hammer_client [--data <dir>] [--frames <n>]
//!
//! `--data` points at the converted game data; by default it is the
//! `data` folder next to this repo (`../data`, DESIGN.md §6.1).
//! `--frames` quits after that many frames; for automatic tests.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub data_dir: PathBuf,
    pub quit_after_frames: Option<u32>,
}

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
    let mut options = Options { data_dir: default_data_dir(), quit_after_frames: None };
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
            other => return Err(format!("unknown option '{other}'")),
        }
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

    /// Needs the private data (DESIGN.md §6.4: skip when it is missing).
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
