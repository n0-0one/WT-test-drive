//! The window: top bar with Live/Dev switch, mode navigation, vehicle browser
//! with pictures, setup column with a hero header, sticky action bar, settings.

use crate::i18n::{tr, trf, LANGS};
use crate::images::Images;
use crate::net::{self, DatamineVersions, Release};
use crate::paths;
use crate::store::{self, Client, State, OLD_DB_CACHE};
use crate::theme::{self, font, font_sb, Background, Tokens};
use crate::widgets::{self, Icon, Toast, ToastKind};
use eframe::egui::{self, vec2, Color32, RichText};
use std::path::PathBuf;
use std::sync::mpsc;
use wtd_core::db::{Db, Kind, Spawn, Vehicle};
use wtd_core::mission::{bases_for, AiSkill, Duel, SamSite, Setup, ENVIRONMENTS, WEATHERS};
use wtd_core::share;

pub static BUILTIN_LIVE: &[u8] = include_bytes!("../../../assets/wtd-live.db");
pub static BUILTIN_DEV: &[u8] = include_bytes!("../../../assets/wtd-dev.db");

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
    fn icon(self) -> Icon {
        match self {
            Mode::Ground => Icon::Ground,
            Mode::Naval => Icon::Naval,
            Mode::Air => Icon::Air,
            Mode::Heli => Icon::Heli,
            Mode::Duel => Icon::Duel,
            Mode::Sam => Icon::Sam,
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

fn kind_icon(k: Kind) -> Icon {
    match k {
        Kind::Ground => Icon::Ground,
        Kind::Naval => Icon::Naval,
        Kind::Air => Icon::Air,
        Kind::Heli => Icon::Heli,
    }
}

enum Job {
    Data { client: Client, result: Result<Db, String>, versions: Option<DatamineVersions> },
    Versions(Result<DatamineVersions, String>),
    Release(Result<Release, String>),
    Install(Result<(), String>),
}

#[derive(Clone, PartialEq, Default)]
struct FilterKey {
    mode: Option<u8>,
    client: Option<Client>,
    search: String,
    country: Option<String>,
    rank: Option<u8>,
    hidden: bool,
    lang: usize,
    db_version: String,
}

pub struct WtdApp {
    data_dir: PathBuf,
    dbs: [Option<Db>; 2],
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
    presets_open: bool,
    confirm_uninstall: bool,
    preset_name: String,
    import_code: String,
    toasts: Vec<Toast>,
    bg: Option<Background>,
    fonts_loaded: Vec<crate::i18n::Script>,
    job: Option<mpsc::Receiver<Job>>,
    release: Option<Release>,
    versions: Option<DatamineVersions>,
    style_applied: Option<usize>,
    images: Images,
}

fn cidx(c: Client) -> usize {
    match c {
        Client::Live => 0,
        Client::Dev => 1,
    }
}

fn builtin(c: Client) -> Db {
    let bytes = match c {
        Client::Live => BUILTIN_LIVE,
        Client::Dev => BUILTIN_DEV,
    };
    Db::from_bytes(bytes).expect("built-in database is valid")
}

fn load_db(data_dir: &std::path::Path, c: Client) -> (Db, Option<String>) {
    match std::fs::read(data_dir.join(c.db_cache())) {
        Ok(bytes) => match Db::from_bytes(&bytes) {
            Ok(db) if !db.bases.is_empty() => (db, None),
            Ok(_) => (builtin(c), Some("cached vehicle data has no base missions; using built-in data".into())),
            Err(e) => (builtin(c), Some(format!("cached vehicle data ignored: {e}"))),
        },
        Err(_) => (builtin(c), None),
    }
}

/// Research tree order of nations in the game.
fn country_order(c: &str) -> usize {
    ["country_usa", "country_germany", "country_ussr", "country_britain", "country_japan", "country_china", "country_italy", "country_france", "country_sweden", "country_israel"]
        .iter()
        .position(|x| *x == c)
        .unwrap_or(99)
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

fn roman(r: u8) -> &'static str {
    ["—", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"].get(r as usize).copied().unwrap_or("?")
}

fn pretty(id: &str) -> String {
    id.replace('_', " ")
}

fn class_label(c: &str) -> String {
    let s = c.trim_start_matches("exp_").replace('_', " ");
    let mut ch = s.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
        None => String::new(),
    }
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
    let variant = b.id.trim_start_matches("testflight_").trim_end_matches("_tft").trim_end_matches("_tfs").replace('_', " ");
    format!("{} — {} ({})", db.level_name(&b.level, col), variant, tr(lang, spawn_key(b.spawn)))
}

/// Combo with a search box over units of `kinds`. `none_label` is the "keep / none" choice.
#[allow(clippy::too_many_arguments)]
fn unit_picker(ui: &mut egui::Ui, id: &str, db: &Db, col: usize, kinds: &[Kind], value: &mut Option<String>, none_label: &str, lang: usize) {
    let current = value.as_deref().and_then(|v| db.vehicle(v)).map(|v| db.vehicle_name(v, col).to_string()).unwrap_or_else(|| none_label.to_string());
    let search_id = egui::Id::unique(("picker_search", id));
    egui::ComboBox::from_id_salt(id).width(300.0).selected_text(current).height(380.0).show_ui(ui, |ui| {
        let mut q: String = ui.data_mut(|d| d.get_temp::<String>(search_id).unwrap_or_default());
        ui.add(egui::TextEdit::singleline(&mut q).hint_text(tr(lang, "search")).desired_width(280.0));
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
        let _ = std::fs::remove_file(data_dir.join(OLD_DB_CACHE));
        net::cleanup_old_exe();
        theme::install_fonts(&cc.egui_ctx);
        let mut st = State::load(&data_dir);
        let mut toasts = Vec::new();
        let (db, note) = load_db(&data_dir, st.client);
        if let Some(n) = note {
            toasts.push(Toast { kind: ToastKind::Warn, text: n, born: 0.0 });
        }
        if st.wt_dir.as_ref().is_none_or(|p| !paths::is_wt_dir(p)) {
            if let Some(found) = paths::detect_wt().into_iter().next() {
                st.wt_dir = Some(found);
            }
        }
        let mut dbs = [None, None];
        dbs[cidx(st.client)] = Some(db);
        let images = Images::new(&cc.egui_ctx, data_dir.join("img"));
        let mut app = WtdApp {
            data_dir,
            dbs,
            st,
            mode: Mode::Ground,
            search: String::new(),
            country: None,
            rank: None,
            show_hidden: false,
            filtered: Vec::new(),
            filter_key: FilterKey::default(),
            countries: Vec::new(),
            settings_open: false,
            presets_open: false,
            confirm_uninstall: false,
            preset_name: String::new(),
            import_code: String::new(),
            toasts,
            bg: None,
            fonts_loaded: Vec::new(),
            job: None,
            release: None,
            versions: None,
            style_applied: None,
            images,
        };
        if let Some(p) = app.st.background.clone() {
            match theme::load_background(&cc.egui_ctx, &p) {
                Ok(b) => app.bg = Some(b),
                Err(e) => app.toast(ToastKind::Warn, e),
            }
        }
        app.ensure_lang_font(&cc.egui_ctx);
        // One request to learn the newest live/dev datamine builds.
        app.start_job(&cc.egui_ctx, || Job::Versions(net::datamine_versions()));
        app
    }

    fn t(&self) -> Tokens {
        theme::tokens(self.st.style)
    }

    fn lang(&self) -> usize {
        self.st.lang.min(LANGS.len() - 1)
    }

    fn db(&self) -> &Db {
        self.dbs[cidx(self.st.client)].as_ref().expect("current client data is loaded")
    }

    /// Datamine language column for vehicle names.
    fn col(&self) -> usize {
        self.db().lang_index(LANGS[self.lang()].2).unwrap_or(0)
    }

    fn toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toasts.push(Toast { kind, text: text.into(), born: f64::NAN });
    }

    fn save_state(&mut self) {
        if let Err(e) = self.st.save(&self.data_dir) {
            self.toast(ToastKind::Err, e);
        }
    }

    fn ensure_lang_font(&mut self, ctx: &egui::Context) {
        let script = LANGS[self.lang()].3;
        if !theme::ensure_font(ctx, script, &mut self.fonts_loaded) {
            self.toast(ToastKind::Warn, "No system font found for this language; text may show as boxes.");
        }
    }

    fn switch_client(&mut self, c: Client) {
        self.st.client = c;
        if self.dbs[cidx(c)].is_none() {
            let (db, note) = load_db(&self.data_dir, c);
            self.dbs[cidx(c)] = Some(db);
            if let Some(n) = note {
                self.toast(ToastKind::Warn, n);
            }
        }
        self.filter_key = FilterKey::default();
        self.save_state();
    }

    fn setup_key(client: Client, mode: Mode) -> String {
        format!("{}:{}", client.key(), mode.key())
    }

    /// The setup of the current client+mode, created with defaults on first use.
    fn setup_entry<'a>(st: &'a mut State, db: &Db, client: Client, mode: Mode) -> &'a mut Setup {
        let s = st.setups.entry(Self::setup_key(client, mode)).or_insert_with(|| {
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
        if !s.vehicle.is_empty() && db.vehicle(&s.vehicle).is_none() {
            s.vehicle.clear();
            s.preset = None;
            s.ammo = Default::default();
        }
        if db.base(&s.base).is_none_or(|b| !bases_for(db, s.kind).any(|x| x.id == b.id)) {
            s.base = bases_for(db, s.kind).next().map(|b| b.id.clone()).unwrap_or_default();
        }
        s
    }

    fn current_setup(&mut self) -> Setup {
        let (client, mode) = (self.st.client, self.mode);
        let db = self.dbs[cidx(client)].as_ref().expect("loaded");
        Self::setup_entry(&mut self.st, db, client, mode).clone()
    }

    fn refilter(&mut self) {
        let key = FilterKey {
            mode: Some(self.mode as u8),
            client: Some(self.st.client),
            search: self.search.to_lowercase(),
            country: self.country.clone(),
            rank: self.rank,
            hidden: self.show_hidden,
            lang: self.col(),
            db_version: self.db().game_version.clone() + &self.db().source,
        };
        if key == self.filter_key {
            return;
        }
        let col = key.lang;
        let kinds = self.mode.kinds();
        let db = self.db();
        let mut countries: Vec<String> = db.vehicles.iter().filter(|v| v.shop && kinds.contains(&v.kind) && !v.country.is_empty()).map(|v| v.country.clone()).collect();
        countries.sort_by_key(|c| (country_order(c), c.clone()));
        countries.dedup();
        let mut v: Vec<usize> = db
            .vehicles
            .iter()
            .enumerate()
            .filter(|(_, v)| kinds.contains(&v.kind))
            .filter(|(_, v)| key.hidden || (v.shop && !v.ai_only))
            .filter(|(_, v)| key.country.as_ref().is_none_or(|c| &v.country == c))
            .filter(|(_, v)| key.rank.is_none_or(|r| v.rank == r))
            .filter(|(_, v)| key.search.is_empty() || db.vehicle_name(v, col).to_lowercase().contains(&key.search) || v.id.to_lowercase().contains(&key.search))
            .map(|(i, _)| i)
            .collect();
        v.sort_by(|&a, &b| {
            let (x, y) = (&db.vehicles[a], &db.vehicles[b]);
            country_order(&x.country)
                .cmp(&country_order(&y.country))
                .then(x.country.cmp(&y.country))
                .then(x.rank.cmp(&y.rank))
                .then(x.er[1].cmp(&y.er[1]))
                .then_with(|| db.vehicle_name(x, col).cmp(db.vehicle_name(y, col)))
        });
        self.filtered = v;
        self.countries = countries;
        self.filter_key = key;
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.job else { return };
        match rx.try_recv() {
            Ok(job) => {
                self.job = None;
                let lang = self.lang();
                match job {
                    Job::Data { client, result, versions } => {
                        if versions.is_some() {
                            self.versions = versions;
                        }
                        match result {
                            Ok(db) => {
                                let v = db.game_version.clone();
                                self.dbs[cidx(client)] = Some(db);
                                self.filter_key = FilterKey::default();
                                self.toast(ToastKind::Ok, trf(lang, "data_updated", &[&v]));
                            }
                            Err(e) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
                        }
                    }
                    Job::Versions(Ok(v)) => self.versions = Some(v),
                    Job::Versions(Err(_)) => {} // offline: stay quiet, built-in data works
                    Job::Install(Err(e)) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
                    Job::Install(Ok(())) => {}
                    Job::Release(Ok(r)) => {
                        if net::is_newer(&r.version, env!("CARGO_PKG_VERSION")) {
                            self.toast(ToastKind::Info, trf(lang, "update_ready", &[&r.version]));
                            self.release = Some(r);
                        } else {
                            self.toast(ToastKind::Ok, trf(lang, "up_to_date", &[env!("CARGO_PKG_VERSION")]));
                            self.release = None;
                        }
                    }
                    Job::Release(Err(e)) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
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

    fn update_data(&mut self, ctx: &egui::Context) {
        let client = self.st.client;
        let forced = match client {
            Client::Live => self.st.data_ref_live.trim().to_string(),
            Client::Dev => self.st.data_ref_dev.trim().to_string(),
        };
        let cache = self.data_dir.join(client.db_cache());
        let lang = self.lang();
        let no_dev = tr(lang, "dev_closed").to_string();
        self.save_state();
        self.start_job(ctx, move || {
            let versions = net::datamine_versions();
            let (tag, versions) = match (&forced, versions) {
                (f, v) if !f.is_empty() => (Ok(f.clone()), v.ok()),
                (_, Ok(v)) => {
                    let tag = match client {
                        Client::Live => v.live.clone().ok_or_else(|| "no live build found in the datamine".to_string()),
                        Client::Dev => v.dev.clone().ok_or(no_dev),
                    };
                    (tag, Some(v))
                }
                (_, Err(e)) => (Err(e), None),
            };
            let result = tag.and_then(|t| net::refresh_data(&t, &cache));
            Job::Data { client, result, versions }
        });
    }

    // ---- top bar and navigation ---------------------------------------------

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let lang = self.lang();
        ui.horizontal(|ui| {
            ui.set_height(40.0);
            let (r, _) = ui.allocate_exact_size(vec2(30.0, 30.0), egui::Sense::hover());
            ui.painter().rect_filled(r, egui::CornerRadius::same(8), t.accent);
            widgets::paint_icon(ui.painter(), r.shrink(6.0), Icon::Sam, t.on_accent);
            ui.label(RichText::new("WT Test Drive").font(font_sb(17.0)).color(t.text));
            ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).font(font(12.0)).color(t.faint));
            ui.add_space(18.0);
            let mut c = self.st.client;
            let live_v = self.dbs[0].as_ref().map(|d| d.game_version.clone()).unwrap_or_else(|| builtin_version(Client::Live));
            let dev_v = self.dbs[1].as_ref().map(|d| d.game_version.clone()).unwrap_or_else(|| builtin_version(Client::Dev));
            if widgets::segmented(ui, &t, &mut c, &[(Client::Live, format!("{}  {}", tr(lang, "client_live"), live_v)), (Client::Dev, format!("{}  {}", tr(lang, "client_dev"), dev_v))]) {
                self.switch_client(c);
            }
            if let Some(v) = &self.versions {
                let current = self.db().game_version.clone();
                let newest = match self.st.client {
                    Client::Live => v.live.clone(),
                    Client::Dev => v.dev.clone(),
                };
                if let Some(n) = newest.filter(|n| net::parse_game_version(n) > net::parse_game_version(&current)) {
                    ui.add_space(6.0);
                    if widgets::chip(ui, &t, &format!("↑ {n}"), false).on_hover_text(tr(lang, "update_data")).clicked() {
                        self.update_data(ui.ctx());
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, &t, Icon::Gear, tr(lang, "settings")).clicked() {
                    self.settings_open = !self.settings_open;
                }
                let mut l = self.st.lang;
                egui::ComboBox::from_id_salt("lang").width(150.0).selected_text(LANGS[lang].1).show_ui(ui, |ui| {
                    for (i, (_, native, _, _)) in LANGS.iter().enumerate() {
                        ui.selectable_value(&mut l, i, *native);
                    }
                });
                if l != self.st.lang {
                    self.st.lang = l;
                    self.ensure_lang_font(ui.ctx());
                    self.save_state();
                }
                ui.add_space(8.0);
                let ok = self.st.missions_dir().is_ok();
                let (txt, col) = if ok {
                    (tr(lang, "folder_ok"), t.good)
                } else if self.st.client == Client::Dev {
                    (tr(lang, "folder_bad_dev"), t.bad)
                } else {
                    (tr(lang, "folder_bad"), t.bad)
                };
                let resp = ui.add(egui::Button::new(RichText::new(txt).font(font(13.0)).color(col)).frame(false));
                let dot = egui::pos2(resp.rect.left() - 8.0, resp.rect.center().y);
                ui.painter().circle_filled(dot, 4.0, col);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.settings_open = true;
                }
            });
        });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let lang = self.lang();
        ui.add_space(4.0);
        for m in Mode::ALL {
            if widgets::nav_item(ui, &t, m.icon(), tr(lang, m.label()), self.mode == m).clicked() {
                self.mode = m;
            }
            ui.add_space(2.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add(egui::Label::new(RichText::new(tr(lang, "about")).font(font(11.0)).color(t.faint)).wrap());
            if self.st.client == Client::Dev {
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new(tr(lang, "dev_note")).font(font(12.0)).color(t.warn)).wrap());
            }
        });
    }

    // ---- vehicle browser --------------------------------------------------------

    fn browser(&mut self, ui: &mut egui::Ui) {
        self.refilter();
        let t = self.t();
        let lang = self.lang();
        let col = self.col();
        // search field
        egui::Frame::new().fill(t.raised).corner_radius(egui::CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::icon(ui, Icon::Search, 16.0, t.muted);
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(tr(lang, "search")).frame(egui::Frame::NONE).desired_width(f32::INFINITY).font(font(14.5)));
            });
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if widgets::chip(ui, &t, tr(lang, "all_countries"), self.country.is_none()).clicked() {
                self.country = None;
            }
            for c in self.countries.clone() {
                let sel = self.country.as_deref() == Some(c.as_str());
                if widgets::chip(ui, &t, country_code(&c), sel).clicked() {
                    self.country = if sel { None } else { Some(c) };
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if widgets::chip(ui, &t, tr(lang, "all_ranks"), self.rank.is_none()).clicked() {
                self.rank = None;
            }
            for r in 1..=8u8 {
                let sel = self.rank == Some(r);
                if widgets::chip(ui, &t, roman(r), sel).clicked() {
                    self.rank = if sel { None } else { Some(r) };
                }
            }
        });
        ui.horizontal(|ui| {
            widgets::toggle(ui, &t, &mut self.show_hidden, tr(lang, "show_hidden"));
        });
        ui.label(RichText::new(trf(lang, "vehicles_count", &[&self.filtered.len().to_string()])).font(font(12.5)).color(t.faint));
        ui.add_space(2.0);

        let client = self.st.client;
        let mode = self.mode;
        let row_h = 68.0;
        let n = self.filtered.len();
        let mut clicked = None;
        let selected_id = {
            let db = self.dbs[cidx(client)].as_ref().expect("loaded");
            Self::setup_entry(&mut self.st, db, client, mode).vehicle.clone()
        };
        let db = self.dbs[cidx(client)].as_ref().expect("loaded");
        let git_ref = db.game_version.clone();
        let filtered = &self.filtered;
        let images = &mut self.images;
        egui::ScrollArea::vertical().id_salt(("vehicles", mode.key(), client.key())).auto_shrink([false, false]).show_rows(ui, row_h, n, |ui, range| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for &i in &filtered[range] {
                let v = &db.vehicles[i];
                let tex = images.get(v, &git_ref);
                let meta = format!("{}  ·  {} {}", country_code(&v.country), tr(lang, "rank"), roman(v.rank));
                let right = if v.ai_only { "AI".to_string() } else { format!("{:.1}", v.br(1)) };
                let sel = selected_id == v.id;
                if widgets::vehicle_card(ui, &t, tex.as_ref(), kind_icon(v.kind), db.vehicle_name(v, col), &meta, &right, sel, row_h - 6.0).clicked() && !sel {
                    clicked = Some(i);
                }
            }
        });
        if let Some(i) = clicked {
            let db = self.dbs[cidx(client)].as_ref().expect("loaded");
            let v = db.vehicles[i].clone();
            let setup = Self::setup_entry(&mut self.st, db, client, mode);
            setup.vehicle = v.id.clone();
            setup.kind = v.kind;
            setup.preset = None;
            setup.ammo = Default::default();
            if !bases_for(db, setup.kind).any(|b| b.id == setup.base) {
                setup.base = bases_for(db, setup.kind).next().map(|b| b.id.clone()).unwrap_or_default();
            }
        }
    }

    // ---- setup column ------------------------------------------------------------

    fn hero(&mut self, ui: &mut egui::Ui, setup: &Setup) {
        let t = self.t();
        let lang = self.lang();
        let col = self.col();
        let db = self.dbs[cidx(self.st.client)].as_ref().expect("loaded");
        egui::Frame::new().fill(t.surface).corner_radius(egui::CornerRadius::same(16)).inner_margin(egui::Margin::same(18)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let Some(v) = db.vehicle(&setup.vehicle) else {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(240.0, 120.0), egui::Sense::hover());
                    widgets::placeholder(ui.painter(), r, self.mode.icon(), &t);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.add_space(30.0);
                        ui.label(RichText::new(tr(lang, self.mode.label())).font(font_sb(24.0)).color(t.text));
                        ui.label(RichText::new(tr(lang, "no_vehicle")).font(font(14.0)).color(t.muted));
                    });
                });
                return;
            };
            let tex = self.images.get(v, &db.game_version);
            ui.horizontal(|ui| {
                let w = (ui.available_width() * 0.48).clamp(220.0, 400.0);
                let (r, _) = ui.allocate_exact_size(vec2(w, w / 2.0), egui::Sense::hover());
                match &tex {
                    Some(tex) => {
                        ui.painter().rect_filled(r, egui::CornerRadius::same(12), if t.dark { Color32::from_black_alpha(90) } else { t.raised });
                        let ts = tex.resolution_vec2();
                        let k = (r.width() / ts.x).min(r.height() / ts.y);
                        egui::Image::new(egui::load::SizedTexture::new(tex.id(), ts)).paint_at(ui, egui::Rect::from_center_size(r.center(), ts * k));
                    }
                    None => widgets::placeholder(ui.painter(), r, kind_icon(v.kind), &t),
                }
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(db.vehicle_name(v, col)).font(font_sb(26.0)).color(t.text)).wrap());
                    ui.label(RichText::new(&v.id).font(font(12.0)).color(t.faint));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        widgets::badge(ui, country_code(&v.country), t.text, t.raised);
                        if v.rank > 0 {
                            widgets::badge(ui, &format!("{} {}", tr(lang, "rank"), roman(v.rank)), t.text, t.raised);
                        }
                        if !v.class.is_empty() {
                            widgets::badge(ui, &class_label(&v.class), t.text, t.raised);
                        }
                        if v.ai_only {
                            widgets::badge(ui, tr(lang, "ai_unit"), t.warn, t.raised);
                        } else if !v.shop {
                            widgets::badge(ui, tr(lang, "not_in_tree"), t.warn, t.raised);
                        }
                    });
                    if !v.ai_only {
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            for (label, i) in [("AB", 0), ("RB", 1), ("SB", 2)] {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(label).font(font(11.5)).color(t.faint));
                                    ui.label(RichText::new(format!("{:.1}", v.br(i))).font(font_sb(18.0)).color(if i == 1 { t.accent } else { t.text }));
                                });
                                ui.add_space(14.0);
                            }
                        });
                    }
                });
            });
        });
    }

    fn setup_column(&mut self, ui: &mut egui::Ui) {
        let setup_now = self.current_setup();
        let t = self.t();
        let lang = self.lang();
        let col = self.col();
        let client = self.st.client;
        let mode = self.mode;
        egui::ScrollArea::vertical().id_salt("setup").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            self.hero(ui, &setup_now);
            let db = self.dbs[cidx(client)].as_ref().expect("loaded");
            let setup = Self::setup_entry(&mut self.st, db, client, mode);
            let veh = db.vehicle(&setup.vehicle).cloned();

            // loadout
            if let Some(v) = &veh {
                let has_presets = matches!(v.kind, Kind::Air | Kind::Heli) || (v.kind == Kind::Ground && v.presets.len() > 1);
                let has_ammo = matches!(v.kind, Kind::Ground | Kind::Naval) && !v.ammo.is_empty();
                if has_presets || has_ammo {
                    widgets::section(ui, &t, tr(lang, "sec_loadout"), |ui| {
                        if has_presets {
                            widgets::row(ui, &t, tr(lang, "preset"), |ui| {
                                let cur = setup.preset.as_deref().map(|p| preset_label(v, p)).unwrap_or_else(|| tr(lang, "default").to_string());
                                egui::ComboBox::from_id_salt("preset").width(320.0).selected_text(cur).height(380.0).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut setup.preset, None, tr(lang, "default"));
                                    for p in &v.presets {
                                        ui.selectable_value(&mut setup.preset, Some(p.id.clone()), preset_label(v, &p.id)).on_hover_text(weapons_summary(v, &p.id));
                                    }
                                });
                            });
                            if let Some(p) = &setup.preset {
                                ui.add(egui::Label::new(RichText::new(weapons_summary(v, p)).font(font(12.5)).color(t.muted)).wrap());
                            }
                        }
                        if has_ammo {
                            let mut custom = setup.ammo.iter().any(Option::is_some);
                            if widgets::toggle(ui, &t, &mut custom, tr(lang, "custom_ammo")).changed() {
                                setup.ammo = Default::default();
                                if custom {
                                    setup.ammo[0] = v.ammo.first().map(|a| (a.id.clone(), if a.max > 0 { a.max.min(30) } else { 20 }));
                                }
                            }
                            if custom {
                                for slot in 0..4 {
                                    widgets::row(ui, &t, &trf(lang, "ammo_slot", &[&(slot + 1).to_string()]), |ui| {
                                        let mut cur = setup.ammo[slot].as_ref().map(|a| a.0.clone());
                                        egui::ComboBox::from_id_salt(("ammo", slot)).width(280.0).selected_text(cur.as_deref().map(pretty).unwrap_or_else(|| tr(lang, "none").to_string())).show_ui(ui, |ui| {
                                            ui.selectable_value(&mut cur, None, tr(lang, "none"));
                                            for a in &v.ammo {
                                                ui.selectable_value(&mut cur, Some(a.id.clone()), pretty(&a.id));
                                            }
                                        });
                                        let prev = setup.ammo[slot].as_ref().map(|a| a.1).unwrap_or(20);
                                        setup.ammo[slot] = cur.map(|id| (id, prev));
                                        if let Some((id, n)) = &mut setup.ammo[slot] {
                                            let max = v.ammo.iter().find(|a| &a.id == id).map(|a| a.max).filter(|m| *m > 0).unwrap_or(999);
                                            ui.add(egui::DragValue::new(n).range(1..=max).prefix(format!("{}  ", tr(lang, "count"))));
                                        }
                                    });
                                }
                            }
                        }
                    });
                }
            }

            // map and spawn
            widgets::section(ui, &t, tr(lang, "sec_map"), |ui| {
                let bases: Vec<String> = bases_for(db, setup.kind).map(|b| b.id.clone()).collect();
                if bases.is_empty() {
                    ui.colored_label(t.bad, tr(lang, "no_bases"));
                } else {
                    widgets::row(ui, &t, tr(lang, "map"), |ui| {
                        egui::ComboBox::from_id_salt("base").width(380.0).selected_text(base_label(db, &setup.base, lang, col)).height(420.0).show_ui(ui, |ui| {
                            for b in &bases {
                                ui.selectable_value(&mut setup.base, b.clone(), base_label(db, b, lang, col));
                            }
                        });
                    });
                }
                if matches!(setup.kind, Kind::Air | Kind::Heli) {
                    let forced = mode == Mode::Duel || db.base(&setup.base).is_some_and(|b| b.spawn == Spawn::Air);
                    if forced {
                        setup.air_start = true;
                    }
                    widgets::row(ui, &t, "", |ui| {
                        ui.add_enabled_ui(!forced, |ui| {
                            widgets::segmented(ui, &t, &mut setup.air_start, &[(false, tr(lang, "spawn_base").to_string()), (true, tr(lang, "spawn_air").to_string())]);
                        });
                    });
                    if setup.air_start {
                        widgets::row(ui, &t, tr(lang, "altitude"), |ui| {
                            ui.add(egui::Slider::new(&mut setup.altitude, 100.0..=10000.0).step_by(50.0).suffix(" m"));
                        });
                    }
                }
            });

            // targets / duel / sam
            match mode {
                Mode::Duel => {
                    widgets::section(ui, &t, tr(lang, "sec_duel"), |ui| {
                        if let Some(d) = &mut setup.duel {
                            widgets::row(ui, &t, tr(lang, "duel_enemy"), |ui| {
                                let mut e = Some(d.enemy.clone());
                                unit_picker(ui, "duel_enemy", db, col, &[Kind::Air, Kind::Heli], &mut e, "—", lang);
                                if let Some(e) = e {
                                    d.enemy = e;
                                }
                            });
                            widgets::row(ui, &t, tr(lang, "duel_count"), |ui| {
                                ui.add(egui::Slider::new(&mut d.count, 1..=128));
                            });
                            widgets::row(ui, &t, tr(lang, "duel_skill"), |ui| {
                                widgets::segmented(
                                    ui,
                                    &t,
                                    &mut d.skill,
                                    &AiSkill::ALL.iter().zip(["skill_rookie", "skill_normal", "skill_ace"]).map(|(s, k)| (*s, tr(lang, k).to_string())).collect::<Vec<_>>(),
                                );
                            });
                            widgets::row(ui, &t, tr(lang, "duel_distance"), |ui| {
                                ui.add(egui::Slider::new(&mut d.distance_km, 1.0..=30.0).step_by(0.5).suffix(" km"));
                            });
                            widgets::toggle(ui, &t, &mut d.waves, tr(lang, "duel_waves"));
                        }
                    });
                }
                Mode::Sam => {
                    widgets::section(ui, &t, tr(lang, "sec_sam"), |ui| {
                        let mut site = setup.sam.unwrap_or(SamSite::S300);
                        if widgets::segmented(ui, &t, &mut site, &SamSite::ALL.iter().map(|s| (*s, s.label().to_string())).collect::<Vec<_>>()) {
                            setup.sam = Some(site);
                        }
                        ui.add(egui::Label::new(RichText::new(tr(lang, "sam_note")).font(font(12.5)).color(t.muted)).wrap());
                    });
                }
                _ => {
                    widgets::section(ui, &t, tr(lang, "sec_targets"), |ui| {
                        let tg = &mut setup.targets;
                        let keep = tr(lang, "t_keep");
                        if matches!(setup.kind, Kind::Ground | Kind::Air | Kind::Heli) {
                            widgets::row(ui, &t, tr(lang, "t_ground"), |ui| unit_picker(ui, "t_ground", db, col, &[Kind::Ground], &mut tg.ground, keep, lang));
                        }
                        if setup.kind == Kind::Ground {
                            widgets::row(ui, &t, tr(lang, "t_count"), |ui| {
                                ui.add(egui::Slider::new(&mut tg.ground_count, 0..=8));
                            });
                            widgets::row(ui, &t, tr(lang, "t_yaw"), |ui| {
                                ui.add(egui::Slider::new(&mut tg.ground_yaw, -180.0..=180.0).step_by(15.0).suffix("°"));
                            });
                        }
                        if matches!(setup.kind, Kind::Naval | Kind::Air | Kind::Heli) {
                            widgets::row(ui, &t, tr(lang, "t_naval"), |ui| unit_picker(ui, "t_naval", db, col, &[Kind::Naval], &mut tg.naval, keep, lang));
                        }
                        widgets::row(ui, &t, tr(lang, "t_air"), |ui| unit_picker(ui, "t_air", db, col, &[Kind::Air, Kind::Heli], &mut tg.air, keep, lang));
                        if matches!(setup.kind, Kind::Air | Kind::Heli) {
                            widgets::row(ui, &t, tr(lang, "t_spaa"), |ui| {
                                unit_picker(ui, "t_spaa", db, col, &[Kind::Ground], &mut tg.spaa, tr(lang, "none"), lang);
                                if tg.spaa.is_some() {
                                    if tg.spaa_count == 0 {
                                        tg.spaa_count = 2;
                                    }
                                    ui.add(egui::DragValue::new(&mut tg.spaa_count).range(1..=16).suffix(" ×"));
                                }
                            });
                        }
                        widgets::row(ui, &t, tr(lang, "t_extra_air"), |ui| {
                            unit_picker(ui, "t_extra_air", db, col, &[Kind::Air, Kind::Heli], &mut tg.extra_air, tr(lang, "none"), lang);
                            if tg.extra_air.is_some() {
                                if tg.extra_air_count == 0 {
                                    tg.extra_air_count = 2;
                                }
                                ui.add(egui::DragValue::new(&mut tg.extra_air_count).range(1..=32).suffix(" ×"));
                            }
                        });
                        widgets::toggle(ui, &t, &mut tg.war_mode, tr(lang, "war_mode"));
                    });
                }
            }

            // time and weather
            widgets::section(ui, &t, tr(lang, "sec_env"), |ui| {
                widgets::row(ui, &t, tr(lang, "time"), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for e in ENVIRONMENTS {
                            if widgets::chip(ui, &t, e, setup.environment == *e).clicked() {
                                setup.environment = e.to_string();
                            }
                        }
                    });
                });
                widgets::row(ui, &t, tr(lang, "weather"), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for w in WEATHERS {
                            if widgets::chip(ui, &t, &pretty(w), setup.weather == *w).clicked() {
                                setup.weather = w.to_string();
                            }
                        }
                    });
                });
            });

            // experimental
            widgets::section(ui, &t, tr(lang, "sec_exp"), |ui| {
                ui.add(egui::Label::new(RichText::new(tr(lang, "exp_note")).font(font(12.5)).color(t.muted)).wrap());
                let e = &mut setup.exp;
                widgets::toggle(ui, &t, &mut e.all_mods, tr(lang, "exp_all_mods"));
                widgets::toggle(ui, &t, &mut e.immortal, tr(lang, "exp_immortal"));
                widgets::toggle(ui, &t, &mut e.aced_crew, tr(lang, "exp_aced"));
                widgets::toggle(ui, &t, &mut e.unlimited_ammo, tr(lang, "exp_unl_ammo"));
                widgets::toggle(ui, &t, &mut e.unlimited_fuel, tr(lang, "exp_unl_fuel"));
                ui.horizontal(|ui| {
                    let mut on = e.rearm_speed.is_some();
                    if widgets::toggle(ui, &t, &mut on, tr(lang, "exp_rearm")).changed() {
                        e.rearm_speed = on.then_some(6.0);
                    }
                    if let Some(k) = &mut e.rearm_speed {
                        ui.add(egui::Slider::new(k, 0.5..=100.0).logarithmic(true).suffix("×"));
                    }
                });
                widgets::toggle(ui, &t, &mut e.keep_testflight_type, tr(lang, "exp_keep_type"));
            });
            ui.add_space(8.0);
        });
    }

    fn action_bar(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let lang = self.lang();
        let setup = self.current_setup();
        let has_vehicle = self.db().vehicle(&setup.vehicle).is_some();
        let dir_ok = self.st.missions_dir().is_ok();
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            widgets::icon(ui, Icon::Folder, 16.0, t.muted);
            ui.label(RichText::new(setup.file_name()).font(egui::FontId::monospace(13.0)).color(t.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = tr(lang, "apply");
                let hint = if !has_vehicle {
                    tr(lang, "no_vehicle")
                } else if self.st.client == Client::Dev {
                    tr(lang, "folder_bad_dev")
                } else {
                    tr(lang, "folder_bad")
                };
                let apply = widgets::primary_button(ui, &t, label, has_vehicle && dir_ok, vec2(170.0, 42.0));
                let apply = if has_vehicle && dir_ok { apply } else { apply.on_hover_text(hint) };
                if apply.clicked() {
                    let db = self.dbs[cidx(self.st.client)].as_ref().expect("loaded");
                    match self.st.apply(&self.data_dir, db, &setup) {
                        Ok(c) => {
                            self.toast(ToastKind::Ok, trf(lang, "applied", &[&c.file_name]));
                            for w in c.warnings {
                                self.toast(ToastKind::Warn, w);
                            }
                        }
                        Err(e) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
                    }
                    self.save_state();
                }
                if widgets::ghost_button(ui, &t, Some(Icon::Undo), tr(lang, "undo")).clicked() {
                    match self.st.undo() {
                        Ok(Some(f)) => self.toast(ToastKind::Info, trf(lang, "undone", &[&f])),
                        Ok(None) => self.toast(ToastKind::Info, tr(lang, "nothing_undo")),
                        Err(e) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
                    }
                    self.save_state();
                }
                if widgets::ghost_button(ui, &t, Some(Icon::Share), tr(lang, "share")).clicked() {
                    ui.ctx().copy_text(share::encode(&setup));
                    self.toast(ToastKind::Info, tr(lang, "copied"));
                }
                if widgets::ghost_button(ui, &t, Some(Icon::Bookmark), tr(lang, "presets_btn")).clicked() {
                    self.presets_open = !self.presets_open;
                }
            });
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
        if !s.vehicle.is_empty() && self.db().vehicle(&s.vehicle).is_none() {
            let lang = self.lang();
            self.toast(ToastKind::Warn, trf(lang, "error", &[&format!("'{}' is not in the current vehicle data", s.vehicle)]));
        }
        self.st.setups.insert(Self::setup_key(self.st.client, mode), s);
        self.mode = mode;
        self.save_state();
    }

    fn presets_window(&mut self, ctx: &egui::Context) {
        if !self.presets_open {
            return;
        }
        let t = self.t();
        let lang = self.lang();
        let setup = self.current_setup();
        let mut open = true;
        let mut load = None;
        let mut delete = None;
        egui::Window::new(tr(lang, "presets")).open(&mut open).resizable(false).default_width(420.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.preset_name).hint_text(tr(lang, "preset_name")).desired_width(260.0));
                if widgets::primary_button(ui, &t, tr(lang, "save"), !self.preset_name.trim().is_empty(), vec2(100.0, 32.0)).clicked() {
                    let name = self.preset_name.trim().to_string();
                    self.st.presets.retain(|(n, _)| n != &name);
                    self.st.presets.push((name, setup.clone()));
                    self.preset_name.clear();
                    self.save_state();
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (i, (name, s)) in self.st.presets.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name).font(font_sb(14.0)));
                        ui.label(RichText::new(format!("{:?}", s.kind)).font(font(12.0)).color(t.faint));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(tr(lang, "delete")).clicked() {
                                delete = Some(i);
                            }
                            if ui.small_button(tr(lang, "load")).clicked() {
                                load = Some(i);
                            }
                        });
                    });
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.import_code).hint_text("WTD1-…").desired_width(260.0));
                if ui.button(tr(lang, "import_code")).clicked() {
                    match share::decode(&self.import_code) {
                        Ok(s) => {
                            self.import_code.clear();
                            load = None;
                            self.load_setup(s);
                        }
                        Err(e) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
                    }
                }
            });
        });
        if let Some(i) = load {
            let s = self.st.presets[i].1.clone();
            self.load_setup(s);
        }
        if let Some(i) = delete {
            self.st.presets.remove(i);
            self.save_state();
        }
        self.presets_open = open;
    }

    fn folder_row(&mut self, ui: &mut egui::Ui, c: Client) {
        let lang = self.lang();
        let t = self.t();
        let mut path = self.st.wt_dir_for(c).map(|p| p.display().to_string()).unwrap_or_default();
        ui.horizontal(|ui| {
            if ui.add(egui::TextEdit::singleline(&mut path).desired_width(380.0)).changed() {
                self.st.set_wt_dir(c, if path.trim().is_empty() { None } else { Some(PathBuf::from(path.trim())) });
                self.save_state();
            }
            if c == Client::Live && ui.button(tr(lang, "detect")).clicked() {
                match paths::detect_wt().into_iter().next() {
                    Some(p) => {
                        self.st.set_wt_dir(c, Some(p));
                        self.save_state();
                    }
                    None => self.toast(ToastKind::Warn, tr(lang, "folder_bad")),
                }
            }
            #[cfg(windows)]
            if ui.button(tr(lang, "browse")).clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    self.st.set_wt_dir(c, Some(p));
                    self.save_state();
                }
            }
        });
        match self.st.missions_dir_for(c) {
            Ok(d) => ui.label(RichText::new(format!("{}: {}", tr(lang, "folder_ok"), d.display())).font(font(12.5)).color(t.good)),
            Err(e) => ui.label(RichText::new(e).font(font(12.5)).color(t.bad)),
        };
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let lang = self.lang();
        let t = self.t();
        let mut open = self.settings_open;
        let max_h = (ctx.content_rect().height() - 90.0).max(300.0);
        egui::Window::new(tr(lang, "settings")).open(&mut open).resizable(false).default_width(600.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().min_scrolled_height(max_h.min(720.0)).max_height(max_h).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(RichText::new(tr(lang, "wt_folder")).font(font_sb(15.0)));
                self.folder_row(ui, Client::Live);
                ui.label(RichText::new(tr(lang, "wt_folder_dev")).font(font_sb(15.0)));
                self.folder_row(ui, Client::Dev);
                ui.separator();

                ui.label(RichText::new(tr(lang, "style")).font(font_sb(15.0)));
                let mut style = self.st.style;
                if widgets::segmented(ui, &t, &mut style, &theme::STYLES.iter().enumerate().map(|(i, s)| (i, s.to_string())).collect::<Vec<_>>()) {
                    self.st.style = style;
                    self.save_state();
                }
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
                                Err(e) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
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

                ui.label(RichText::new(tr(lang, "data")).font(font_sb(15.0)));
                let db_ver = self.db().game_version.clone();
                let db_src = self.db().source.clone();
                ui.label(RichText::new(trf(lang, "data_info", &[&db_ver, &db_src])).font(font(13.0)).color(t.muted));
                if let Some(v) = &self.versions {
                    let none = "—".to_string();
                    ui.label(RichText::new(trf(lang, "newest", &[v.live.as_ref().unwrap_or(&none), v.dev.as_ref().unwrap_or(&none)])).font(font(13.0)).color(t.muted));
                }
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "force_tag"));
                    let field = match self.st.client {
                        Client::Live => &mut self.st.data_ref_live,
                        Client::Dev => &mut self.st.data_ref_dev,
                    };
                    ui.add(egui::TextEdit::singleline(field).desired_width(110.0).hint_text("2.62.0.21"));
                });
                ui.horizontal(|ui| {
                    if ui.add_enabled(self.job.is_none(), egui::Button::new(tr(lang, "update_data"))).clicked() {
                        self.update_data(ui.ctx());
                    }
                    if ui.button(tr(lang, "reset_data")).clicked() {
                        let c = self.st.client;
                        let _ = std::fs::remove_file(self.data_dir.join(c.db_cache()));
                        self.dbs[cidx(c)] = Some(builtin(c));
                        self.filter_key = FilterKey::default();
                    }
                    if ui.button(tr(lang, "repair")).clicked() {
                        let db = self.dbs[cidx(self.st.client)].as_ref().expect("loaded");
                        match self.st.repair(db) {
                            Ok((n, errs)) => {
                                self.toast(ToastKind::Ok, trf(lang, "repaired", &[&n.to_string()]));
                                for e in errs {
                                    self.toast(ToastKind::Warn, e);
                                }
                            }
                            Err(e) => self.toast(ToastKind::Err, trf(lang, "error", &[&e])),
                        }
                    }
                });
                ui.separator();

                ui.label(RichText::new(tr(lang, "app_update")).font(font_sb(15.0)));
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.st.update_repo).desired_width(220.0));
                    if ui.add_enabled(self.job.is_none(), egui::Button::new(tr(lang, "check_updates"))).clicked() {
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
                if ui.button(RichText::new(tr(lang, "uninstall")).color(t.bad)).clicked() {
                    self.confirm_uninstall = true;
                }
            });
        });
        self.settings_open = open;
    }

    fn uninstall_window(&mut self, ctx: &egui::Context) {
        if !self.confirm_uninstall {
            return;
        }
        let lang = self.lang();
        let t = self.t();
        egui::Window::new(tr(lang, "uninstall")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(tr(lang, "uninstall_q"));
            for f in self.st.owned_files() {
                ui.monospace(f.display().to_string());
            }
            ui.monospace(self.data_dir.display().to_string());
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr(lang, "yes_remove")).color(t.bad)).clicked() {
                    match store::uninstall(&self.st, &self.data_dir, true) {
                        Ok(()) => std::process::exit(0),
                        Err(e) => {
                            self.toast(ToastKind::Err, trf(lang, "error", &[&e]));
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

fn builtin_version(c: Client) -> String {
    builtin(c).game_version
}

impl eframe::App for WtdApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.style_applied != Some(self.st.style) {
            theme::apply_style(&ctx, self.st.style);
            self.style_applied = Some(self.st.style);
        }
        let now = ctx.input(|i| i.time);
        for m in &mut self.toasts {
            if m.born.is_nan() || m.born == 0.0 {
                m.born = now;
            }
        }
        self.images.pump(&ctx);
        self.poll_jobs(&ctx);
        let t = self.t();
        egui::Panel::top("top")
            .frame(egui::Frame::new().fill(t.surface).inner_margin(egui::Margin::symmetric(16, 8)))
            .show_separator_line(false)
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::left("nav")
            .exact_size(214.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(t.surface).inner_margin(egui::Margin::same(12)))
            .show(ui, |ui| self.nav(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(t.bg)).show(ui, |ui| {
            if let Some(bg) = &self.bg {
                theme::paint_background(ui.painter(), ui.max_rect(), bg, self.st.background_dim);
            }
            egui::Panel::left("browser")
                .resizable(true)
                .default_size(430.0)
                .size_range(340.0..=620.0)
                .show_separator_line(false)
                .frame(egui::Frame::new().inner_margin(egui::Margin { left: 16, right: 8, top: 16, bottom: 0 }))
                .show(ui, |ui| self.browser(ui));
            egui::Panel::bottom("actions")
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(t.surface).inner_margin(egui::Margin::symmetric(18, 10)))
                .show(ui, |ui| self.action_bar(ui));
            egui::CentralPanel::default()
                .frame(egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 16, top: 16, bottom: 8 }))
                .show(ui, |ui| self.setup_column(ui));
        });
        if self.settings_open {
            self.settings_window(&ctx);
        }
        self.presets_window(&ctx);
        self.uninstall_window(&ctx);
        widgets::toasts(&ctx, &t, &mut self.toasts, 78.0);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.st.save(&self.data_dir);
    }
}
