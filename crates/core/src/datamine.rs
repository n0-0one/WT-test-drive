//! Builds the database from a War Thunder datamine tree
//! (layout of github.com/gszabi99/War-Thunder-Datamine).
//!
//! Inputs (paths relative to the datamine root):
//! - `version`
//! - `char.vromfs.bin_u/config/wpcost.blkx`   unit class, country, rank, economic rank, presets, ammo
//! - `char.vromfs.bin_u/config/unittags.blkx` every unit the game knows, incl. AI-only units
//! - `char.vromfs.bin_u/config/shop.blkx`     research tree membership
//! - `lang.vromfs.bin_u/lang/units.csv`       vehicle names, 20+ languages
//! - `lang.vromfs.bin_u/lang/missions_locations.csv` map names
//! - `mis.vromfs.bin_u/gamedata/missions/training/testflight/...` Gaijin's own test drive missions (bases)

use crate::blk::{self, Block, Item, Val};
use crate::db::{Ammo, BaseMission, Db, Interner, Kind, Level, Preset, Spawn, Vehicle, SCHEMA};
use std::collections::{BTreeMap, HashMap, HashSet};

pub trait Source {
    /// Read one file by datamine-relative path.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;
    fn describe(&self) -> String;
}

pub struct LocalDir(pub std::path::PathBuf);

impl Source for LocalDir {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let p = self.0.join(path);
        std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))
    }
    fn describe(&self) -> String {
        self.0.display().to_string()
    }
}

pub const P_VERSION: &str = "version";
pub const P_WPCOST: &str = "char.vromfs.bin_u/config/wpcost.blkx";
pub const P_UNITTAGS: &str = "char.vromfs.bin_u/config/unittags.blkx";
pub const P_SHOP: &str = "char.vromfs.bin_u/config/shop.blkx";
pub const P_UNITS_CSV: &str = "lang.vromfs.bin_u/lang/units.csv";
pub const P_LOCATIONS_CSV: &str = "lang.vromfs.bin_u/lang/missions_locations.csv";
const TESTFLIGHT: &str = "mis.vromfs.bin_u/gamedata/missions/training/testflight/";

/// Gaijin test drive missions used as bases, by datamine-relative path under `TESTFLIGHT`.
/// Chosen because each one is self-contained enough to run as a user mission
/// (the `aircraft/test_flight_universal_*` family depends on engine-side testFlight
/// scripting and is left out).
pub const BASE_MISSIONS: &[(&str, Kind)] = &[
    ("tank/testflight_ussr_tft.blkx", Kind::Ground),
    ("tank/testflight_germany_tft.blkx", Kind::Ground),
    ("tank/testflight_era_tft.blkx", Kind::Ground),
    ("tank/testflight_era_fulda_tft.blkx", Kind::Ground),
    ("ship/testflight_ussr_tfs.blkx", Kind::Naval),
    ("ship/testflight_destroyer_ussr_tfs.blkx", Kind::Naval),
    ("ship/testflight_submarine_usa_tfs.blkx", Kind::Naval),
    ("testflight_alps.blkx", Kind::Air),
    ("testflight_berlin_jet.blkx", Kind::Air),
    ("testflight_britain.blkx", Kind::Air),
    ("testflight_britain_jet.blkx", Kind::Air),
    ("testflight_britain_navy.blkx", Kind::Air),
    ("testflight_britain_navy_jet.blkx", Kind::Air),
    ("testflight_crater.blkx", Kind::Air),
    ("testflight_crater_hydroplane.blkx", Kind::Air),
    ("testflight_denmark.blkx", Kind::Air),
    ("testflight_denmark_jet.blkx", Kind::Air),
    ("testflight_france.blkx", Kind::Air),
    ("testflight_france_jet.blkx", Kind::Air),
    ("testflight_guadalcanal.blkx", Kind::Air),
    ("testflight_honolulu.blkx", Kind::Air),
    ("testflight_hydrobase.blkx", Kind::Air),
    ("testflight_israel.blkx", Kind::Air),
    ("testflight_israel_jet.blkx", Kind::Air),
    ("testflight_iwo_jima_jet.blkx", Kind::Air),
    ("testflight_japan_jet.blkx", Kind::Air),
    ("testflight_krymsk.blkx", Kind::Air),
    ("testflight_krymsk_jet.blkx", Kind::Air),
    ("testflight_krymsk_navy_jet.blkx", Kind::Air),
    ("testflight_malta.blkx", Kind::Air),
    ("testflight_malta_hydrobase.blkx", Kind::Air),
    ("testflight_midway_japanese.blkx", Kind::Air),
    ("testflight_midway_jet.blkx", Kind::Air),
    ("testflight_midway_usa.blkx", Kind::Air),
    ("testflight_moresby.blkx", Kind::Air),
    ("testflight_mozdok_ucav.blkx", Kind::Air),
    ("testflight_norway.blkx", Kind::Air),
    ("testflight_norway_hydrobase.blkx", Kind::Air),
    ("testflight_peleliu.blkx", Kind::Air),
    ("testflight_ruhr.blkx", Kind::Air),
    ("testflight_sicily.blkx", Kind::Air),
    ("testflight_sicily_jet.blkx", Kind::Air),
    ("testflight_sinai.blkx", Kind::Air),
    ("testflight_sinai_jet.blkx", Kind::Air),
    ("testflight_stalingrad_in_air.blkx", Kind::Air),
    ("testflight_wake_island_jet.blkx", Kind::Air),
    ("testflight_wake_island_navy_jet.blkx", Kind::Air),
    ("testflight_water.blkx", Kind::Air),
    ("testflight_zhengzhou.blkx", Kind::Air),
    ("testflight_zhengzhou_jet.blkx", Kind::Air),
    ("testflight_krymsk_heli.blkx", Kind::Heli),
    ("testflight_mozdok_heli.blkx", Kind::Heli),
    ("testflight_denmark_heli_hydrobase.blkx", Kind::Heli),
];

