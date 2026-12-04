//! The window: mode tabs, setup cards, summary/apply panel and settings.

use crate::i18n::{tr, trf, LANGS};
use crate::net::{self, Release};
use crate::paths;
use crate::store::{self, State, DB_CACHE};
use crate::theme::{self, Background};
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;
use std::sync::mpsc;
use wtd_core::db::{Db, Kind, Spawn, Vehicle};
use wtd_core::mission::{bases_for, AiSkill, Duel, SamSite, Setup, ENVIRONMENTS, WEATHERS};
use wtd_core::share;

pub static BUILTIN_DB: &[u8] = include_bytes!("../../../assets/wtd.db");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Ground,
    Naval,
    Air,
    Heli,
    Duel,
    Sam,
}

impl Mode {
    pub const ALL: [Mode; 6] = [Mode::Ground, Mode::Naval, Mode::Air, Mode::Heli, Mode::Duel, Mode::Sam];
    fn key(self) -> &'static str {
        match self {
            Mode::Ground => "ground",
            Mode::Naval => "naval",
            Mode::Air => "air",
            Mode::Heli => "heli",
            Mode::Duel => "duel",
            Mode::Sam => "sam",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Mode::Ground => "mode_ground",
            Mode::Naval => "mode_naval",
            Mode::Air => "mode_air",
            Mode::Heli => "mode_heli",
            Mode::Duel => "mode_duel",
            Mode::Sam => "mode_sam",
        }
    }
    fn kinds(self) -> &'static [Kind] {
        match self {
            Mode::Ground => &[Kind::Ground],
            Mode::Naval => &[Kind::Naval],
            Mode::Air => &[Kind::Air],
            Mode::Heli => &[Kind::Heli],
            Mode::Duel | Mode::Sam => &[Kind::Air, Kind::Heli],
        }
    }
    fn base_kind(self) -> Kind {
        self.kinds()[0]
    }
}

enum Job {
    Data(Result<Db, String>),
    Release(Result<Release, String>),
    Install(Result<(), String>),
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Ok,
    Info,
    Warn,
    Err,
}

#[derive(Clone, PartialEq, Default)]
struct FilterKey {
    mode: Option<u8>,
    search: String,
    country: Option<String>,
    rank: Option<u8>,
    hidden: bool,
    lang: usize,
    db_version: String,
}

pub struct WtdApp {
    data_dir: PathBuf,
    db: Db,
    st: State,
    mode: Mode,
    search: String,
    country: Option<String>,
    rank: Option<u8>,
    show_hidden: bool,
    filtered: Vec<usize>,
    filter_key: FilterKey,
    countries: Vec<String>,
    settings_open: bool,
    confirm_uninstall: bool,
    preset_name: String,
    import_code: String,
    messages: Vec<(Level, String)>,
    bg: Option<Background>,
    fonts_loaded: Vec<crate::i18n::Script>,
    job: Option<mpsc::Receiver<Job>>,
    release: Option<Release>,
    style_applied: Option<usize>,
}

fn load_db(data_dir: &std::path::Path) -> (Db, Option<String>) {
    let builtin = Db::from_bytes(BUILTIN_DB).expect("built-in database is valid");
    match std::fs::read(data_dir.join(DB_CACHE)) {
        Ok(bytes) => match Db::from_bytes(&bytes) {
            Ok(db) if !db.bases.is_empty() => (db, None),
            Ok(_) => (builtin, Some("cached vehicle data has no base missions; using built-in data".into())),
            Err(e) => (builtin, Some(format!("cached vehicle data ignored: {e}"))),
        },
        Err(_) => (builtin, None),
    }
}

fn country_code(c: &str) -> &str {
    match c {
        "country_usa" => "USA",
        "country_germany" => "GER",
        "country_ussr" => "USSR",
        "country_britain" => "GB",
        "country_japan" => "JPN",
        "country_china" => "CHN",
        "country_italy" => "ITA",
        "country_france" => "FRA",
        "country_sweden" => "SWE",
        "country_israel" => "ISR",
        "" => "—",
        other => other.trim_start_matches("country_"),
    }
}

/// Research tree order of nations in the game.
fn country_order(c: &str) -> usize {
    ["country_usa", "country_germany", "country_ussr", "country_britain", "country_japan", "country_china", "country_italy", "country_france", "country_sweden", "country_israel"]
        .iter()
        .position(|x| *x == c)
        .unwrap_or(99)
}

fn pretty(id: &str) -> String {
    id.replace('_', " ")
}

fn preset_label(v: &Vehicle, preset: &str) -> String {
    let short = preset.strip_prefix(&format!("{}_", v.id.replace('-', "_"))).or_else(|| preset.strip_prefix(&format!("{}_", v.id))).unwrap_or(preset);
    pretty(short)
}

