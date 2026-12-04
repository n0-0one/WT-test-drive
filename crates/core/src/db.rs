//! Vehicle / map / base-mission database. Built from the War Thunder datamine
//! by `datamine::build`, stored as deflate-compressed JSON.

use serde::{Deserialize, Serialize};

pub const SCHEMA: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Kind {
    Ground,
    Naval,
    Air,
    Heli,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Ground, Kind::Naval, Kind::Air, Kind::Heli];

    /// `unitClass` values from `char.vromfs.bin_u/config/wpcost.blkx`.
    pub fn from_unit_class(c: &str) -> Option<Kind> {
        Some(match c {
            "exp_tank" | "exp_heavy_tank" | "exp_tank_destroyer" | "exp_SPAA" => Kind::Ground,
            "exp_fighter" | "exp_assault" | "exp_bomber" => Kind::Air,
            "exp_helicopter" => Kind::Heli,
            "exp_cruiser" | "exp_destroyer" | "exp_torpedo_boat" | "exp_gun_boat" | "exp_torpedo_gun_boat"
            | "exp_submarine_chaser" | "exp_naval_ferry_barge" => Kind::Naval,
            _ => return None,
        })
    }

    /// Mission `units{}` block that holds this kind of unit.
    pub fn units_block(self) -> &'static str {
        match self {
            Kind::Ground => "tankModels",
            Kind::Naval => "ships",
            Kind::Air | Kind::Heli => "armada",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    /// `sum_weapons` from wpcost: (weapon id, count).
    #[serde(default)]
    pub weapons: Vec<(String, u16)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ammo {
    /// Bullet modification id, written to `bulletsN` in a mission.
    pub id: String,
    /// `maxCount` from wpcost (0 = not given).
    #[serde(default)]
    pub max: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: String,
    pub kind: Kind,
    /// wpcost `unitClass` (empty for AI-only units).
    #[serde(default)]
    pub class: String,
    /// `country_*` (empty when unknown).
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub rank: u8,
    /// economicRank arcade / realistic / simulator (BR = 1 + er/3).
    #[serde(default)]
    pub er: [u16; 3],
    /// Listed in `shop.blkx` (the research tree players see).
    #[serde(default)]
    pub shop: bool,
    /// Present only as a unit file (AI / target units), not in wpcost.
    #[serde(default)]
    pub ai_only: bool,
    #[serde(default)]
    pub presets: Vec<Preset>,
    #[serde(default)]
    pub ammo: Vec<Ammo>,
    /// Short name per language (index into `Db::strings`), `u32::MAX` = missing.
    #[serde(default)]
    pub name: Vec<u32>,
}

impl Vehicle {
    pub fn br(&self, mode: usize) -> f32 {
        let er = self.er[mode.min(2)] as f32;
        ((1.0 + er / 3.0) * 10.0).round() / 10.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Level {
    /// e.g. `firing_range` (file `levels/firing_range.bin`).
    pub id: String,
    #[serde(default)]
    pub name: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spawn {
    Ground,
    Water,
    Runway,
    Carrier,
    Air,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BaseMission {
    /// File stem in the datamine, e.g. `testflight_germany_tft`.
    pub id: String,
    /// Datamine path it came from.
    pub path: String,
    pub kind: Kind,
    pub level: String,
    /// How the base mission spawns the player.
    pub spawn: Spawn,
    /// Name of the player unit (`mission_settings/player/wing`).
    pub player: String,
    /// Mission text (BLK).
    pub blk: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Db {
    pub schema: u32,
    /// Datamine version file content, e.g. `2.61.0.65`.
    pub game_version: String,
    /// Where it was built from (repository@ref or local path).
    pub source: String,
    /// Language column names from `lang.vromfs.bin_u/lang/units.csv` (English, French, ...).
    pub langs: Vec<String>,
    pub strings: Vec<String>,
    pub vehicles: Vec<Vehicle>,
    pub levels: Vec<Level>,
    pub bases: Vec<BaseMission>,
}

#[derive(Debug)]
pub enum DbError {
    Decompress(String),
    Json(serde_json::Error),
    Schema(u32),
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbError::Decompress(e) => write!(f, "database decompression failed: {e}"),
            DbError::Json(e) => write!(f, "database is not valid: {e}"),
            DbError::Schema(v) => write!(f, "database schema {v} is not supported (expected {SCHEMA})"),
        }
    }
}
impl std::error::Error for DbError {}

impl Db {
    pub fn to_bytes(&self) -> Vec<u8> {
        let json = serde_json::to_vec(self).expect("db serializes");
        miniz_oxide::deflate::compress_to_vec(&json, 9)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Db, DbError> {
        // 256 MiB cap guards against a corrupt or hostile cache file.
        let json = miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, 256 << 20)
            .map_err(|e| DbError::Decompress(format!("{e:?}")))?;
        let db: Db = serde_json::from_slice(&json).map_err(DbError::Json)?;
        if db.schema != SCHEMA {
            return Err(DbError::Schema(db.schema));
        }
        Ok(db)
    }

    pub fn vehicle(&self, id: &str) -> Option<&Vehicle> {
        self.vehicles.iter().find(|v| v.id == id)
    }

    pub fn base(&self, id: &str) -> Option<&BaseMission> {
        self.bases.iter().find(|b| b.id == id)
    }

    pub fn lang_index(&self, column: &str) -> Option<usize> {
        self.langs.iter().position(|l| l.eq_ignore_ascii_case(column))
    }

    fn pick(&self, idx: &[u32], lang: usize) -> Option<&str> {
        let get = |i: usize| idx.get(i).copied().filter(|&s| s != u32::MAX).and_then(|s| self.strings.get(s as usize));
        get(lang).or_else(|| get(0)).map(String::as_str).filter(|s| !s.is_empty())
    }

    /// Display name of a vehicle in language column `lang` (falls back to English, then the id).
    pub fn vehicle_name<'a>(&'a self, v: &'a Vehicle, lang: usize) -> &'a str {
        self.pick(&v.name, lang).unwrap_or(&v.id)
    }

    pub fn level_name<'a>(&'a self, level: &'a str, lang: usize) -> &'a str {
        self.levels
            .iter()
            .find(|l| l.id == level)
            .and_then(|l| self.pick(&l.name, lang))
            .unwrap_or(level)
    }
}

/// Interns strings so repeated translations share one slot.
#[derive(Default)]
pub struct Interner {
    pub strings: Vec<String>,
    map: std::collections::HashMap<String, u32>,
}

impl Interner {
    pub fn add(&mut self, s: &str) -> u32 {
        if s.is_empty() {
            return u32::MAX;
        }
        if let Some(&i) = self.map.get(s) {
            return i;
        }
        let i = self.strings.len() as u32;
        self.strings.push(s.to_string());
        self.map.insert(s.to_string(), i);
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn br_from_economic_rank() {
        let mut v = Vehicle {
            id: "x".into(),
            kind: Kind::Ground,
            class: String::new(),
            country: String::new(),
            rank: 1,
            er: [0, 15, 17],
            shop: true,
            ai_only: false,
            presets: vec![],
            ammo: vec![],
            name: vec![],
        };
        assert_eq!(v.br(0), 1.0);
        assert_eq!(v.br(1), 6.0);
        assert_eq!(v.br(2), 6.7);
        v.er = [1, 2, 18];
        assert_eq!(v.br(0), 1.3);
        assert_eq!(v.br(1), 1.7);
        assert_eq!(v.br(2), 7.0);
    }

    #[test]
    fn db_roundtrip() {
        let db = Db { schema: SCHEMA, game_version: "2.61.0.65".into(), ..Default::default() };
        let back = Db::from_bytes(&db.to_bytes()).unwrap();
        assert_eq!(back.game_version, "2.61.0.65");
        let bad = Db { schema: 99, ..Default::default() };
        assert!(matches!(Db::from_bytes(&bad.to_bytes()), Err(DbError::Schema(99))));
    }
}