pub fn base_paths() -> impl Iterator<Item = String> {
    BASE_MISSIONS.iter().map(|(p, _)| format!("{TESTFLIGHT}{p}"))
}

/// Every file `build` reads, for prefetching over the network.
pub fn required_paths() -> Vec<String> {
    let mut v: Vec<String> = [P_VERSION, P_WPCOST, P_UNITTAGS, P_SHOP, P_UNITS_CSV, P_LOCATIONS_CSV]
        .iter()
        .map(|s| s.to_string())
        .collect();
    v.extend(base_paths());
    v
}

fn json(src: &dyn Source, path: &str) -> Result<serde_json::Value, String> {
    let bytes = src.read(path)?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))
}

/// Minimal CSV reader for the game's `;`-separated, `"`-quoted language files.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            ';' => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Strip the game's in-font glyphs (nation/premium/squadron markers drawn from
/// symbol and private-use code points) that normal fonts cannot show.
pub fn clean_name(s: &str) -> String {
    let kept: String = s
        .chars()
        .map(|c| if c == '\t' { ' ' } else { c })
        .filter(|&c| {
            let o = c as u32;
            !(o == 0x200B
                || (0x2400..=0x243F).contains(&o)
                || (0x2580..=0x26FF).contains(&o)
                || o == 0x22E0
                || (0xE000..=0xF8FF).contains(&o))
        })
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct LangTable {
    langs: Vec<String>,
    rows: HashMap<String, Vec<String>>,
}

fn lang_table(text: &str) -> LangTable {
    let mut it = parse_csv(text).into_iter();
    let header = it.next().unwrap_or_default();
    // header cells look like "<English>"; the first is the id column.
    let langs: Vec<String> = header
        .iter()
        .skip(1)
        .map(|h| h.trim_matches(|c| c == '<' || c == '>').to_string())
        .take_while(|h| !h.is_empty() && !h.contains('|'))
        .filter(|h| !h.eq_ignore_ascii_case("comments") && !h.eq_ignore_ascii_case("max_chars"))
        .collect();
    let n = langs.len();
    let mut rows = HashMap::new();
    for r in it {
        if r.is_empty() || r[0].is_empty() {
            continue;
        }
        let vals: Vec<String> = r.iter().skip(1).take(n).map(|s| clean_name(s)).collect();
        rows.insert(r[0].clone(), vals);
    }
    LangTable { langs, rows }
}

/// Names for `keys` (first key found wins), one entry per language in `langs`,
/// matched to the table's columns by language name.
fn names(table: &LangTable, keys: &[String], interner: &mut Interner, langs: &[String]) -> Vec<u32> {
    for k in keys {
        if let Some(r) = table.rows.get(k) {
            return langs
                .iter()
                .map(|l| {
                    let col = table.langs.iter().position(|c| c == l);
                    interner.add(col.and_then(|c| r.get(c)).map(String::as_str).unwrap_or(""))
                })
                .collect();
        }
    }
    Vec::new()
}

fn collect_shop(v: &serde_json::Value, known: &serde_json::Map<String, serde_json::Value>, out: &mut HashSet<String>) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, child) in m {
                if known.contains_key(k) {
                    out.insert(k.clone());
                }
                collect_shop(child, known, out);
            }
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| collect_shop(x, known, out)),
        _ => {}
    }
}