fn weapons_summary(v: &Vehicle, preset: &str) -> String {
    let Some(p) = v.presets.iter().find(|p| p.id == preset) else { return String::new() };
    p.weapons
        .iter()
        .map(|(w, n)| {
            let w = ["rocketguns_", "containers_", "weapons_", "bombguns_", "torpedoes_", "cannons_", "gunner_"]
                .iter()
                .fold(w.as_str(), |acc, pre| acc.strip_prefix(pre).unwrap_or(acc));
            format!("{n}× {}", pretty(w))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn spawn_key(s: Spawn) -> &'static str {
    match s {
        Spawn::Ground => "spawn_ground",
        Spawn::Water => "spawn_water",
        Spawn::Runway => "spawn_runway",
        Spawn::Carrier => "spawn_carrier",
        Spawn::Air => "spawn_in_air",
    }
}

fn base_label(db: &Db, base_id: &str, lang: usize, col: usize) -> String {
    let Some(b) = db.base(base_id) else { return base_id.to_string() };
    let variant = b
        .id
        .trim_start_matches("testflight_")
        .trim_end_matches("_tft")
        .trim_end_matches("_tfs")
        .replace('_', " ");
    format!("{} — {} ({})", db.level_name(&b.level, col), variant, tr(lang, spawn_key(b.spawn)))
}

fn card<R>(ui: &mut egui::Ui, style: usize, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::group(ui.style())
        .fill(theme::card_fill(style))
        .stroke(egui::Stroke::NONE)
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(16.0).strong().color(theme::accent(style)));
            ui.add_space(4.0);
            add(ui)
        })
        .inner
}

/// Combo with a search box over units of `kinds`. `none_label` is the "keep / none" choice.
fn unit_picker(ui: &mut egui::Ui, id: &str, db: &Db, col: usize, kinds: &[Kind], value: &mut Option<String>, none_label: &str, lang: usize) {
    let current = value.as_deref().and_then(|v| db.vehicle(v)).map(|v| db.vehicle_name(v, col).to_string()).unwrap_or_else(|| none_label.to_string());
    let search_id = egui::Id::unique(("picker_search", id));
    egui::ComboBox::from_id_salt(id).width(320.0).selected_text(current).height(360.0).show_ui(ui, |ui| {
        let mut q: String = ui.data_mut(|d| d.get_temp::<String>(search_id).unwrap_or_default());
        ui.add(egui::TextEdit::singleline(&mut q).hint_text(tr(lang, "search")).desired_width(300.0));
        ui.data_mut(|d| d.insert_temp(search_id, q.clone()));
        if ui.selectable_label(value.is_none(), none_label).clicked() {
            *value = None;
        }
        let ql = q.to_lowercase();
        let mut shown = 0;
        for v in db.vehicles.iter().filter(|v| kinds.contains(&v.kind)) {
            let name = db.vehicle_name(v, col);
            if !ql.is_empty() && !name.to_lowercase().contains(&ql) && !v.id.to_lowercase().contains(&ql) {
                continue;
            }
            shown += 1;
            if shown > 400 {
                ui.weak("…");
                break;
            }
            let label = format!("{name}   [{}{}]", country_code(&v.country), if v.ai_only { " · AI" } else { "" });
            if ui.selectable_label(value.as_deref() == Some(v.id.as_str()), label).clicked() {
                *value = Some(v.id.clone());
            }
        }
    });
}

