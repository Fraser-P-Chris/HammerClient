//! The game state of a mission: everything that changes while playing
//! (FEATURES A4). Plain data with no Bevy types, so rules can be tested
//! without a window. Walking and the other commands are not here yet.

use std::collections::HashMap;
use std::path::Path;

use crate::text::{Block, Document, LoadError, ints};
use crate::units::{self, Unit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Player,
    Enemy,
}

/// `[action_points]` of `rules/game.txt`: the cost of each action by its
/// name in the file.
#[derive(Debug, Clone, Default)]
pub struct ApCosts(HashMap<String, i32>);

impl ApCosts {
    pub fn get(&self, action: &str) -> Option<i32> {
        self.0.get(action).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub weapon_def: Option<i32>,
    pub shots_left: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Squad {
    pub id: String,
    /// Squad type number (DATA.md §7.2).
    pub kind: i32,
    pub side: Side,
    /// Indexes into `GameState::units`, in squad order.
    pub members: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vehicle {
    pub id: String,
    pub kind: String,
    pub pos: [i32; 3],
    pub action_points: i32,
    pub max_action_points: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canister {
    pub id: String,
    pub kind: String,
    pub pos: [i32; 3],
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub costs: ApCosts,
    pub units: Vec<Unit>,
    pub squads: Vec<Squad>,
    pub items: Vec<Item>,
    pub vehicles: Vec<Vehicle>,
    pub canisters: Vec<Canister>,
    /// Turn number, from 1.
    pub turn: u32,
    /// Whose turn it is. That the player starts is **unverified**
    /// (FEATURES D1).
    pub active: Side,
}

/// Squad types 1–9 are the player's, 10 and up the enemy's (DATA.md
/// §7.2).
fn squad_side(kind: i32) -> Side {
    if kind <= 9 { Side::Player } else { Side::Enemy }
}

/// A number of a record, or an error naming the record.
pub(crate) fn number(doc: &Document, b: &Block, key: &str) -> Result<i32, LoadError> {
    let v = doc.need_in(b, key)?;
    v.parse().map_err(|_| doc.error(b.line, format!("[{}]: bad '{key}' ({v})", b.words.join(" "))))
}

fn position(doc: &Document, b: &Block) -> Result<[i32; 3], LoadError> {
    ints::<3>(doc.need_in(b, "pos")?).ok_or_else(|| doc.error(b.line, format!("[{}]: bad 'pos'", b.words.join(" "))))
}

fn open(path: &Path) -> Result<Document, LoadError> {
    let doc = Document::read(path)?;
    doc.check_format()?;
    Ok(doc)
}

fn blocks<'a>(doc: &'a Document, kind: &'a str) -> impl Iterator<Item = &'a Block> {
    doc.blocks.iter().filter(move |b| b.kind() == kind)
}

impl GameState {
    /// The state at the start of the mission on map `name`. Every unit
    /// and vehicle gets its full action points (the map files hold 0).
    pub fn load(data_dir: &Path, name: &str) -> Result<GameState, LoadError> {
        let dir = data_dir.join("maps").join(name);
        let costs = load_costs(&data_dir.join("rules").join("game.txt"))?;
        let items = load_items(&dir.join("items.txt"))?;
        let mut units = units::load(data_dir, name, &items)?;
        for u in &mut units {
            u.action_points = u.max_action_points;
        }
        let squads = load_squads(&dir.join("squads.txt"), &units)?;

        let doc = open(&dir.join("vehicles.txt"))?;
        let mut vehicles = Vec::new();
        for b in blocks(&doc, "vehicle") {
            let max = number(&doc, b, "max_action_points")?;
            vehicles.push(Vehicle {
                id: b.id().to_string(),
                kind: doc.need_in(b, "type")?.to_string(),
                pos: position(&doc, b)?,
                action_points: max,
                max_action_points: max,
            });
        }

        let doc = open(&dir.join("canisters.txt"))?;
        let mut canisters = Vec::new();
        for b in blocks(&doc, "canister") {
            canisters.push(Canister {
                id: b.id().to_string(),
                kind: doc.need_in(b, "type")?.to_string(),
                pos: position(&doc, b)?,
            });
        }

        Ok(GameState { costs, units, squads, items, vehicles, canisters, turn: 1, active: Side::Player })
    }

    /// The side a unit belongs to: its squad's. `None` for a unit that
    /// no squad lists.
    pub fn side_of(&self, unit: usize) -> Option<Side> {
        self.squads.iter().find(|s| s.members.contains(&unit)).map(|s| s.side)
    }

    /// The first unit standing on a square.
    pub fn unit_at(&self, pos: [i32; 3]) -> Option<usize> {
        self.units.iter().position(|u| u.pos == pos)
    }
}

fn load_costs(path: &Path) -> Result<ApCosts, LoadError> {
    let doc = open(path)?;
    let b = blocks(&doc, "action_points").next().ok_or_else(|| doc.error(0, "no [action_points]".into()))?;
    let mut costs = HashMap::new();
    for e in &b.entries {
        let v = e.value.parse().map_err(|_| doc.error(e.line, format!("bad '{}'", e.key)))?;
        costs.insert(e.key.clone(), v);
    }
    Ok(ApCosts(costs))
}

fn load_items(path: &Path) -> Result<Vec<Item>, LoadError> {
    let doc = open(path)?;
    let mut out = Vec::new();
    for b in blocks(&doc, "item") {
        out.push(Item {
            id: b.id().to_string(),
            kind: doc.need_in(b, "type")?.to_string(),
            weapon_def: b.get("weapon_def").and_then(|v| v.parse().ok()),
            shots_left: number(&doc, b, "shots_left")?,
        });
    }
    Ok(out)
}

/// Members that are deleted units (not loaded) are left out.
fn load_squads(path: &Path, units: &[Unit]) -> Result<Vec<Squad>, LoadError> {
    let doc = open(path)?;
    let index: HashMap<&str, usize> = units.iter().enumerate().map(|(i, u)| (u.id.as_str(), i)).collect();
    let mut out = Vec::new();
    for b in blocks(&doc, "squad") {
        let kind = number(&doc, b, "type")?;
        let members = doc.need_in(b, "units")?.split_whitespace().filter_map(|id| index.get(id).copied()).collect();
        out.push(Squad { id: b.id().to_string(), kind, side: squad_side(kind), members });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_data_dir;

    #[test]
    fn squad_types_give_the_side() {
        assert_eq!(squad_side(1), Side::Player);
        assert_eq!(squad_side(9), Side::Player);
        assert_eq!(squad_side(10), Side::Enemy);
        assert_eq!(squad_side(23), Side::Enemy);
    }

    /// All 15 campaign maps load; every unit is in exactly one squad and
    /// starts with full action points. Needs the private data.
    #[test]
    fn campaign_maps_load() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        for n in 1..=15 {
            let chapter = format!("chapter{n:02}");
            let s = GameState::load(&data, &chapter).unwrap();
            for (i, u) in s.units.iter().enumerate() {
                let squads = s.squads.iter().filter(|q| q.members.contains(&i)).count();
                assert_eq!(squads, 1, "{chapter} {}: in {squads} squads", u.id);
                assert!(u.max_action_points > 0, "{chapter} {}: no action points", u.id);
                assert_eq!(u.action_points, u.max_action_points);
                assert!(u.health > 0, "{chapter} {}: no health", u.id);
            }
            assert!(s.squads.iter().any(|q| q.side == Side::Player), "{chapter}: no player squad");
            assert!(s.squads.iter().any(|q| q.side == Side::Enemy), "{chapter}: no enemy squad");
        }
    }

    #[test]
    fn map01_state() {
        let data = default_data_dir();
        if !data.is_dir() {
            eprintln!("skipped: {} not found", data.display());
            return;
        }
        let s = GameState::load(&data, "chapter01").unwrap();
        assert_eq!((s.units.len(), s.turn, s.active), (58, 1, Side::Player));
        assert_eq!((s.costs.get("walk"), s.costs.get("run")), (Some(3), Some(2)));
        assert_eq!(s.units[0].max_action_points, 33);
        assert_eq!(s.side_of(0), Some(Side::Enemy));
        assert_eq!(s.unit_at([37, 56, 0]), Some(0));
        assert!(!s.items.is_empty() && !s.canisters.is_empty());
    }
}