fn kind_from_unittags(t: &serde_json::Value) -> Option<Kind> {
    Some(match t.get("type")?.as_str()? {
        "tank" => Kind::Ground,
        "ship" => Kind::Naval,
        "aircraft" => Kind::Air,
        "helicopter" => Kind::Heli,
        _ => return None,
    })
}

pub struct Report {
    pub vehicles: usize,
    pub bases: usize,
    pub skipped_bases: Vec<String>,
}

/// Build a database. `keep_bases_from` lets a vehicle-only refresh keep base missions
/// when the source cannot serve them.
pub fn build(src: &dyn Source, source_label: &str) -> Result<(Db, Report), String> {
    let version = String::from_utf8_lossy(&src.read(P_VERSION)?).trim().to_string();
    if version.is_empty() || version.len() > 32 || !version.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Err(format!("unexpected datamine version '{version}'"));
    }
    let wpcost = json(src, P_WPCOST)?;
    let wp = wpcost.as_object().ok_or("wpcost.blkx is not an object")?;
    let unittags = json(src, P_UNITTAGS)?;
    let ut = unittags.as_object().ok_or("unittags.blkx is not an object")?;
    let shop = json(src, P_SHOP)?;
    let mut in_shop = HashSet::new();
    collect_shop(&shop, wp, &mut in_shop);

    let units_csv = String::from_utf8_lossy(&src.read(P_UNITS_CSV)?).into_owned();
    let names_tbl = lang_table(&units_csv);
    let loc_csv = String::from_utf8_lossy(&src.read(P_LOCATIONS_CSV)?).into_owned();
    let loc_tbl = lang_table(&loc_csv);
    if names_tbl.langs.is_empty() {
        return Err("units.csv has no language columns".into());
    }
    let langs = names_tbl.langs.clone();
    let mut interner = Interner::default();

    let mut vehicles: BTreeMap<String, Vehicle> = BTreeMap::new();
    for (id, w) in wp {
        let Some(w) = w.as_object() else { continue };
        let class = w.get("unitClass").and_then(|c| c.as_str()).unwrap_or("");
        let Some(kind) = Kind::from_unit_class(class) else { continue };
        let er = |k: &str| w.get(k).and_then(|x| x.as_u64()).unwrap_or(0).min(u16::MAX as u64) as u16;
        let mut presets = Vec::new();
        if matches!(kind, Kind::Air | Kind::Heli | Kind::Ground) {
            if let Some(ws) = w.get("weapons").and_then(|x| x.as_object()) {
                for (pid, p) in ws {
                    let weapons = p
                        .get("sum_weapons")
                        .and_then(|s| s.as_object())
                        .map(|s| s.iter().map(|(k, n)| (k.clone(), n.as_u64().unwrap_or(0).min(u16::MAX as u64) as u16)).collect())
                        .unwrap_or_default();
                    presets.push(Preset { id: pid.clone(), weapons });
                }
            }
        }
        let mut ammo = Vec::new();
        if matches!(kind, Kind::Ground | Kind::Naval) {
            if let Some(ms) = w.get("modifications").and_then(|x| x.as_object()) {
                for (mid, m) in ms {
                    if m.get("ammoCount").is_some() {
                        let max = m.get("maxCount").and_then(|x| x.as_u64()).unwrap_or(0).min(u16::MAX as u64) as u16;
                        ammo.push(Ammo { id: mid.clone(), max });
                    }
                }
            }
        }
        let name = names(&names_tbl, &[format!("{id}_shop"), format!("{id}_0")], &mut interner, &langs);
        vehicles.insert(
            id.clone(),
            Vehicle {
                id: id.clone(),
                kind,
                class: class.to_string(),
                country: w.get("country").and_then(|c| c.as_str()).unwrap_or("").to_string(),
                rank: w.get("rank").and_then(|x| x.as_u64()).unwrap_or(0).min(255) as u8,
                er: [er("economicRankArcade"), er("economicRankHistorical"), er("economicRankSimulation")],
                shop: in_shop.contains(id),
                ai_only: false,
                presets,
                ammo,
                name,
            },
        );
    }
    // AI-only units known to the game (targets, SAM sites, AI ships and planes).
    for (id, t) in ut {
        if vehicles.contains_key(id) {
            continue;
        }
        let Some(kind) = kind_from_unittags(t) else { continue };
        let country = t
            .get("tags")
            .and_then(|g| g.as_object())
            .and_then(|g| g.keys().find(|k| k.starts_with("country_")).cloned())
            .unwrap_or_default();
        let name = names(&names_tbl, &[format!("{id}_shop"), format!("{id}_0")], &mut interner, &langs);
        vehicles.insert(
            id.clone(),
            Vehicle {
                id: id.clone(),
                kind,
                class: String::new(),
                country,
                rank: 0,
                er: [0; 3],
                shop: false,
                ai_only: true,
                presets: vec![],
                ammo: vec![],
                name,
            },
        );
    }

    // Base missions.
    let mut bases = Vec::new();
    let mut skipped = Vec::new();
    let mut extra_units: Vec<(String, Kind)> = Vec::new();
    for (rel, kind) in BASE_MISSIONS {
        let path = format!("{TESTFLIGHT}{rel}");
        let doc = match json(src, &path) {
            Ok(d) => d,
            Err(e) => {
                skipped.push(e);
                continue;
            }
        };
        let tree = blk::from_blkx(&doc);
        match analyze_base(&tree, *kind) {
            Ok((player, level, spawn)) => {
                for (block, b) in tree.block("units").map(|u| u.child_blocks().collect::<Vec<_>>()).unwrap_or_default() {
                    let k = match block {
                        "tankModels" => Kind::Ground,
                        "ships" => Kind::Naval,
                        _ => continue,
                    };
                    if let Some(c) = b.str("unit_class") {
                        extra_units.push((c.to_string(), k));
                    }
                }
                let id = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".blkx").to_string();
                bases.push(BaseMission { id, path, kind: *kind, level, spawn, player, blk: tree.to_text() });
            }
            Err(e) => skipped.push(format!("{path}: {e}")),
        }
    }
    for (id, kind) in extra_units {
        vehicles.entry(id.clone()).or_insert_with(|| Vehicle {
            name: names(&names_tbl, &[format!("{id}_shop"), format!("{id}_0")], &mut interner, &langs),
            id,
            kind,
            class: String::new(),
            country: String::new(),
            rank: 0,
            er: [0; 3],
            shop: false,
            ai_only: true,
            presets: vec![],
            ammo: vec![],
        });
    }

    let mut level_ids: Vec<String> = bases.iter().map(|b| b.level.clone()).collect();
    level_ids.sort();
    level_ids.dedup();
    // Location names use the same language column order as units.csv in the datamine.
    let levels = level_ids
        .into_iter()
        .map(|id| {
            let name = names(&loc_tbl, &[format!("location/{id}")], &mut interner, &langs);
            Level { id, name }
        })
        .collect();

    let report = Report { vehicles: vehicles.len(), bases: bases.len(), skipped_bases: skipped };
    let db = Db {
        schema: SCHEMA,
        game_version: version,
        source: source_label.to_string(),
        langs: names_tbl.langs,
        strings: interner.strings,
        vehicles: vehicles.into_values().collect(),
        levels,
        bases,
    };
    Ok((db, report))
}

