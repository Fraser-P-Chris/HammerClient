//! Reader for our own two-block text syntax (DATA.md §2).
//!
//! A file has file keys (`key = value` lines before the first block),
//! then blocks. A block starts with `[kind id ...]`. Record blocks hold
//! `key = value` lines; grid blocks (`[grid ...]`) hold rows of cells
//! separated by single spaces. `#` starts a comment line. Errors name the
//! file and line.

use std::fmt;
use std::path::{Path, PathBuf};

/// A problem reading a data file, with the file and line where it was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}: {}", self.file.display(), self.message)
        } else {
            write!(f, "{} line {}: {}", self.file.display(), self.line, self.message)
        }
    }
}

impl std::error::Error for LoadError {}

/// One `key = value` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub value: String,
    pub line: usize,
}

/// One `[...]` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The words inside the brackets: `[tile jungtil_000]` → ["tile", "jungtil_000"].
    pub words: Vec<String>,
    pub line: usize,
    /// Record blocks: the key lines, in order (keys may repeat).
    pub entries: Vec<Entry>,
    /// Grid blocks: one row per line, each row a list of cells.
    pub rows: Vec<Vec<String>>,
}

impl Block {
    pub fn kind(&self) -> &str {
        self.words.first().map(String::as_str).unwrap_or("")
    }

    /// The id: the second word, or "" if there is none.
    pub fn id(&self) -> &str {
        self.words.get(1).map(String::as_str).unwrap_or("")
    }

    /// The first value of `key`, if any.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.iter().find(|e| e.key == key).map(|e| e.value.as_str())
    }
}

/// A whole file.
#[derive(Debug, Clone)]
pub struct Document {
    pub file: PathBuf,
    pub keys: Vec<Entry>,
    pub blocks: Vec<Block>,
}

impl Document {
    pub fn read(path: &Path) -> Result<Document, LoadError> {
        let text = std::fs::read_to_string(path).map_err(|e| LoadError {
            file: path.to_path_buf(),
            line: 0,
            message: e.to_string(),
        })?;
        Document::parse(path, &text)
    }

    pub fn parse(path: &Path, text: &str) -> Result<Document, LoadError> {
        let err = |line: usize, message: String| LoadError { file: path.to_path_buf(), line, message };
        let mut doc = Document { file: path.to_path_buf(), keys: Vec::new(), blocks: Vec::new() };
        for (i, raw) in text.lines().enumerate() {
            let n = i + 1;
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            if line.starts_with('#') {
                continue;
            }
            if line.trim().is_empty() {
                continue;
            }
            if let Some(inner) = line.strip_prefix('[') {
                let inner = inner.strip_suffix(']').ok_or_else(|| err(n, "block header without ']'".into()))?;
                let words: Vec<String> = inner.split_whitespace().map(str::to_string).collect();
                if words.is_empty() {
                    return Err(err(n, "empty block header".into()));
                }
                doc.blocks.push(Block { words, line: n, entries: Vec::new(), rows: Vec::new() });
                continue;
            }
            let in_grid = doc.blocks.last().is_some_and(|b| b.kind() == "grid");
            if in_grid {
                let row = line.split(' ').map(str::to_string).collect();
                doc.blocks.last_mut().unwrap().rows.push(row);
                continue;
            }
            // `key = value` (value exactly as written) or `key =`.
            let (key, value) = match line.split_once(" = ") {
                Some((k, v)) => (k, v),
                None => match line.strip_suffix(" =") {
                    Some(k) => (k, ""),
                    None => return Err(err(n, format!("expected 'key = value', found '{line}'"))),
                },
            };
            let entry = Entry { key: key.to_string(), value: value.to_string(), line: n };
            match doc.blocks.last_mut() {
                Some(b) => b.entries.push(entry),
                None => doc.keys.push(entry),
            }
        }
        Ok(doc)
    }

    /// The first value of file key `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.keys.iter().find(|e| e.key == key).map(|e| e.value.as_str())
    }

    /// File key `key`, or an error naming it.
    pub fn need(&self, key: &str) -> Result<&str, LoadError> {
        self.get(key).ok_or_else(|| self.error(0, format!("missing '{key}'")))
    }

    pub fn error(&self, line: usize, message: String) -> LoadError {
        LoadError { file: self.file.clone(), line, message }
    }

    /// Key `key` of `block`, or an error naming the block.
    pub fn need_in<'a>(&self, block: &'a Block, key: &str) -> Result<&'a str, LoadError> {
        block
            .get(key)
            .ok_or_else(|| self.error(block.line, format!("[{}] has no '{key}'", block.words.join(" "))))
    }

    /// Checks `format = 1`.
    pub fn check_format(&self) -> Result<(), LoadError> {
        match self.get("format") {
            Some("1") => Ok(()),
            Some(v) => Err(self.error(0, format!("format {v} is not supported (expected 1)"))),
            None => Err(self.error(0, "missing 'format'".into())),
        }
    }
}

/// Reads `n` whitespace-separated integers from `value`.
pub fn ints<const N: usize>(value: &str) -> Option<[i32; N]> {
    let mut out = [0; N];
    let mut words = value.split_whitespace();
    for v in out.iter_mut() {
        *v = words.next()?.parse().ok()?;
    }
    words.next().is_none().then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_grids_and_comments() {
        let text = "# c\nformat = 1\ntitle = A b  \n\n[unit u0]\nname = X\nmessage = one\nmessage = two\nempty =\n\n[grid level 0]\naa.... ......\n..b... ......\n";
        let d = Document::parse(Path::new("t.txt"), text).unwrap();
        d.check_format().unwrap();
        assert_eq!(d.get("title"), Some("A b  "));
        assert_eq!(d.blocks.len(), 2);
        let u = &d.blocks[0];
        assert_eq!((u.kind(), u.id()), ("unit", "u0"));
        assert_eq!(u.get("message"), Some("one"));
        assert_eq!(u.entries.iter().filter(|e| e.key == "message").count(), 2);
        assert_eq!(u.get("empty"), Some(""));
        let g = &d.blocks[1];
        assert_eq!(g.words, ["grid", "level", "0"]);
        assert_eq!(g.rows, [["aa....", "......"], ["..b...", "......"]]);
    }

    #[test]
    fn errors_name_the_line() {
        let e = Document::parse(Path::new("t.txt"), "format = 1\nbroken line\n").unwrap_err();
        assert_eq!(e.line, 2);
        assert!(e.to_string().contains("t.txt line 2"));
        let e = Document::parse(Path::new("t.txt"), "format = 2\n").unwrap().check_format().unwrap_err();
        assert!(e.message.contains("format 2"));
    }

    #[test]
    fn int_lists() {
        assert_eq!(ints::<3>("41 33 0"), Some([41, 33, 0]));
        assert_eq!(ints::<2>("-40 -150"), Some([-40, -150]));
        assert_eq!(ints::<2>("1 2 3"), None);
        assert_eq!(ints::<2>("1 x"), None);
    }
}