impl WtdApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let data_dir = paths::data_dir();
        let _ = std::fs::create_dir_all(&data_dir);
        net::cleanup_old_exe();
        let mut st = State::load(&data_dir);
        let (db, db_note) = load_db(&data_dir);
        let mut messages = Vec::new();
        if let Some(n) = db_note {
            messages.push((Level::Warn, n));
        }
        if st.wt_dir.as_ref().is_none_or(|p| !paths::is_wt_dir(p)) {
            if let Some(found) = paths::detect_wt().into_iter().next() {
                st.wt_dir = Some(found);
            }
        }
        let mut countries: Vec<String> = db.vehicles.iter().filter(|v| !v.country.is_empty() && v.shop).map(|v| v.country.clone()).collect();
        countries.sort_by_key(|c| (country_order(c), c.clone()));
        countries.dedup();
        let mut app = WtdApp {
            data_dir,
            db,
            st,
            mode: Mode::Ground,
            search: String::new(),
            country: None,
            rank: None,
            show_hidden: false,
            filtered: Vec::new(),
            filter_key: FilterKey::default(),
            countries,
            settings_open: false,
            confirm_uninstall: false,
            preset_name: String::new(),
            import_code: String::new(),
            messages,
            bg: None,
            fonts_loaded: Vec::new(),
            job: None,
            release: None,
            style_applied: None,
        };
        if let Some(p) = app.st.background.clone() {
            match theme::load_background(&cc.egui_ctx, &p) {
                Ok(b) => app.bg = Some(b),
                Err(e) => app.msg(Level::Warn, e),
            }
        }
        app.ensure_lang_font(&cc.egui_ctx);
        app
    }

    fn lang(&self) -> usize {
        self.st.lang.min(LANGS.len() - 1)
    }

    /// Datamine language column for vehicle names.
    fn col(&self) -> usize {
        self.db.lang_index(LANGS[self.lang()].2).unwrap_or(0)
    }

    fn msg(&mut self, level: Level, text: impl Into<String>) {
        self.messages.push((level, text.into()));
        if self.messages.len() > 8 {
            self.messages.remove(0);
        }
    }

    fn save_state(&mut self) {
        if let Err(e) = self.st.save(&self.data_dir) {
            self.msg(Level::Err, e);
        }
    }

    fn ensure_lang_font(&mut self, ctx: &egui::Context) {
        let script = LANGS[self.lang()].3;
        if !theme::ensure_font(ctx, script, &mut self.fonts_loaded) {
            self.msg(Level::Warn, "No system font found for this language; text may show as boxes.");
        }
    }

    /// The setup of the current mode, created with sensible defaults on first use.
    fn setup_entry<'a>(st: &'a mut State, db: &Db, mode: Mode) -> &'a mut Setup {
        let s = st.setups.entry(mode.key().to_string()).or_insert_with(|| {
            let mut s = Setup { kind: mode.base_kind(), ..Default::default() };
            if let Some(b) = bases_for(db, s.kind).next() {
                s.base = b.id.clone();
            }
            s
        });
        match mode {
            Mode::Duel => {
                if s.duel.is_none() {
                    let enemy = db.vehicle("f-86a-5").or_else(|| db.vehicles.iter().find(|v| v.kind == Kind::Air && v.shop)).map(|v| v.id.clone()).unwrap_or_default();
                    s.duel = Some(Duel { enemy, count: 4, skill: AiSkill::Normal, distance_km: 6.0, waves: true });
                }
                s.sam = None;
            }
            Mode::Sam => {
                if s.sam.is_none() {
                    s.sam = Some(SamSite::S300);
                }
                s.duel = None;
            }
            _ => {
                s.duel = None;
                s.sam = None;
            }
        }
        // keep the base valid for the current data
        if db.base(&s.base).is_none_or(|b| !bases_for(db, s.kind).any(|x| x.id == b.id)) {
            s.base = bases_for(db, s.kind).next().map(|b| b.id.clone()).unwrap_or_default();
        }
        s
    }

    fn refilter(&mut self) {
        let key = FilterKey {
            mode: Some(self.mode as u8),
            search: self.search.to_lowercase(),
            country: self.country.clone(),
            rank: self.rank,
            hidden: self.show_hidden,
            lang: self.col(),
            db_version: self.db.game_version.clone() + &self.db.source,
        };
        if key == self.filter_key {
            return;
        }
        let col = key.lang;
        let kinds = self.mode.kinds();
        let mut v: Vec<usize> = self
            .db
            .vehicles
            .iter()
            .enumerate()
            .filter(|(_, v)| kinds.contains(&v.kind))
            .filter(|(_, v)| key.hidden || (v.shop && !v.ai_only))
            .filter(|(_, v)| key.country.as_ref().is_none_or(|c| &v.country == c))
            .filter(|(_, v)| key.rank.is_none_or(|r| v.rank == r))
            .filter(|(_, v)| key.search.is_empty() || self.db.vehicle_name(v, col).to_lowercase().contains(&key.search) || v.id.to_lowercase().contains(&key.search))
            .map(|(i, _)| i)
            .collect();
        let db = &self.db;
        v.sort_by(|&a, &b| {
            let (x, y) = (&db.vehicles[a], &db.vehicles[b]);
            country_order(&x.country).cmp(&country_order(&y.country)).then(x.country.cmp(&y.country)).then(x.rank.cmp(&y.rank)).then(x.er[1].cmp(&y.er[1])).then_with(|| db.vehicle_name(x, col).cmp(db.vehicle_name(y, col)))
        });
        self.filtered = v;
        self.filter_key = key;
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.job else { return };
        match rx.try_recv() {
            Ok(job) => {
                self.job = None;
                let lang = self.lang();
                match job {
                    Job::Data(Ok(db)) => {
                        let v = db.game_version.clone();
                        self.db = db;
                        self.filter_key = FilterKey::default();
                        self.msg(Level::Ok, trf(lang, "data_updated", &[&v]));
                    }
                    Job::Data(Err(e)) | Job::Install(Err(e)) => self.msg(Level::Err, trf(lang, "error", &[&e])),
                    Job::Release(Ok(r)) => {
                        if net::is_newer(&r.version, env!("CARGO_PKG_VERSION")) {
                            self.msg(Level::Info, trf(lang, "update_ready", &[&r.version]));
                            self.release = Some(r);
                        } else {
                            self.msg(Level::Ok, trf(lang, "up_to_date", &[env!("CARGO_PKG_VERSION")]));
                            self.release = None;
                        }
                    }
                    Job::Release(Err(e)) => self.msg(Level::Err, trf(lang, "error", &[&e])),
                    Job::Install(Ok(())) => {}
                }
            }
            Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(150)),
            Err(mpsc::TryRecvError::Disconnected) => self.job = None,
        }
    }

    fn start_job(&mut self, ctx: &egui::Context, f: impl FnOnce() -> Job + Send + 'static) {
        if self.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f());
            ctx.request_repaint();
        });
        self.job = Some(rx);
    }

    // ---- panels ---------------------------------------------------------

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang();
        let style = self.st.style;
        ui.horizontal(|ui| {
            ui.label(RichText::new("WT Test Drive").size(20.0).strong().color(theme::accent(style)));
            ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).weak());
            ui.separator();
            ui.label(RichText::new(format!("datamine {}", self.db.game_version)).weak());
            ui.separator();
            let ok = self.st.wt_dir.as_ref().is_some_and(|p| paths::is_wt_dir(p));
            let (txt, col) = if ok { (tr(lang, "folder_ok"), Color32::from_rgb(90, 190, 110)) } else { (tr(lang, "folder_bad"), Color32::from_rgb(230, 90, 80)) };
            if ui.add(egui::Button::new(RichText::new(txt).color(col)).frame(false)).clicked() {
                self.settings_open = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tr(lang, "settings")).clicked() {
                    self.settings_open = !self.settings_open;
                }
                let mut l = self.st.lang;
                egui::ComboBox::from_id_salt("lang").selected_text(LANGS[lang].1).show_ui(ui, |ui| {
                    for (i, (_, native, _, _)) in LANGS.iter().enumerate() {
                        ui.selectable_value(&mut l, i, *native);
                    }
                });
                if l != self.st.lang {
                    self.st.lang = l;
                    self.ensure_lang_font(ui.ctx());
                    self.save_state();
                }
            });
        });
    }

    fn mode_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang();
        let style = self.st.style;
        ui.add_space(8.0);
        for m in Mode::ALL {
            let selected = self.mode == m;
            let text = RichText::new(tr(lang, m.label())).size(15.0);
            let text = if selected { text.strong().color(Color32::WHITE) } else { text };
            let mut b = egui::Button::new(text).right_text("").min_size(egui::vec2(ui.available_width(), 38.0));
            if selected {
                b = b.fill(theme::accent(style));
            }
            if ui.add(b).clicked() {
                self.mode = m;
            }
            ui.add_space(2.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add(egui::Label::new(RichText::new(tr(lang, "about")).small().weak()).wrap());
        });
    }

    fn summary_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang();
        let col = self.col();
        let style = self.st.style;
        let mode = self.mode;
        let setup = Self::setup_entry(&mut self.st, &self.db, mode).clone();
        ui.add_space(6.0);
        ui.label(RichText::new(tr(lang, "summary")).size(16.0).strong().color(theme::accent(style)));
        let vname = self.db.vehicle(&setup.vehicle).map(|v| self.db.vehicle_name(v, col).to_string());
        egui::Grid::new("summary").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
            ui.weak(tr(lang, "sec_vehicle"));
            ui.label(vname.clone().unwrap_or_else(|| "—".into()));
            ui.end_row();
            ui.weak(tr(lang, "map"));
            ui.label(base_label(&self.db, &setup.base, lang, col));
            ui.end_row();
            ui.weak(tr(lang, "file"));
            ui.monospace(setup.file_name());
            ui.end_row();
        });
        ui.add_space(8.0);
        let can_apply = vname.is_some() && self.st.missions_dir().is_ok();
        let apply = egui::Button::new(RichText::new(tr(lang, "apply")).size(18.0).strong().color(Color32::WHITE))
            .fill(theme::accent(style))
            .min_size(egui::vec2(ui.available_width(), 44.0));
        if ui.add_enabled(can_apply, apply).clicked() {
            match self.st.apply(&self.data_dir, &self.db, &setup) {
                Ok(c) => {
                    self.msg(Level::Ok, trf(lang, "applied", &[&c.file_name]));
                    for w in c.warnings {
                        self.msg(Level::Warn, w);
                    }
                }
                Err(e) => self.msg(Level::Err, trf(lang, "error", &[&e])),
            }
            self.save_state();
        }
        if !can_apply && vname.is_some() {
            ui.colored_label(Color32::from_rgb(230, 90, 80), tr(lang, "folder_bad"));
        }
        if ui.add_sized([ui.available_width(), 28.0], egui::Button::new(tr(lang, "undo"))).clicked() {
            match self.st.undo() {
                Ok(Some(f)) => self.msg(Level::Info, trf(lang, "undone", &[&f])),
                Ok(None) => self.msg(Level::Info, tr(lang, "nothing_undo")),
                Err(e) => self.msg(Level::Err, trf(lang, "error", &[&e])),
            }
            self.save_state();
        }
        ui.add_space(6.0);
        for (lvl, m) in self.messages.iter().rev() {
            let c = match lvl {
                Level::Ok => Color32::from_rgb(90, 190, 110),
                Level::Info => ui.visuals().text_color(),
                Level::Warn => Color32::from_rgb(230, 180, 60),
                Level::Err => Color32::from_rgb(235, 90, 80),
            };
            ui.add(egui::Label::new(RichText::new(m).color(c).small()).wrap());
        }
        ui.separator();
        // presets and share codes
        ui.label(RichText::new(tr(lang, "presets")).strong());
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.preset_name).hint_text(tr(lang, "preset_name")).desired_width(150.0));
            if ui.add_enabled(!self.preset_name.trim().is_empty(), egui::Button::new(tr(lang, "save"))).clicked() {
                let name = self.preset_name.trim().to_string();
                self.st.presets.retain(|(n, _)| n != &name);
                self.st.presets.push((name, setup.clone()));
                self.preset_name.clear();
                self.save_state();
            }
        });
        let mut load = None;
        let mut delete = None;
        egui::ScrollArea::vertical().id_salt("presets").max_height(140.0).show(ui, |ui| {
            for (i, (name, s)) in self.st.presets.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{name}  ({:?})", s.kind));
                    if ui.small_button(tr(lang, "load")).clicked() {
                        load = Some(i);
                    }
                    if ui.small_button(tr(lang, "delete")).clicked() {
                        delete = Some(i);
                    }
                });
            }
        });
        if let Some(i) = load {
            let s = self.st.presets[i].1.clone();
            self.load_setup(s);
        }
        if let Some(i) = delete {
            self.st.presets.remove(i);
            self.save_state();
        }
        if ui.button(tr(lang, "copy_code")).clicked() {
            ui.ctx().copy_text(share::encode(&setup));
            self.msg(Level::Info, tr(lang, "copied"));
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.import_code).hint_text("WTD1-…").desired_width(150.0));
            if ui.button(tr(lang, "import_code")).clicked() {
                match share::decode(&self.import_code) {
                    Ok(s) => {
                        self.load_setup(s);
                        self.import_code.clear();
                    }
                    Err(e) => self.msg(Level::Err, trf(lang, "error", &[&e])),
                }
            }
        });
    }

    fn load_setup(&mut self, s: Setup) {
        let mode = if s.duel.is_some() {
            Mode::Duel
        } else if s.sam.is_some() {
            Mode::Sam
        } else {
            match s.kind {
                Kind::Ground => Mode::Ground,
                Kind::Naval => Mode::Naval,
                Kind::Air => Mode::Air,
                Kind::Heli => Mode::Heli,
            }
        };
        if !s.vehicle.is_empty() && self.db.vehicle(&s.vehicle).is_none() {
            let lang = self.lang();
            self.msg(Level::Warn, trf(lang, "error", &[&format!("'{}' is not in the current vehicle data", s.vehicle)]));
        }
        self.st.setups.insert(mode.key().to_string(), s);
        self.mode = mode;
        self.save_state();
    }

    fn central(&mut self, ui: &mut egui::Ui) {
        if let Some(bg) = &self.bg {
            theme::paint_background(ui, ui.max_rect(), bg, self.st.background_dim);
        }
        self.refilter();
        let lang = self.lang();
        let col = self.col();
        let style = self.st.style;
        let mode = self.mode;
        egui::ScrollArea::vertical().id_salt("central").auto_shrink([false, false]).show(ui, |ui| {
            // -- vehicle list
            card(ui, style, tr(lang, "sec_vehicle"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(tr(lang, "search")).desired_width(220.0));
                    let ctext = self.country.as_deref().map(country_code).unwrap_or(tr(lang, "all_countries")).to_string();
                    egui::ComboBox::from_id_salt("country").selected_text(ctext).show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.country, None, tr(lang, "all_countries"));
                        for c in &self.countries {
                            ui.selectable_value(&mut self.country, Some(c.clone()), country_code(c));
                        }
                    });
                    let rtext = self.rank.map(|r| format!("{} {}", tr(lang, "rank"), roman(r))).unwrap_or_else(|| tr(lang, "all_ranks").to_string());
                    egui::ComboBox::from_id_salt("rank").selected_text(rtext).show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.rank, None, tr(lang, "all_ranks"));
                        for r in 1..=8u8 {
                            ui.selectable_value(&mut self.rank, Some(r), format!("{} {}", tr(lang, "rank"), roman(r)));
                        }
                    });
                    ui.checkbox(&mut self.show_hidden, tr(lang, "show_hidden"));
                });
                let setup = Self::setup_entry(&mut self.st, &self.db, mode);
                let row_h = 22.0;
                let n = self.filtered.len();
                egui::ScrollArea::vertical().id_salt(("vehicles", mode.key())).max_height(250.0).auto_shrink([false, true]).show_rows(ui, row_h, n, |ui, range| {
                    for &i in &self.filtered[range] {
                        let v = &self.db.vehicles[i];
                        let sel = setup.vehicle == v.id;
                        let br = if v.ai_only { "AI".to_string() } else { format!("BR {:.1}", v.br(1)) };
                        let meta = format!("{}   {}   {}", country_code(&v.country), roman(v.rank), br);
                        let button = egui::Button::selectable(sel, self.db.vehicle_name(v, col)).shortcut_text(meta).min_size(egui::vec2(ui.available_width(), row_h)).truncate();
                        let resp = ui.add(button);
                        if resp.clicked() && !sel {
                            setup.vehicle = v.id.clone();
                            setup.kind = v.kind;
                            setup.preset = None;
                            setup.ammo = Default::default();
                            if !bases_for(&self.db, setup.kind).any(|b| b.id == setup.base) {
                                setup.base = bases_for(&self.db, setup.kind).next().map(|b| b.id.clone()).unwrap_or_default();
                            }
                        }
                    }
                });
                if setup.vehicle.is_empty() {
                    ui.weak(tr(lang, "no_vehicle"));
                }
            });
            ui.add_space(8.0);
            let db = &self.db;
            let setup = Self::setup_entry(&mut self.st, db, mode);
            let veh = db.vehicle(&setup.vehicle).cloned();

            // -- loadout
            if let Some(v) = &veh {
                card(ui, style, tr(lang, "sec_loadout"), |ui| {
                    if matches!(v.kind, Kind::Air | Kind::Heli) || (v.kind == Kind::Ground && v.presets.len() > 1) {
                        ui.horizontal(|ui| {
                            ui.label(tr(lang, "preset"));
                            let cur = setup.preset.as_deref().map(|p| preset_label(v, p)).unwrap_or_else(|| tr(lang, "default").to_string());
                            egui::ComboBox::from_id_salt("preset").width(320.0).selected_text(cur).height(360.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut setup.preset, None, tr(lang, "default"));
                                for p in &v.presets {
                                    ui.selectable_value(&mut setup.preset, Some(p.id.clone()), preset_label(v, &p.id)).on_hover_text(weapons_summary(v, &p.id));
                                }
                            });
                        });
                        if let Some(p) = &setup.preset {
                            ui.add(egui::Label::new(RichText::new(weapons_summary(v, p)).weak().small()).wrap());
                        }
                    }
                    if matches!(v.kind, Kind::Ground | Kind::Naval) && !v.ammo.is_empty() {
                        let mut custom = setup.ammo.iter().any(Option::is_some);
                        if ui.checkbox(&mut custom, tr(lang, "custom_ammo")).changed() {
                            setup.ammo = Default::default();
                            if custom {
                                setup.ammo[0] = v.ammo.first().map(|a| (a.id.clone(), if a.max > 0 { a.max.min(30) } else { 20 }));
                            }
                        }
                        if custom {
                            egui::Grid::new("ammo").num_columns(3).spacing([8.0, 4.0]).show(ui, |ui| {
                                for slot in 0..4 {
                                    ui.label(trf(lang, "ammo_slot", &[&(slot + 1).to_string()]));
                                    let mut cur = setup.ammo[slot].as_ref().map(|a| a.0.clone());
                                    egui::ComboBox::from_id_salt(("ammo", slot)).width(260.0).selected_text(cur.as_deref().map(pretty).unwrap_or_else(|| tr(lang, "none").to_string())).show_ui(ui, |ui| {
                                        ui.selectable_value(&mut cur, None, tr(lang, "none"));
                                        for a in &v.ammo {
                                            ui.selectable_value(&mut cur, Some(a.id.clone()), pretty(&a.id));
                                        }
                                    });
                                    let prev_count = setup.ammo[slot].as_ref().map(|a| a.1).unwrap_or(20);
                                    setup.ammo[slot] = cur.map(|id| (id, prev_count));
                                    if let Some((id, n)) = &mut setup.ammo[slot] {
                                        let max = v.ammo.iter().find(|a| &a.id == id).map(|a| a.max).filter(|m| *m > 0).unwrap_or(999);
                                        ui.add(egui::DragValue::new(n).range(1..=max).prefix(format!("{} ", tr(lang, "count"))));
                                    } else {
                                        ui.label("");
                                    }
                                    ui.end_row();
                                }
                            });
                        }
                    }
                });
                ui.add_space(8.0);
            }

            // -- map and spawn
            card(ui, style, tr(lang, "sec_map"), |ui| {
                let bases: Vec<String> = bases_for(db, setup.kind).map(|b| b.id.clone()).collect();
                if bases.is_empty() {
                    ui.colored_label(Color32::from_rgb(230, 90, 80), tr(lang, "no_bases"));
                } else {
                    egui::ComboBox::from_id_salt("base").width(420.0).selected_text(base_label(db, &setup.base, lang, col)).height(400.0).show_ui(ui, |ui| {
                        for b in &bases {
                            ui.selectable_value(&mut setup.base, b.clone(), base_label(db, b, lang, col));
                        }
                    });
                }
                if matches!(setup.kind, Kind::Air | Kind::Heli) {
                    let forced = mode == Mode::Duel || db.base(&setup.base).is_some_and(|b| b.spawn == Spawn::Air);
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(!forced, |ui| {
                            ui.radio_value(&mut setup.air_start, false, tr(lang, "spawn_base"));
                            ui.radio_value(&mut setup.air_start, true, tr(lang, "spawn_air"));
                        });
                    });
                    if setup.air_start || forced {
                        ui.add(egui::Slider::new(&mut setup.altitude, 100.0..=10000.0).step_by(50.0).text(tr(lang, "altitude")));
                    }
                }
            });
            ui.add_space(8.0);

            // -- targets / duel / sam
            match mode {
                Mode::Duel => {
                    card(ui, style, tr(lang, "sec_duel"), |ui| {
                        if let Some(d) = &mut setup.duel {
                            ui.horizontal(|ui| {
                                ui.label(tr(lang, "duel_enemy"));
                                let mut e = Some(d.enemy.clone());
                                unit_picker(ui, "duel_enemy", db, col, &[Kind::Air, Kind::Heli], &mut e, "—", lang);
                                if let Some(e) = e {
                                    d.enemy = e;
                                }
                            });
                            ui.add(egui::Slider::new(&mut d.count, 1..=128).text(tr(lang, "duel_count")));
                            ui.horizontal(|ui| {
                                ui.label(tr(lang, "duel_skill"));
                                for (s, k) in AiSkill::ALL.iter().zip(["skill_rookie", "skill_normal", "skill_ace"]) {
                                    ui.radio_value(&mut d.skill, *s, tr(lang, k));
                                }
                            });
                            ui.add(egui::Slider::new(&mut d.distance_km, 1.0..=30.0).step_by(0.5).text(tr(lang, "duel_distance")));
                            ui.checkbox(&mut d.waves, tr(lang, "duel_waves"));
                        }
                    });
                }
                Mode::Sam => {
                    card(ui, style, tr(lang, "sec_sam"), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for s in SamSite::ALL {
                                let mut cur = setup.sam;
                                if ui.radio_value(&mut cur, Some(s), s.label()).clicked() {
                                    setup.sam = cur;
                                }
                            }
                        });
                        ui.add(egui::Label::new(RichText::new(tr(lang, "sam_note")).weak().small()).wrap());
                    });
                }
                _ => {
                    card(ui, style, tr(lang, "sec_targets"), |ui| {
                        let t = &mut setup.targets;
                        let keep = tr(lang, "t_keep");
                        egui::Grid::new("targets").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                            if matches!(setup.kind, Kind::Ground | Kind::Air | Kind::Heli) {
                                ui.label(tr(lang, "t_ground"));
                                unit_picker(ui, "t_ground", db, col, &[Kind::Ground], &mut t.ground, keep, lang);
                                ui.end_row();
                            }
                            if setup.kind == Kind::Ground {
                                ui.label(tr(lang, "t_count"));
                                ui.add(egui::DragValue::new(&mut t.ground_count).range(0..=8));
                                ui.end_row();
                                ui.label(tr(lang, "t_yaw"));
                                ui.add(egui::Slider::new(&mut t.ground_yaw, -180.0..=180.0).step_by(15.0));
                                ui.end_row();
                            }
                            if matches!(setup.kind, Kind::Naval | Kind::Air | Kind::Heli) {
                                ui.label(tr(lang, "t_naval"));
                                unit_picker(ui, "t_naval", db, col, &[Kind::Naval], &mut t.naval, keep, lang);
                                ui.end_row();
                            }
                            ui.label(tr(lang, "t_air"));
                            unit_picker(ui, "t_air", db, col, &[Kind::Air, Kind::Heli], &mut t.air, keep, lang);
                            ui.end_row();
                            if matches!(setup.kind, Kind::Air | Kind::Heli) {
                                ui.label(tr(lang, "t_spaa"));
                                ui.horizontal(|ui| {
                                    unit_picker(ui, "t_spaa", db, col, &[Kind::Ground], &mut t.spaa, tr(lang, "none"), lang);
                                    if t.spaa.is_some() {
                                        if t.spaa_count == 0 {
                                            t.spaa_count = 2;
                                        }
                                        ui.add(egui::DragValue::new(&mut t.spaa_count).range(1..=16));
                                    }
                                });
                                ui.end_row();
                            }
                            ui.label(tr(lang, "t_extra_air"));
                            ui.horizontal(|ui| {
                                unit_picker(ui, "t_extra_air", db, col, &[Kind::Air, Kind::Heli], &mut t.extra_air, tr(lang, "none"), lang);
                                if t.extra_air.is_some() {
                                    if t.extra_air_count == 0 {
                                        t.extra_air_count = 2;
                                    }
                                    ui.add(egui::DragValue::new(&mut t.extra_air_count).range(1..=32));
                                }
                            });
                            ui.end_row();
                        });
                        ui.checkbox(&mut t.war_mode, tr(lang, "war_mode"));
                    });
                }
            }
            ui.add_space(8.0);

            // -- time and weather
            card(ui, style, tr(lang, "sec_env"), |ui| {
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "time"));
                    egui::ComboBox::from_id_salt("env").selected_text(setup.environment.clone()).show_ui(ui, |ui| {
                        for e in ENVIRONMENTS {
                            ui.selectable_value(&mut setup.environment, e.to_string(), *e);
                        }
                    });
                    ui.add_space(16.0);
                    ui.label(tr(lang, "weather"));
                    egui::ComboBox::from_id_salt("weather").selected_text(pretty(&setup.weather)).show_ui(ui, |ui| {
                        for w in WEATHERS {
                            ui.selectable_value(&mut setup.weather, w.to_string(), pretty(w));
                        }
                    });
                });
            });
            ui.add_space(8.0);

            // -- experimental
            card(ui, style, tr(lang, "sec_exp"), |ui| {
                ui.add(egui::Label::new(RichText::new(tr(lang, "exp_note")).weak().small()).wrap());
                let e = &mut setup.exp;
                ui.checkbox(&mut e.all_mods, tr(lang, "exp_all_mods"));
                ui.checkbox(&mut e.immortal, tr(lang, "exp_immortal"));
                ui.checkbox(&mut e.aced_crew, tr(lang, "exp_aced"));
                ui.checkbox(&mut e.unlimited_ammo, tr(lang, "exp_unl_ammo"));
                ui.checkbox(&mut e.unlimited_fuel, tr(lang, "exp_unl_fuel"));
                ui.horizontal(|ui| {
                    let mut on = e.rearm_speed.is_some();
                    if ui.checkbox(&mut on, tr(lang, "exp_rearm")).changed() {
                        e.rearm_speed = on.then_some(6.0);
                    }
                    if let Some(k) = &mut e.rearm_speed {
                        ui.add(egui::Slider::new(k, 0.5..=100.0).logarithmic(true));
                    }
                });
                ui.checkbox(&mut e.keep_testflight_type, tr(lang, "exp_keep_type"));
            });
            ui.add_space(16.0);
        });
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let lang = self.lang();
        let mut open = self.settings_open;
        egui::Window::new(tr(lang, "settings")).open(&mut open).resizable(false).default_width(560.0).show(ctx, |ui| {
            ui.heading(tr(lang, "wt_folder"));
            let mut path = self.st.wt_dir.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
            ui.horizontal(|ui| {
                if ui.add(egui::TextEdit::singleline(&mut path).desired_width(360.0)).changed() {
                    self.st.wt_dir = if path.trim().is_empty() { None } else { Some(PathBuf::from(path.trim())) };
                    self.save_state();
                }
                if ui.button(tr(lang, "detect")).clicked() {
                    match paths::detect_wt().into_iter().next() {
                        Some(p) => {
                            self.st.wt_dir = Some(p);
                            self.save_state();
                        }
                        None => self.msg(Level::Warn, tr(lang, "folder_bad")),
                    }
                }
                #[cfg(windows)]
                if ui.button(tr(lang, "browse")).clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.st.wt_dir = Some(p);
                        self.save_state();
                    }
                }
            });
            match self.st.missions_dir() {
                Ok(d) => ui.colored_label(Color32::from_rgb(90, 190, 110), format!("{}: {}", tr(lang, "folder_ok"), d.display())),
                Err(e) => ui.colored_label(Color32::from_rgb(230, 90, 80), e),
            };
            ui.separator();

            ui.heading(tr(lang, "style"));
            ui.horizontal(|ui| {
                for (i, s) in theme::STYLES.iter().enumerate() {
                    if ui.selectable_label(self.st.style == i, *s).clicked() {
                        self.st.style = i;
                        self.save_state();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(tr(lang, "background"));
                #[cfg(windows)]
                if ui.button(tr(lang, "browse")).clicked() {
                    if let Some(p) = rfd::FileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg"]).pick_file() {
                        match theme::load_background(ui.ctx(), &p) {
                            Ok(b) => {
                                self.bg = Some(b);
                                self.st.background = Some(p);
                                self.save_state();
                            }
                            Err(e) => self.msg(Level::Err, trf(lang, "error", &[&e])),
                        }
                    }
                }
                if self.bg.is_some() && ui.button(tr(lang, "clear")).clicked() {
                    self.bg = None;
                    self.st.background = None;
                    self.save_state();
                }
            });
            if self.bg.is_some() {
                ui.add(egui::Slider::new(&mut self.st.background_dim, 0.0..=0.95).text(tr(lang, "dim")));
            }
            ui.separator();

            ui.heading(tr(lang, "data"));
            ui.label(trf(lang, "data_info", &[&self.db.game_version, &self.db.source]));
            ui.horizontal(|ui| {
                ui.label(tr(lang, "data_ref"));
                ui.add(egui::TextEdit::singleline(&mut self.st.data_ref).desired_width(120.0));
                let busy = self.job.is_some();
                if ui.add_enabled(!busy, egui::Button::new(tr(lang, "update_data"))).clicked() {
                    let r = self.st.data_ref.trim().to_string();
                    let cache = self.data_dir.join(DB_CACHE);
                    self.save_state();
                    self.start_job(ui.ctx(), move || Job::Data(net::refresh_data(&r, &cache)));
                }
                if ui.button(tr(lang, "reset_data")).clicked() {
                    let _ = std::fs::remove_file(self.data_dir.join(DB_CACHE));
                    self.db = Db::from_bytes(BUILTIN_DB).expect("built-in database is valid");
                    self.filter_key = FilterKey::default();
                }
            });
            if ui.button(tr(lang, "repair")).clicked() {
                match self.st.repair(&self.db) {
                    Ok((n, errs)) => {
                        self.msg(Level::Ok, trf(lang, "repaired", &[&n.to_string()]));
                        for e in errs {
                            self.msg(Level::Warn, e);
                        }
                    }
                    Err(e) => self.msg(Level::Err, trf(lang, "error", &[&e])),
                }
            }
            ui.separator();

            ui.heading(tr(lang, "app_update"));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.st.update_repo).desired_width(220.0));
                let busy = self.job.is_some();
                if ui.add_enabled(!busy, egui::Button::new(tr(lang, "check_updates"))).clicked() {
                    let repo = self.st.update_repo.trim().to_string();
                    self.start_job(ui.ctx(), move || Job::Release(net::check_release(&repo)));
                }
            });
            if let Some(r) = self.release.clone() {
                ui.horizontal(|ui| {
                    ui.label(trf(lang, "update_ready", &[&r.version]));
                    if r.asset_url.is_some() && ui.button(tr(lang, "install_update")).clicked() {
                        self.save_state();
                        let rel = r.clone();
                        self.start_job(ui.ctx(), move || Job::Install(net::install_release(&rel)));
                    }
                    if !r.page.is_empty() {
                        ui.hyperlink_to("GitHub", &r.page);
                    }
                });
            }
            if self.job.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr(lang, "working"));
                });
            }
            ui.separator();
            if ui.button(RichText::new(tr(lang, "uninstall")).color(Color32::from_rgb(235, 90, 80))).clicked() {
                self.confirm_uninstall = true;
            }
        });
        self.settings_open = open;
    }

    fn uninstall_window(&mut self, ctx: &egui::Context) {
        if !self.confirm_uninstall {
            return;
        }
        let lang = self.lang();
        egui::Window::new(tr(lang, "uninstall")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(tr(lang, "uninstall_q"));
            for f in self.st.owned_files() {
                ui.monospace(f.display().to_string());
            }
            ui.monospace(self.data_dir.display().to_string());
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr(lang, "yes_remove")).color(Color32::from_rgb(235, 90, 80))).clicked() {
                    match store::uninstall(&self.st, &self.data_dir, true) {
                        Ok(()) => std::process::exit(0),
                        Err(e) => {
                            self.msg(Level::Err, trf(lang, "error", &[&e]));
                            self.confirm_uninstall = false;
                        }
                    }
                }
                if ui.button(tr(lang, "cancel")).clicked() {
                    self.confirm_uninstall = false;
                }
            });
        });
    }
}

fn roman(r: u8) -> &'static str {
    ["—", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"].get(r as usize).copied().unwrap_or("?")
}

impl eframe::App for WtdApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.style_applied != Some(self.st.style) {
            theme::apply_style(&ctx, self.st.style);
            self.style_applied = Some(self.st.style);
        }
        self.poll_jobs(&ctx);
        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui));
        egui::Panel::left("modes").exact_size(190.0).resizable(false).show(ui, |ui| self.mode_bar(ui));
        egui::Panel::right("summary").default_size(320.0).min_size(280.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("summary_scroll").show(ui, |ui| self.summary_panel(ui));
        });
        egui::CentralPanel::default().show(ui, |ui| self.central(ui));
        if self.settings_open {
            self.settings_window(&ctx);
        }
        self.uninstall_window(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.st.save(&self.data_dir);
    }
}