/// Returns (player unit name, level id, spawn type).
pub fn analyze_base(tree: &Block, kind: Kind) -> Result<(String, String, Spawn), String> {
    let ms = tree.block("mission_settings").ok_or("no mission_settings")?;
    let player = ms
        .block("player")
        .and_then(|p| p.str("wing"))
        .filter(|w| !w.is_empty())
        .ok_or("no player wing")?
        .to_string();
    let level = ms
        .block("mission")
        .and_then(|m| m.str("level"))
        .ok_or("no level")?
        .trim_start_matches("levels/")
        .trim_end_matches(".bin")
        .to_string();
    let units = tree.block("units").ok_or("no units")?;
    let (pblock, punit) = units
        .child_blocks()
        .find(|(_, u)| u.str("name") == Some(player.as_str()))
        .ok_or("player unit not found")?;
    let expected = kind.units_block();
    if pblock != expected {
        return Err(format!("player unit is in '{pblock}', expected '{expected}'"));
    }
    let ships: HashSet<&str> = units.blocks("ships").filter_map(|s| s.str("name")).collect();
    let mut spawn = match kind {
        Kind::Ground => Spawn::Ground,
        Kind::Naval => Spawn::Water,
        _ => Spawn::Ground,
    };
    if matches!(kind, Kind::Air | Kind::Heli) {
        let mut on_airfield = None;
        if let Some(t) = tree.block("triggers") {
            walk_actions(t, &mut |name, act| {
                if name == "spawnOnAirfield" && on_airfield.is_none() {
                    on_airfield = act.str("runwayName").map(str::to_string);
                }
            });
        }
        let y = punit.param("tm").and_then(Val::as_tm).map(|t| t[3][1]).unwrap_or(0.0);
        spawn = match on_airfield {
            Some(r) if ships.contains(r.as_str()) => Spawn::Carrier,
            Some(_) => Spawn::Runway,
            None if y > 250.0 => Spawn::Air,
            None => Spawn::Water,
        };
    }
    Ok((player, level, spawn))
}

