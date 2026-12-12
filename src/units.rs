//! A map's characters: `units.txt` and the weapons they hold from
//! `items.txt` (DATA.md §7.3, §7.6), and the frame a standing character
//! shows (DATA.md §6). Only what drawing needs is read so far.

use std::collections::HashMap;
use std::path::Path;

use crate::anim::{AnimGroup, action};
use crate::text::{Document, LoadError, ints};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub id: String,
    /// Character type as the data writes it (`chaos_cultist`, …).
    pub kind: String,
    pub name: String,
    pub pos: [i32; 3],
    /// 0–7: 0 = up the screen, then clockwise (DATA.md §6).
    pub facing: i32,
    pub animation_group: u32,
    /// `weapon_def` of the ranged and melee weapon items, if any.
    pub ranged: Option<i32>,
    pub melee: Option<i32>,
}

/// Character types whose M key is always 0 **[code FUN_0044f1a0]**.
const ONE_WEAPON: [&str; 4] = ["tactical_marine", "devastator_marine", "chaos_space_marine", "chaos_cultist"];

/// Master-crafted and named weapons count as their plain weapon
/// **[code FUN_0044f1a0]** (DATA.md §6).
pub fn plain_weapon(w: i32) -> i32 {
    match w {
        42 => 5,
        43 => 6,
        44 => 8,
        45 => 0,
        46 => 1,
        47 => 2,
        48 => 21,
        49 => 24,
        50 | 52 => 25,
        51 | 53 => 26,
        55 => 54,
        _ => w,
    }
}

impl Unit {
    /// The W and M keys (DATA.md §6): W = ranged + 1 (0 if empty, always 0
    /// for the Flamer of Tzeentch); a melee weapon 23, 29 or 41 takes W
    /// instead; M = melee + 13 if both hands hold something, except for
    /// the one-weapon types.
    pub fn weapon_keys(&self) -> (i32, i32) {
        let ranged = self.ranged.map(plain_weapon);
        let melee = self.melee.map(plain_weapon);
        let mut w = ranged.map_or(0, |r| r + 1);
        if let Some(m) = melee.filter(|m| [23, 29, 41].contains(m)) {
            w = m + 1;
        }
        let m = match (ranged, melee) {
            (Some(_), Some(m)) if !ONE_WEAPON.contains(&self.kind.as_str()) => m + 13,
            _ => 0,
        };
        if self.kind == "flamer_of_tzeentch" {
            w = 0;
        }
        (w, m)
    }

    /// The frames of a standing character: the `stand` sequence with its
    /// weapons and facing, or `walk` for groups without `stand` (DATA.md
    /// §6). Drawn on its first frame (**unverified** for `walk`).
    pub fn stand_sequence(&self, g: &AnimGroup) -> Option<(usize, usize)> {
        let (w, m) = self.weapon_keys();
        let d = self.facing + 1;
        g.sequence([action::STAND, w, d, m]).or_else(|| g.sequence([action::WALK, w, d, m]))
    }
}

/// Reads `units.txt` and `items.txt` of `<data>/maps/<name>/`. Deleted
/// units (type `deleted`) are left out.
pub fn load(data_dir: &Path, name: &str) -> Result<Vec<Unit>, LoadError> {
    let dir = data_dir.join("maps").join(name);
    let items = load_weapon_defs(&dir.join("items.txt"))?;
    let doc = Document::read(&dir.join("units.txt"))?;
    doc.check_format()?;
    // An item ID past the end of the list counts as none (DATA.md §7.3).
    let weapon = |id: &str| items.get(id).copied().flatten();
    let mut out = Vec::new();
    for b in doc.blocks.iter().filter(|b| b.kind() == "unit") {
        let kind = doc.need_in(b, "type")?;
        if kind == "deleted" {
            continue;
        }
        let bad = |what: &str| doc.error(b.line, format!("unit {}: bad '{what}'", b.id()));
        let pos = ints::<3>(doc.need_in(b, "pos")?).ok_or_else(|| bad("pos"))?;
        let facing: i32 = doc.need_in(b, "facing")?.parse().map_err(|_| bad("facing"))?;
        let animation_group = doc.need_in(b, "animation_group")?.parse().map_err(|_| bad("animation_group"))?;
        out.push(Unit {
            id: b.id().to_string(),
            kind: kind.to_string(),
            name: b.get("name").unwrap_or("").to_string(),
            pos,
            facing: facing.rem_euclid(8),
            animation_group,
            ranged: b.get("ranged_weapon").and_then(weapon),
            melee: b.get("melee_weapon").and_then(weapon),
        });
    }
    Ok(out)
}

/// Item ID → its `weapon_def` (None for items without one).
fn load_weapon_defs(path: &Path) -> Result<HashMap<String, Option<i32>>, LoadError> {
    let doc = Document::read(path)?;
    doc.check_format()?;
    Ok(doc
        .blocks
        .iter()
        .filter(|b| b.kind() == "item")
        .map(|b| (b.id().to_string(), b.get("weapon_def").and_then(|v| v.parse().ok())))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_data_dir;

    fn unit(kind: &str, ranged: Option<i32>, melee: Option<i32>) -> Unit {
        Unit {
            id: "u0".into(),
            kind: kind.into(),
            name: String::new(),
            pos: [0; 3],
            facing: 0,
            animation_group: 1,
            ranged,
            melee,
        }
    }

    #[test]
    fn weapon_keys_follow_the_rule() {
        assert_eq!(unit("tactical_marine", Some(5), None).weapon_keys(), (6, 0));
        assert_eq!(unit("tactical_marine", Some(5), Some(20)).weapon_keys(), (6, 0)); // one-weapon type
        assert_eq!(unit("assault_marine", Some(1), Some(20)).weapon_keys(), (2, 33));
        assert_eq!(unit("assault_marine", Some(1), Some(23)).weapon_keys(), (24, 36)); // lightning claws take W
        assert_eq!(unit("assault_marine", None, Some(20)).weapon_keys(), (0, 0));
        assert_eq!(unit("tactical_marine", Some(42), None).weapon_keys(), (6, 0)); // master-crafted → plain
        assert_eq!(unit("flamer_of_tzeentch", Some(7), None).weapon_keys(), (0, 0));
    }

    /// Every character in the 15 campaign maps has its stand (or walk)
    /// sequence, and it holds real frames (DATA.md §6: all 878 in the
    /// 30 maps). Needs the private data.
    #[test]
    fn every_campaign_unit_has_its_sequence() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let mut groups: HashMap<u32, AnimGroup> = HashMap::new();
        let mut count = 0;
        for n in 1..=15 {
            let chapter = format!("chapter{n:02}");
            for u in load(&data, &chapter).unwrap() {
                let g = groups.entry(u.animation_group).or_insert_with(|| AnimGroup::load(&data, u.animation_group).unwrap());
                let seq = u.stand_sequence(g);
                assert!(seq.is_some(), "{chapter} {} ({}): no stand/walk for keys {:?}", u.id, u.kind, u.weapon_keys());
                count += 1;
            }
        }
        assert_eq!(count, 895 - 22); // DATA.md §7.2: 895 units, 22 deleted
    }

    #[test]
    fn map01_units() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let units = load(&data, "chapter01").unwrap();
        assert_eq!(units.len(), 58);
        let u0 = &units[0];
        assert_eq!((u0.id.as_str(), u0.kind.as_str(), u0.pos, u0.facing), ("u0", "chaos_cultist", [37, 56, 0], 4));
        assert_eq!(u0.animation_group, 26);
        assert!(u0.ranged.is_some());
    }
}
