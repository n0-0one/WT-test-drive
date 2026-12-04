//! Turns a user `Setup` plus a Gaijin test drive base mission into a user mission.
//!
//! Every block written here copies the shape of blocks found in Gaijin's own
//! missions (`mis.vromfs.bin_u/gamedata/missions`); nothing is invented beyond
//! choosing values. The base mission keeps its own triggers (target respawn,
//! player respawn, airfields), and the setup's changes are applied on top.

use crate::blk::{self, Block, Item, Val};
use crate::datamine::retain_actions;
use crate::db::{BaseMission, Db, Kind, Spawn};
use serde::{Deserialize, Serialize};

pub const FILE_PREFIX: &str = "wtd_";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AiSkill {
    Rookie,
    #[default]
    Normal,
    Ace,
}

impl AiSkill {
    pub const ALL: [AiSkill; 3] = [AiSkill::Rookie, AiSkill::Normal, AiSkill::Ace];
    /// (`plane/ai_skill`, `props/skill`) as used in Gaijin missions.
    fn values(self) -> (&'static str, i32) {
        match self {
            AiSkill::Rookie => ("ROOKIE", 1),
            AiSkill::Normal => ("NORMAL", 4),
            AiSkill::Ace => ("ACE", 5),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SamSite {
    S300,
    S75,
    Hawk,
    Patriot,
}

impl SamSite {
    pub const ALL: [SamSite; 4] = [SamSite::S300, SamSite::S75, SamSite::Hawk, SamSite::Patriot];
    pub fn label(self) -> &'static str {
        match self {
            SamSite::S300 => "S-300PS",
            SamSite::S75 => "S-75",
            SamSite::Hawk => "MIM-23 Hawk",
            SamSite::Patriot => "MIM-104 Patriot",
        }
    }
    /// (units block, unit class, count). Unit classes are AI units from
    /// `aces.vromfs.bin_u/gamedata/units/tankmodels` and `.../units/radars`.
    /// Launcher/radar pairing follows the real systems; whether the game links
    /// them by proximity is not confirmed by any Gaijin mission.
    pub fn units(self) -> &'static [(&'static str, &'static str, u8)] {
        match self {
            SamSite::S300 => &[("tankModels", "ussr_ai_sam_radar_5n63s", 1), ("tankModels", "ussr_ai_sam_launcher_5p85se", 3)],
            SamSite::S75 => &[("radars", "unit_snr_75v", 1), ("tankModels", "ussr_ai_sam_launcher_s_75", 4)],
            SamSite::Hawk => &[
                ("tankModels", "us_ai_sam_radar_an_mpq_46", 1),
                ("tankModels", "us_ai_sam_radar_an_mpq_34_cwar", 1),
                ("tankModels", "us_ai_sam_launcher_m192", 3),
            ],
            SamSite::Patriot => &[("tankModels", "us_ai_sam_radar_an_mpq_53", 1), ("tankModels", "us_ai_sam_launcher_m901", 4)],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Targets {
    /// Replace the class of the base mission's ground targets (all of them).
    pub ground: Option<String>,
    /// Keep at most this many ground targets (Ground mode; 0 = keep all).
    pub ground_count: u8,
    /// Extra yaw applied to every ground target, degrees.
    pub ground_yaw: f32,
    /// Replace the class of the base mission's enemy aircraft.
    pub air: Option<String>,
    /// Replace the class of the base mission's enemy ships.
    pub naval: Option<String>,
    /// Add this many SPAA next to the enemy ground units (Air/Heli).
    pub spaa: Option<String>,
    pub spaa_count: u8,
    /// Add an air target group circling ahead of the player (Air/Heli/Ground).
    pub extra_air: Option<String>,
    pub extra_air_count: u8,
    /// Enemy ground/naval targets shoot back.
    pub war_mode: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Duel {
    pub enemy: String,
    pub count: u16,
    pub skill: AiSkill,
    pub distance_km: f32,
    /// Send a new wave when every enemy is down.
    pub waves: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Experimental {
    pub all_mods: bool,
    pub immortal: bool,
    /// `unitForceRearmSpeed/rearmSpeedK` (Gaijin missions use 0.01..100).
    pub rearm_speed: Option<f32>,
    pub aced_crew: bool,
    pub unlimited_ammo: bool,
    pub unlimited_fuel: bool,
    /// Keep the base mission's `type` (usually `testFlight`) instead of `singleMission`.
    pub keep_testflight_type: bool,
}

impl Default for Experimental {
    fn default() -> Self {
        Self {
            all_mods: true,
            immortal: false,
            rearm_speed: None,
            aced_crew: false,
            unlimited_ammo: false,
            unlimited_fuel: false,
            keep_testflight_type: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub kind: Kind,
    pub vehicle: String,
    /// Weapon preset id (`weapons`); `None` keeps the default.
    pub preset: Option<String>,
    /// Up to four ammo slots: (bullet modification id, count).
    pub ammo: [Option<(String, u16)>; 4],
    pub base: String,
    /// `mission/environment`: Day, Morning, Noon, Evening, Dusk, Night or an hour like `12`.
    pub environment: String,
    /// `mission/weather`: clear, good, hazy, thin_clouds, cloudy, cloudy_windy, poor, rain, thunder, blind.
    pub weather: String,
    /// Air/Heli: start in the air instead of the base's runway/carrier spawn.
    pub air_start: bool,
    /// Metres above the base spawn point.
    pub altitude: f32,
    pub targets: Targets,
    pub duel: Option<Duel>,
    pub sam: Option<SamSite>,
    pub exp: Experimental,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            kind: Kind::Ground,
            vehicle: String::new(),
            preset: None,
            ammo: Default::default(),
            base: String::new(),
            environment: "Day".into(),
            weather: "clear".into(),
            air_start: false,
            altitude: 1500.0,
            targets: Targets::default(),
            duel: None,
            sam: None,
            exp: Experimental::default(),
        }
    }
}

/// Values seen for `mission/environment` and `mission/weather` across Gaijin missions.
pub const ENVIRONMENTS: &[&str] = &["Day", "Morning", "Noon", "Evening", "Dusk", "Night"];
pub const WEATHERS: &[&str] = &["clear", "good", "hazy", "thin_clouds", "cloudy", "cloudy_windy", "poor", "rain", "thunder", "blind"];

#[derive(Debug, Clone)]
pub struct Composed {
    /// File name (without directory), always starting with `FILE_PREFIX`.
    pub file_name: String,
    pub text: String,
    pub warnings: Vec<String>,
}

impl Setup {
    pub fn file_name(&self) -> String {
        let mode = if self.duel.is_some() {
            "air_duel"
        } else if self.sam.is_some() {
            "sam_evasion"
        } else {
            match self.kind {
                Kind::Ground => "ground",
                Kind::Naval => "naval",
                Kind::Air => "air",
                Kind::Heli => "heli",
            }
        };
        format!("{FILE_PREFIX}{mode}.blk")
    }
}

fn base_allows(base: &BaseMission, kind: Kind) -> bool {
    match kind {
        Kind::Ground => base.kind == Kind::Ground,
        Kind::Naval => base.kind == Kind::Naval,
        // Helicopters can use runway/carrier/air bases too.
        Kind::Air | Kind::Heli => matches!(base.kind, Kind::Air | Kind::Heli),
    }
}

/// Bases usable for `kind`.
pub fn bases_for(db: &Db, kind: Kind) -> impl Iterator<Item = &BaseMission> {
    db.bases.iter().filter(move |b| base_allows(b, kind))
}

// ---- unit helpers -----------------------------------------------------------

fn army(u: &Block) -> Option<i64> {
    u.block("props").and_then(|p| p.param("army")).and_then(Val::as_i64)
}

fn unit_tm(u: &Block) -> Option<[[f32; 3]; 4]> {
    u.param("tm").and_then(Val::as_tm)
}

fn name_of(u: &Block) -> String {
    u.str("name").unwrap_or("").to_string()
}

fn units_mut(tree: &mut Block) -> &mut Block {
    tree.ensure_block("units")
}

/// A unit block in the shape Gaijin missions use for tankModels/ships/radars/armada.
fn new_unit(name: &str, class: &str, tm: [[f32; 3]; 4], props: Block) -> Block {
    Block::new()
        .t("name", name)
        .m("tm", tm)
        .t("unit_class", class)
        .i("objLayer", 1)
        .b("closed_waypoints", false)
        .b("isShipSpline", false)
        .r("shipTurnRadius", 100.0)
        .t("weapons", "")
        .t("bullets0", "")
        .t("bullets1", "")
        .t("bullets2", "")
        .t("bullets3", "")
        .i("bulletsCount0", 0)
        .i("bulletsCount1", 0)
        .i("bulletsCount2", 0)
        .i("bulletsCount3", 0)
        .r("crewSkillK", 0.0)
        .b("applyAllMods", false)
        .blk("props", props)
        .blk("way", Block::new())
}

fn ground_props(army: i32, attack: &str) -> Block {
    Block::new()
        .i("army", army)
        .i("count", 1)
        .t("formation_type", "rows")
        .i("formation_div", 3)
        .p2("formation_step", [2.5, 2.0])
        .p2("formation_noise", [0.1, 0.1])
        .t("uniqueName", "")
        .t("attack_type", attack)
}

/// Armada props as in `testflight_germany_tft/flight_target01`.
fn plane_props(army: i32, count: i32, skill: AiSkill, attack: &str) -> Block {
    let (ai_skill, sk) = skill.values();
    Block::new()
        .i("army", army)
        .i("count", count)
        .r("free_distance", 70.0)
        .r("floating_distance", 50.0)
        .r("minimum_distance_to_earth", 20.0)
        .r("altLimit", 6000.0)
        .t("attack_type", attack)
        .i("skill", sk)
        .b("isDelayed", false)
        .b("aiEnabled", true)
        .blk(
            "plane",
            Block::new()
                .t("wing_formation", "Diamond")
                .r("row_distances", 3.0)
                .r("col_distances", 3.0)
                .t("super_formation", "Diamond")
                .r("super_row_distances", 1.5)
                .r("super_col_distances", 1.5)
                .t("ai_skill", ai_skill)
                .t("task", "FLY_WAYPOINT"),
        )
}

fn waypoint(name: &str, pos: [f32; 3], speed: f32) -> (String, Block) {
    (
        name.to_string(),
        Block::new()
            .t("type", "normal")
            .m("tm", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], pos])
            .blk("props", Block::new().r("speed", speed).t("moveType", "MOVETO_STRAIGHT")),
    )
}

fn area_point(tm: [[f32; 3]; 4]) -> Block {
    Block::new().t("type", "Point").m("tm", tm).i("objLayer", 0).blk("props", Block::new())
}

/// Trigger in the shape every Gaijin mission uses.
fn trigger(periodic: Option<f32>, conditions: Block, actions: Block) -> Block {
    let events = match periodic {
        Some(t) => Block::new().blk("periodicEvent", Block::new().r("time", t)),
        None => Block::new().blk("initMission", Block::new()),
    };
    Block::new()
        .b("is_enabled", true)
        .t("comments", "")
        .blk(
            "props",
            Block::new()
                .t("actionsType", "PERFORM_ONE_BY_ONE")
                .t("conditionsType", "ALL")
                .b("enableAfterComplete", periodic.is_some()),
        )
        .blk("events", events)
        .blk("conditions", conditions)
        .blk("actions", actions)
        .blk("else_actions", Block::new())
}

fn unit_respawn(object: &str, target: &str) -> Block {
    Block::new().r("delay", 1.0).p3("offset", [0.0, 0.0, 0.0]).t("object", object).t("target", target)
}

fn players_killed() -> Block {
    Block::new().blk("playersWhenStatus", Block::new().t("players", "isKilled").t("check_players", "any"))
}

fn add_trigger(tree: &mut Block, name: &str, t: Block) {
    let triggers = tree.ensure_block("triggers");
    if triggers.param("isCategory").is_none() {
        triggers.items.insert(0, ("isCategory".into(), Item::P(Val::Bool(true))));
        triggers.items.insert(1, ("is_enabled".into(), Item::P(Val::Bool(true))));
    }
    triggers.push_block(name, t);
}

fn add_area(tree: &mut Block, name: &str, area: Block) {
    tree.ensure_block("areas").push_block(name, area);
}

/// Collect (units block name, unit name, tm, class) of every unit matching `pred`.
fn find_units(tree: &Block, pred: impl Fn(&str, &Block) -> bool) -> Vec<(String, String, [[f32; 3]; 4], String)> {
    let mut out = Vec::new();
    if let Some(units) = tree.block("units") {
        for (bn, u) in units.child_blocks() {
            if pred(bn, u) {
                if let Some(tm) = unit_tm(u) {
                    out.push((bn.to_string(), name_of(u), tm, u.str("unit_class").unwrap_or("").to_string()));
                }
            }
        }
    }
    out
}

fn for_units(tree: &mut Block, mut f: impl FnMut(&str, &mut Block)) {
    if let Some(units) = tree.block_mut("units") {
        for (bn, u) in units.child_blocks_mut() {
            f(bn, u);
        }
    }
}

fn dist2d(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Point `d` metres along the transform's forward (first row) on the ground plane.
fn ahead(tm: &[[f32; 3]; 4], d: f32, up: f32) -> [f32; 3] {
    let f = tm[0];
    let len = (f[0] * f[0] + f[2] * f[2]).sqrt().max(1e-3);
    [tm[3][0] + f[0] / len * d, tm[3][1] + up, tm[3][2] + f[2] / len * d]
}

// ---- composition ------------------------------------------------------------

pub fn compose(db: &Db, s: &Setup) -> Result<Composed, String> {
    let base = db.base(&s.base).ok_or_else(|| format!("map/base '{}' is not in the database", s.base))?;
    if !base_allows(base, s.kind) {
        return Err(format!("base '{}' is a {:?} mission, not usable for {:?}", base.id, base.kind, s.kind));
    }
    let veh = db.vehicle(&s.vehicle).ok_or_else(|| format!("vehicle '{}' is not in the database", s.vehicle))?;
    if veh.kind != s.kind {
        return Err(format!("'{}' is a {:?} unit, not {:?}", veh.id, veh.kind, s.kind));
    }
    if let Some(p) = &s.preset {
        if !veh.presets.iter().any(|x| &x.id == p) {
            return Err(format!("preset '{p}' does not belong to '{}'", veh.id));
        }
    }
    for (id, n) in s.ammo.iter().flatten() {
        if !veh.ammo.iter().any(|a| &a.id == id) {
            return Err(format!("ammo '{id}' does not belong to '{}'", veh.id));
        }
        if *n == 0 {
            return Err(format!("ammo '{id}' has a count of 0"));
        }
    }
    let check_target = |id: &Option<String>, kinds: &[Kind]| -> Result<(), String> {
        if let Some(id) = id {
            let v = db.vehicle(id).ok_or_else(|| format!("target '{id}' is not in the database"))?;
            if !kinds.contains(&v.kind) {
                return Err(format!("target '{id}' is a {:?} unit", v.kind));
            }
        }
        Ok(())
    };
    check_target(&s.targets.ground, &[Kind::Ground])?;
    check_target(&s.targets.spaa, &[Kind::Ground])?;
    check_target(&s.targets.naval, &[Kind::Naval])?;
    check_target(&s.targets.air, &[Kind::Air, Kind::Heli])?;
    check_target(&s.targets.extra_air, &[Kind::Air, Kind::Heli])?;
    if let Some(d) = &s.duel {
        check_target(&Some(d.enemy.clone()), &[Kind::Air, Kind::Heli])?;
        if !(1..=128).contains(&d.count) {
            return Err("air duel enemy count must be 1..128".into());
        }
        if !matches!(s.kind, Kind::Air | Kind::Heli) {
            return Err("air duel needs a plane or helicopter".into());
        }
    }
    if s.sam.is_some() && !matches!(s.kind, Kind::Air | Kind::Heli) {
        return Err("SAM evasion needs a plane or helicopter".into());
    }
    if !ENVIRONMENTS.contains(&s.environment.as_str()) && !s.environment.parse::<f32>().is_ok_and(|h| (0.0..24.0).contains(&h)) {
        return Err(format!("environment '{}' is not a known value", s.environment));
    }
    if !WEATHERS.contains(&s.weather.as_str()) {
        return Err(format!("weather '{}' is not a known value", s.weather));
    }

    let mut tree = blk::parse(&base.blk).map_err(|e| format!("base '{}': {e}", base.id))?;
    let mut warnings = Vec::new();
    let player = base.player.clone();

    // -- mission settings
    {
        let ms = tree.ensure_block("mission_settings");
        let m = ms.ensure_block("mission");
        if !s.exp.keep_testflight_type {
            m.set("type", Val::Str("singleMission".into()));
        }
        m.set("environment", Val::Str(s.environment.clone()));
        m.set("weather", Val::Str(s.weather.clone()));
        m.set("locName", Val::Str(format!("WT Test Drive: {}", s.file_name().trim_start_matches(FILE_PREFIX).trim_end_matches(".blk"))));
        if s.exp.unlimited_ammo {
            m.set("isLimitedAmmo", Val::Bool(false));
        }
        if s.exp.unlimited_fuel {
            m.set("isLimitedFuel", Val::Bool(false));
        }
    }

    // -- player unit
    let mut player_tm = None;
    for_units(&mut tree, |_, u| {
        if u.str("name") != Some(player.as_str()) {
            return;
        }
        u.set("unit_class", Val::Str(veh.id.clone()));
        u.set("weapons", Val::Str(s.preset.clone().unwrap_or_default()));
        if s.ammo.iter().any(Option::is_some) {
            for (i, slot) in s.ammo.iter().enumerate() {
                let (id, n) = slot.clone().unwrap_or_default();
                u.set(&format!("bullets{i}"), Val::Str(id));
                u.set(&format!("bulletsCount{i}"), Val::Int(n as i32));
            }
        }
        u.set("applyAllMods", Val::Bool(s.exp.all_mods));
        if s.exp.aced_crew {
            u.set("crewSkillK", Val::Real(1.0));
        }
        player_tm = unit_tm(u);
    });
    let mut player_tm = player_tm.ok_or_else(|| format!("player unit '{player}' missing in base '{}'", base.id))?;

    // -- air start (also forced by duel)
    let air_start = matches!(s.kind, Kind::Air | Kind::Heli) && (s.air_start || s.duel.is_some() || base.spawn == Spawn::Air);
    if air_start && base.spawn != Spawn::Air {
        let alt = s.altitude.clamp(100.0, 15000.0);
        player_tm[3][1] += alt;
        let new_tm = player_tm;
        for_units(&mut tree, |_, u| {
            if u.str("name") == Some(player.as_str()) {
                u.set("tm", Val::Tm(new_tm));
            }
        });
        if let Some(t) = tree.block_mut("triggers") {
            retain_actions(t, &mut |name, _| name != "spawnOnAirfield");
        }
        add_area(&mut tree, "wtd_air_spawn", area_point(new_tm));
        add_trigger(
            &mut tree,
            "wtd_respawn_in_air",
            trigger(
                Some(1.0),
                players_killed(),
                Block::new().blk("wait", Block::new().r("time", 3.0)).blk("unitRespawn", unit_respawn(&player, "wtd_air_spawn")),
            ),
        );
    }

    // -- targets that already exist in the base
    let enemy_ground: Vec<_> = find_units(&tree, |bn, u| bn == "tankModels" && army(u) == Some(2));
    if s.kind == Kind::Ground && s.targets.ground_count > 0 && (s.targets.ground_count as usize) < enemy_ground.len() {
        let mut names: Vec<String> = enemy_ground.iter().map(|e| e.1.clone()).collect();
        names.sort();
        let drop: Vec<String> = names.split_off(s.targets.ground_count as usize);
        let units = units_mut(&mut tree);
        units.items.retain(|(bn, it)| !(bn == "tankModels" && matches!(it, Item::B(u) if drop.iter().any(|d| u.str("name") == Some(d)))));
        // keep squads consistent
        for (_, u) in units.child_blocks_mut() {
            if let Some(p) = u.block_mut("props") {
                p.items.retain(|(k, it)| !(k == "squad_members" && matches!(it, Item::P(Val::Str(n)) if drop.contains(n))));
            }
        }
    }
    for_units(&mut tree, |bn, u| {
        if army(u) != Some(2) {
            return;
        }
        match bn {
            "tankModels" => {
                if let Some(c) = &s.targets.ground {
                    u.set("unit_class", Val::Str(c.clone()));
                }
                if s.targets.ground_yaw != 0.0 {
                    if let Some(tm) = unit_tm(u) {
                        u.set("tm", Val::Tm(blk::tm_rotate_yaw(&tm, s.targets.ground_yaw)));
                    }
                }
            }
            "ships" => {
                if let Some(c) = &s.targets.naval {
                    u.set("unit_class", Val::Str(c.clone()));
                }
            }
            "armada" => {
                if let Some(c) = &s.targets.air {
                    u.set("unit_class", Val::Str(c.clone()));
                }
            }
            _ => {}
        }
    });
    if s.targets.ground.is_some() && enemy_ground.is_empty() {
        warnings.push("this map has no enemy ground units to replace".into());
    }
    if s.targets.naval.is_some() && find_units(&tree, |bn, u| bn == "ships" && army(u) == Some(2)).is_empty() {
        warnings.push("this map has no enemy ships to replace".into());
    }

    let mut setup_actions = Block::new();

    // -- war mode: base targets shoot back
    if s.targets.war_mode {
        for (_, name, _, _) in find_units(&tree, |bn, u| matches!(bn, "tankModels" | "ships" | "structures" | "air_defence") && army(u) == Some(2)) {
            setup_actions.push_block(
                "unitSetProperties",
                Block::new().t("object", &name).t("attack_type", "fire_at_will").b("cannotShoot", false),
            );
        }
    }

    // -- extra SPAA next to enemy ground units
    if let (Some(class), true) = (&s.targets.spaa, s.targets.spaa_count > 0) {
        let anchors = find_units(&tree, |bn, u| bn == "tankModels" && army(u) == Some(2));
        if anchors.is_empty() {
            warnings.push("no enemy ground positions on this map; SPAA not placed".into());
        } else {
            let units = units_mut(&mut tree);
            for i in 0..s.targets.spaa_count.min(16) as usize {
                let a = &anchors[i % anchors.len()];
                let mut tm = a.2;
                let side = 20.0 + 15.0 * (i / anchors.len()) as f32;
                // offset along the anchor's right vector (third row), same ground height
                tm[3] = [tm[3][0] + tm[2][0] * side, tm[3][1], tm[3][2] + tm[2][2] * side];
                let attack = if s.targets.war_mode { "fire_at_will" } else { "dont_aim" };
                units.push_block("tankModels", new_unit(&format!("wtd_spaa_{:02}", i + 1), class, tm, ground_props(2, attack)));
            }
        }
    }

    // -- extra circling air targets
    if let (Some(class), true) = (&s.targets.extra_air, s.targets.extra_air_count > 0) {
        let count = s.targets.extra_air_count.min(32) as i32;
        let alt = if s.kind == Kind::Ground { 400.0 } else { 800.0 };
        let center = ahead(&player_tm, 3000.0, if air_start { 0.0 } else { alt });
        let r = 1500.0;
        let pts = [
            [center[0] + r, center[1], center[2]],
            [center[0], center[1], center[2] + r],
            [center[0] - r, center[1], center[2]],
            [center[0], center[1], center[2] - r],
        ];
        let mut way = Block::new();
        for (i, p) in pts.iter().enumerate() {
            let (n, b) = waypoint(&format!("wtd_air_targets_wp_{:02}", i + 1), *p, 300.0);
            way.push_block(&n, b);
        }
        let attack = if s.targets.war_mode { "fire_at_will" } else { "dont_aim" };
        let mut u = new_unit("wtd_air_targets", class, blk::tm_yaw(pts[0], 90.0), plane_props(2, count, AiSkill::Normal, attack));
        u.set("closed_waypoints", Val::Bool(true));
        u.remove_all("way");
        u.push_block("way", way);
        units_mut(&mut tree).push_block("armada", u);
    }

    // -- air duel
    if let Some(d) = &s.duel {
        let dist = (d.distance_km.clamp(0.5, 50.0)) * 1000.0;
        let pos = ahead(&player_tm, dist, 0.0);
        let yaw = blk::tm_heading(&player_tm) + 180.0;
        let props = plane_props(2, d.count as i32, d.skill, "fire_at_will");
        let mut u = new_unit("wtd_duel_enemies", &d.enemy, blk::tm_yaw(pos, yaw), props);
        u.set("applyAllMods", Val::Bool(true));
        units_mut(&mut tree).push_block("armada", u);
        add_area(&mut tree, "wtd_duel_spawn", area_point(blk::tm_yaw(pos, yaw)));
        setup_actions.push_block(
            "unitAttackTarget",
            Block::new().b("playerAttracted", false).t("object", "wtd_duel_enemies").t("target", &player).b("fireRandom", true),
        );
        if d.waves {
            add_trigger(
                &mut tree,
                "wtd_duel_next_wave",
                trigger(
                    Some(2.0),
                    Block::new().blk(
                        "unitWhenCountMatches",
                        Block::new()
                            .t("object_type", "isAlive")
                            .i("object_marking", 0)
                            .t("func", "less")
                            .i("value", 1)
                            .t("object_var_name", "")
                            .t("object_var_comp_op", "equal")
                            .t("object", "wtd_duel_enemies"),
                    ),
                    Block::new()
                        .blk("wait", Block::new().r("time", 5.0))
                        .blk("unitRespawn", unit_respawn("wtd_duel_enemies", "wtd_duel_spawn"))
                        .blk(
                            "unitAttackTarget",
                            Block::new().b("playerAttracted", false).t("object", "wtd_duel_enemies").t("target", &player).b("fireRandom", true),
                        ),
                ),
            );
        }
    }

    // -- SAM site
    if let Some(site) = s.sam {
        let anchors = find_units(&tree, |bn, u| matches!(bn, "tankModels" | "structures" | "air_defence") && army(u) == Some(2));
        let ppos = player_tm[3];
        let anchor = anchors
            .iter()
            .filter(|a| (4000.0..60000.0).contains(&dist2d(a.2[3], ppos)))
            .min_by(|a, b| dist2d(a.2[3], ppos).total_cmp(&dist2d(b.2[3], ppos)))
            .or_else(|| anchors.first());
        match anchor {
            None => warnings.push("no enemy ground positions on this map; SAM site not placed".into()),
            Some(a) => {
                let base_tm = blk::tm_yaw(a.2[3], blk::tm_heading(&player_tm) + 180.0);
                let mut members = Vec::new();
                let units = units_mut(&mut tree);
                let mut n = 0usize;
                for (block, class, count) in site.units() {
                    for _ in 0..*count {
                        n += 1;
                        let ang = (n as f32) * 2.0 * std::f32::consts::PI / 6.0;
                        let r = if n == 1 { 0.0 } else { 45.0 };
                        let mut tm = base_tm;
                        tm[3] = [tm[3][0] + r * ang.cos(), tm[3][1], tm[3][2] + r * ang.sin()];
                        let name = format!("wtd_sam_{n:02}");
                        units.push_block(block, new_unit(&name, class, tm, ground_props(2, "fire_at_will")));
                        members.push(name);
                    }
                }
                let mut props = Block::new();
                for m in &members {
                    props.push("squad_members", Val::Str(m.clone()));
                }
                props.push("object_marking", Val::Int(0));
                units.push_block("squad", Block::new().t("name", "wtd_sam_site").m("tm", base_tm).blk("props", props));
                warnings.push(format!(
                    "{} site placed {:.1} km from the spawn; launcher/radar linking is unverified in game",
                    site.label(),
                    dist2d(a.2[3], ppos) / 1000.0
                ));
            }
        }
    }

    // -- experimental player properties, re-applied every second so they survive respawns
    let mut periodic = Block::new();
    if s.exp.immortal {
        periodic.push_block("unitSetProperties", Block::new().t("object", &player).b("isImmortal", true));
    }
    if let Some(k) = s.exp.rearm_speed {
        periodic.push_block("unitForceRearmSpeed", Block::new().r("rearmSpeedK", k.clamp(0.01, 100.0)).t("target", &player));
    }
    if !periodic.items.is_empty() {
        add_trigger(&mut tree, "wtd_player_props", trigger(Some(1.0), Block::new(), periodic));
    }
    if !setup_actions.items.is_empty() {
        add_trigger(&mut tree, "wtd_setup", trigger(None, Block::new(), setup_actions));
    }

    let text = format!(
        "// Generated by WT Test Drive from Gaijin base mission {} ({}), datamine {}.\n{}",
        base.id,
        base.path,
        db.game_version,
        tree.to_text()
    );
    Ok(Composed { file_name: s.file_name(), text, warnings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Ammo, Preset, Vehicle, SCHEMA};

    fn veh(id: &str, kind: Kind) -> Vehicle {
        Vehicle {
            id: id.into(),
            kind,
            class: String::new(),
            country: String::new(),
            rank: 1,
            er: [0; 3],
            shop: true,
            ai_only: false,
            presets: vec![Preset { id: format!("{id}_default"), weapons: vec![] }],
            ammo: vec![Ammo { id: format!("{id}_HE"), max: 40 }],
            name: vec![],
        }
    }

    const GROUND_BASE: &str = r#"
mission_settings{
  player{
    army:i=1
    wing:t="t1_player01"
  }
  mission{
    level:t="levels/firing_range.bin"
    type:t="testFlight"
    environment:t="12"
    weather:t="clear"
  }
}
triggers{
  isCategory:b=yes
  is_enabled:b=yes
}
units{
  tankModels{
    name:t="t1_player01"
    tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [100, 20, 100]]
    unit_class:t="ussr_t_80bvm"
    weapons:t=""
    bullets0:t=""
    bulletsCount0:i=10
    applyAllMods:b=no
    props{
      army:i=1
    }
  }
  tankModels{
    name:t="target_tank01"
    tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [500, 20, 100]]
    unit_class:t="ussr_t_26_1940"
    props{
      army:i=2
    }
  }
  tankModels{
    name:t="target_tank02"
    tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [600, 20, 100]]
    unit_class:t="ussr_t_34_1941"
    props{
      army:i=2
    }
  }
  squad{
    name:t="target_tanks_squad"
    tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [0, 0, 0]]
    props{
      squad_members:t="target_tank01"
      squad_members:t="target_tank02"
    }
  }
}
areas{}
"#;

    fn test_db() -> Db {
        Db {
            schema: SCHEMA,
            game_version: "test".into(),
            vehicles: vec![veh("germ_tiger", Kind::Ground), veh("us_m42", Kind::Ground), veh("bf_109", Kind::Air)],
            bases: vec![BaseMission {
                id: "g".into(),
                path: "p".into(),
                kind: Kind::Ground,
                level: "firing_range".into(),
                spawn: Spawn::Ground,
                player: "t1_player01".into(),
                blk: GROUND_BASE.into(),
            }],
            ..Default::default()
        }
    }

    #[test]
    fn ground_mission_is_patched() {
        let db = test_db();
        let mut s = Setup { vehicle: "germ_tiger".into(), base: "g".into(), ..Default::default() };
        s.ammo[0] = Some(("germ_tiger_HE".into(), 20));
        s.targets.ground = Some("us_m42".into());
        s.targets.ground_count = 1;
        s.targets.ground_yaw = 90.0;
        s.exp.immortal = true;
        let out = compose(&db, &s).unwrap();
        assert_eq!(out.file_name, "wtd_ground.blk");
        let body = out.text.split_once('\n').unwrap().1;
        let tree = blk::parse(body).unwrap();
        let units = tree.block("units").unwrap();
        let tanks: Vec<_> = units.blocks("tankModels").collect();
        assert_eq!(tanks.len(), 2, "one target removed");
        assert_eq!(tanks[0].str("unit_class"), Some("germ_tiger"));
        assert_eq!(tanks[0].str("bullets0"), Some("germ_tiger_HE"));
        assert_eq!(tanks[0].param("bulletsCount0"), Some(&Val::Int(20)));
        assert_eq!(tanks[1].str("unit_class"), Some("us_m42"));
        let tm = tanks[1].param("tm").and_then(Val::as_tm).unwrap();
        assert!((blk::tm_heading(&tm) - 90.0).abs() < 0.01);
        let squad = units.block("squad").unwrap().block("props").unwrap();
        assert_eq!(squad.params("squad_members").count(), 1);
        let m = tree.block("mission_settings").unwrap().block("mission").unwrap();
        assert_eq!(m.str("type"), Some("singleMission"));
        assert!(tree.block("triggers").unwrap().block("wtd_player_props").is_some());
    }

    #[test]
    fn rejects_foreign_ammo_and_kind() {
        let db = test_db();
        let mut s = Setup { vehicle: "germ_tiger".into(), base: "g".into(), ..Default::default() };
        s.ammo[0] = Some(("us_m42_HE".into(), 5));
        assert!(compose(&db, &s).is_err());
        let s2 = Setup { vehicle: "bf_109".into(), base: "g".into(), ..Default::default() };
        assert!(compose(&db, &s2).is_err());
    }
}