/// Visit every action/else_action entry in a triggers tree.
pub fn walk_actions(b: &Block, f: &mut dyn FnMut(&str, &Block)) {
    for (name, child) in b.child_blocks() {
        if name == "actions" || name == "else_actions" {
            for (an, ab) in child.child_blocks() {
                f(an, ab);
            }
        } else if name != "conditions" && name != "events" && name != "props" {
            walk_actions(child, f);
        }
    }
}

/// Mutable variant: lets the callback edit actions and decide removal (return false to drop).
pub fn retain_actions(b: &mut Block, f: &mut dyn FnMut(&str, &mut Block) -> bool) {
    for (name, child) in b.items.iter_mut().filter_map(|(k, it)| match it {
        Item::B(b) => Some((k.clone(), b)),
        _ => None,
    }) {
        if name == "actions" || name == "else_actions" {
            child.items.retain_mut(|(an, it)| match it {
                Item::B(ab) => f(an, ab),
                Item::P(_) => true,
            });
        } else if name != "conditions" && name != "events" && name != "props" {
            retain_actions(child, f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_game_glyphs() {
        assert_eq!(clean_name("\u{2584}LVT(A)(1)"), "LVT(A)(1)");
        assert_eq!(clean_name("\u{2417}\tTiger\u{200b} II \u{f059}"), "Tiger II");
        assert_eq!(clean_name("„Bob“ №2"), "„Bob“ №2");
    }

    #[test]
    fn csv_quotes_and_escapes() {
        let rows = parse_csv("\"<ID|readonly|noverify>\";\"<English>\";\"<Polish>\"\n\"a_shop\";\"Tiger \"\"II\"\"\";\"Tygrys\"\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1][1], "Tiger \"II\"");
        let t = lang_table("\"<ID|readonly|noverify>\";\"<English>\";\"<Polish>\";\"<max_chars>\"\n\"a_shop\";\"A\";\"B\";\"\"\n");
        assert_eq!(t.langs, vec!["English", "Polish"]);
        assert_eq!(t.rows["a_shop"][1], "B");
    }
}
