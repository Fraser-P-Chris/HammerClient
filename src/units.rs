//! A map's characters: `units.txt` and the weapons they hold from
//! `items.txt` (DATA.md §7.3, §7.6), and the frame a standing character
//! shows (DATA.md §6). Undecoded bytes and save-time fields are not read.

#[cfg(test)]
use std::collections::HashMap;
use std::path::Path;

use crate::anim::{AnimGroup, action};
use crate::state::{Item, number};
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
    pub stats: Stats,
    pub health: i32,
    pub max_health: i32,
    pub action_points: i32,
    pub max_action_points: i32,
    pub experience: i32,
    pub rank: i32,
    pub armour_rating: i32,
    /// Indexes into `GameState::items`.
    pub ranged_item: Option<usize>,
    pub melee_item: Option<usize>,
    pub clip: Option<usize>,
    /// The other carried items (up to 12).
    pub equipment: Vec<usize>,
}

/// A character's fighting values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    pub weapon_skill: i32,
    pub ballistic_skill: i32,
    pub strength: i32,
    pub toughness: i32,
    pub initiative: i32,
    pub attacks: i32,
    pub leadership: i32,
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

/// Reads `units.txt` of `<data>/maps/<name>/`; `items` are the map's
/// items, which the units point into. Deleted units (type `deleted`)
/// are left out.
pub fn load(data_dir: &Path, name: &str, items: &[Item]) -> Result<Vec<Unit>, LoadError> {
    let dir = data_dir.join("maps").join(name);
    let doc = Document::read(&dir.join("units.txt"))?;
    doc.check_format()?;
    // An item ID past the end of the list counts as none (DATA.md §7.3).
    let item = |id: &str| items.iter().position(|i| i.id == id);
    let weapon = |i: Option<usize>| i.and_then(|i| items[i].weapon_def);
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
        let ranged_item = b.get("ranged_weapon").and_then(item);
        let melee_item = b.get("melee_weapon").and_then(item);
        let num = |key: &str| number(&doc, b, key);
        out.push(Unit {
            id: b.id().to_string(),
            kind: kind.to_string(),
            name: b.get("name").unwrap_or("").to_string(),
            pos,
            facing: facing.rem_euclid(8),
            animation_group,
            ranged: weapon(ranged_item),
            melee: weapon(melee_item),
            stats: Stats {
                weapon_skill: num("weapon_skill")?,
                ballistic_skill: num("ballistic_skill")?,
                strength: num("strength")?,
                toughness: num("toughness")?,
                initiative: num("initiative")?,
                attacks: num("attacks")?,
                leadership: num("leadership")?,
            },
            health: num("health")?,
            max_health: num("max_health")?,
            action_points: num("action_points")?,
            max_action_points: num("max_action_points")?,
            experience: num("experience")?,
            rank: num("rank")?,
            armour_rating: num("armour_rating")?,
            ranged_item,
            melee_item,
            clip: b.get("clip").and_then(item),
            equipment: b.get("equipment").unwrap_or("").split_whitespace().filter_map(item).collect(),
        });
    }
    Ok(out)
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
            stats: Stats::default(),
            health: 1,
            max_health: 1,
            action_points: 0,
            max_action_points: 0,
            experience: 0,
            rank: 0,
            armour_rating: 0,
            ranged_item: None,
            melee_item: None,
            clip: None,
            equipment: Vec::new(),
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
            for u in crate::state::GameState::load(&data, &chapter).unwrap().units {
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
        let units = crate::state::GameState::load(&data, "chapter01").unwrap().units;
        assert_eq!(units.len(), 58);
        let u0 = &units[0];
        assert_eq!((u0.id.as_str(), u0.kind.as_str(), u0.pos, u0.facing), ("u0", "chaos_cultist", [37, 56, 0], 4));
        assert_eq!(u0.animation_group, 26);
        assert!(u0.ranged.is_some());
    }
}
