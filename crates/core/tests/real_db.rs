//! Composes a mission on every base of the shipped database and checks the
//! output parses back. Skipped when `assets/wtd.db` is absent.

use wtd_core::blk;
use wtd_core::db::{Db, Kind};
use wtd_core::mission::{compose, AiSkill, Duel, SamSite, Setup};

fn load_file(name: &str) -> Db {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(name);
    let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    Db::from_bytes(&bytes).expect("db loads")
}

fn load() -> Option<Db> {
    Some(load_file("wtd-live.db"))
}

#[test]
fn dev_db_has_dev_vehicles() {
    let live = load_file("wtd-live.db");
    let dev = load_file("wtd-dev.db");
    assert!(dev.game_version.starts_with("2.62."), "{}", dev.game_version);
    assert!(live.vehicle("f_35a").is_none());
    assert!(dev.vehicle("f_35a").is_some_and(|v| v.shop));
    for base in &dev.bases {
        let kind = base.kind;
        let vehicle = dev.vehicles.iter().find(|v| v.kind == kind && v.shop).unwrap().id.clone();
        let s = Setup { kind, vehicle, base: base.id.clone(), ..Default::default() };
        let out = compose(&dev, &s).unwrap_or_else(|e| panic!("dev {}: {e}", base.id));
        blk::parse(&out.text).unwrap();
    }
}

fn pick(db: &Db, kind: Kind) -> String {
    db.vehicles.iter().find(|v| v.kind == kind && v.shop && !v.presets.is_empty() || v.kind == kind && kind == Kind::Naval && v.shop).unwrap().id.clone()
}

#[test]
fn every_base_composes() {
    let Some(db) = load() else { return };
    let tiger = db.vehicle("germ_pzkpfw_VI_ausf_b_tiger_IIh").expect("tiger in db");
    assert!(tiger.ammo.iter().any(|a| a.id == "88mm_ger_kwk43_APCR"));
    for base in &db.bases {
        let kind = base.kind;
        let mut s = Setup { kind, vehicle: pick(&db, kind), base: base.id.clone(), ..Default::default() };
        s.exp.immortal = true;
        s.exp.rearm_speed = Some(6.0);
        s.targets.war_mode = true;
        if matches!(kind, Kind::Air | Kind::Heli) {
            s.air_start = true;
            s.targets.spaa = Some("us_m42_duster".into());
            s.targets.spaa_count = 2;
        }
        let out = compose(&db, &s).unwrap_or_else(|e| panic!("{}: {e}", base.id));
        blk::parse(&out.text).unwrap_or_else(|e| panic!("{}: output does not parse: {e}", base.id));
        assert!(out.text.contains(&format!("unit_class:t=\"{}\"", s.vehicle)), "{}", base.id);
    }
}

#[test]
fn duel_and_sam_compose() {
    let Some(db) = load() else { return };
    let base = db.bases.iter().find(|b| b.id == "testflight_sinai_jet").expect("base");
    for site in SamSite::ALL {
        let s = Setup { kind: Kind::Air, vehicle: "mig-21_s".into(), base: base.id.clone(), sam: Some(site), air_start: true, ..Default::default() };
        let out = compose(&db, &s).unwrap();
        assert!(out.text.contains("wtd_sam_site"), "{site:?}: {:?}", out.warnings);
    }
    let s = Setup {
        kind: Kind::Air,
        vehicle: "mig-21_s".into(),
        base: base.id.clone(),
        duel: Some(Duel { enemy: "f-86a-5".into(), count: 128, skill: AiSkill::Ace, distance_km: 8.0, waves: true }),
        ..Default::default()
    };
    let out = compose(&db, &s).unwrap();
    assert_eq!(out.file_name, "wtd_air_duel.blk");
    assert!(out.text.contains("count:i=128"));
}

#[test]
#[ignore]
fn dump_samples() {
    let Some(db) = load() else { return };
    let mut s = Setup { kind: Kind::Ground, vehicle: "germ_pzkpfw_VI_ausf_b_tiger_IIh".into(), base: "testflight_ussr_tft".into(), ..Default::default() };
    s.ammo[0] = Some(("88mm_ger_kwk43_APCR".into(), 20));
    s.targets.ground = Some("us_m1_abrams".into());
    s.targets.ground_count = 4;
    s.exp.immortal = true;
    std::fs::write(std::env::temp_dir().join("wtd_sample_ground.blk"), compose(&db, &s).unwrap().text).unwrap();
    let s = Setup { kind: Kind::Air, vehicle: "mig-21_s".into(), preset: Some("mig_21_s_4x_r3s".into()), base: "testflight_sinai_jet".into(), air_start: true, sam: Some(SamSite::S300), ..Default::default() };
    std::fs::write(std::env::temp_dir().join("wtd_sample_air.blk"), compose(&db, &s).unwrap().text).unwrap();
}
