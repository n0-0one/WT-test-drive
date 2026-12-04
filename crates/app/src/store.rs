//! Persistent state (settings, presets, last setups, apply journal) and the
//! file operations: apply with backup, undo, repair and uninstall.

use crate::paths;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use wtd_core::db::Db;
use wtd_core::mission::{compose, Composed, Setup, FILE_PREFIX};

pub const STATE_FILE: &str = "state.json";
/// Pre-0.2 single cache file; removed on start.
pub const OLD_DB_CACHE: &str = "wtd.db";

/// Which game client the missions and vehicle data are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Client {
    #[default]
    Live,
    /// The separate Dev Server client Gaijin publishes for major update tests.
    Dev,
}

impl Client {
    pub fn key(self) -> &'static str {
        match self {
            Client::Live => "live",
            Client::Dev => "dev",
        }
    }
    pub fn db_cache(self) -> String {
        format!("wtd-{}.db", self.key())
    }
}
const BACKUPS: &str = "backups";
const MAX_JOURNAL: usize = 30;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JournalEntry {
    /// File name inside UserMissions.
    pub file: String,
    /// Absolute path of the UserMissions folder used.
    pub dir: PathBuf,
    /// Backup of the previous content, if the file existed.
    pub backup: Option<PathBuf>,
    pub time: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub lang: usize,
    pub style: usize,
    pub client: Client,
    /// Live client install folder.
    pub wt_dir: Option<PathBuf>,
    /// Dev Server client install folder.
    pub wt_dir_dev: Option<PathBuf>,
    pub background: Option<PathBuf>,
    pub background_dim: f32,
    /// GitHub `owner/repo` that publishes app releases.
    pub update_repo: String,
    /// Datamine tag forced for "Update vehicle data" (empty = newest for the client).
    pub data_ref_live: String,
    pub data_ref_dev: String,
    /// Current setup per UI mode.
    pub setups: BTreeMap<String, Setup>,
    pub presets: Vec<(String, Setup)>,
    /// Last applied setup per mission file (used by Repair), live client.
    pub applied: BTreeMap<String, Setup>,
    /// Same for the Dev Server client.
    pub applied_dev: BTreeMap<String, Setup>,
    pub journal: Vec<JournalEntry>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            lang: 0,
            style: 0,
            client: Client::Live,
            wt_dir: None,
            wt_dir_dev: None,
            background: None,
            background_dim: 0.6,
            update_repo: "n0-0one/WT-test-drive".into(),
            data_ref_live: String::new(),
            data_ref_dev: String::new(),
            setups: BTreeMap::new(),
            presets: Vec::new(),
            applied: BTreeMap::new(),
            applied_dev: BTreeMap::new(),
            journal: Vec::new(),
        }
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Write via a temporary file and rename, so a crash never leaves a half-written file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp~");
    std::fs::write(&tmp, bytes)?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    std::fs::rename(&tmp, path)
}

impl State {
    pub fn load(dir: &Path) -> State {
        std::fs::read(dir.join(STATE_FILE))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        write_atomic(&dir.join(STATE_FILE), &json).map_err(|e| format!("saving settings: {e}"))
    }

    pub fn wt_dir_for(&self, c: Client) -> Option<&PathBuf> {
        match c {
            Client::Live => self.wt_dir.as_ref(),
            Client::Dev => self.wt_dir_dev.as_ref(),
        }
    }

    pub fn set_wt_dir(&mut self, c: Client, p: Option<PathBuf>) {
        match c {
            Client::Live => self.wt_dir = p,
            Client::Dev => self.wt_dir_dev = p,
        }
    }

    fn applied_mut(&mut self) -> &mut BTreeMap<String, Setup> {
        match self.client {
            Client::Live => &mut self.applied,
            Client::Dev => &mut self.applied_dev,
        }
    }

    pub fn missions_dir(&self) -> Result<PathBuf, String> {
        self.missions_dir_for(self.client)
    }

    pub fn missions_dir_for(&self, c: Client) -> Result<PathBuf, String> {
        let wt = self.wt_dir_for(c).ok_or(match c {
            Client::Live => "War Thunder folder is not set",
            Client::Dev => "War Thunder Dev Server folder is not set",
        })?;
        if !paths::is_wt_dir(wt) {
            return Err(format!("{} does not look like a War Thunder folder (no aces.vromfs.bin)", wt.display()));
        }
        Ok(paths::user_missions(wt))
    }

    /// Compose and write one mission, backing up the previous file.
    pub fn apply(&mut self, data_dir: &Path, db: &Db, setup: &Setup) -> Result<Composed, String> {
        let composed = compose(db, setup)?;
        debug_assert!(composed.file_name.starts_with(FILE_PREFIX));
        let dir = self.missions_dir()?;
        let target = dir.join(&composed.file_name);
        let backup = if target.is_file() {
            let b = data_dir.join(BACKUPS).join(format!("{}_{}", now(), composed.file_name));
            std::fs::create_dir_all(data_dir.join(BACKUPS)).map_err(|e| format!("creating backup folder: {e}"))?;
            std::fs::copy(&target, &b).map_err(|e| format!("backing up {}: {e}", target.display()))?;
            Some(b)
        } else {
            None
        };
        write_atomic(&target, composed.text.as_bytes()).map_err(|e| format!("writing {}: {e}", target.display()))?;
        self.journal.push(JournalEntry { file: composed.file_name.clone(), dir, backup, time: now() });
        while self.journal.len() > MAX_JOURNAL {
            let old = self.journal.remove(0);
            if let Some(b) = old.backup {
                let _ = std::fs::remove_file(b);
            }
        }
        self.applied_mut().insert(composed.file_name.clone(), setup.clone());
        Ok(composed)
    }

    /// Restore the state before the last apply. Returns the file name.
    pub fn undo(&mut self) -> Result<Option<String>, String> {
        let Some(e) = self.journal.pop() else { return Ok(None) };
        let target = e.dir.join(&e.file);
        match &e.backup {
            Some(b) => {
                let bytes = std::fs::read(b).map_err(|err| format!("reading backup {}: {err}", b.display()))?;
                write_atomic(&target, &bytes).map_err(|err| format!("restoring {}: {err}", target.display()))?;
                let _ = std::fs::remove_file(b);
            }
            None => {
                if target.is_file() {
                    std::fs::remove_file(&target).map_err(|err| format!("removing {}: {err}", target.display()))?;
                }
                let dir = e.dir.clone();
                for c in [Client::Live, Client::Dev] {
                    if self.missions_dir_for(c).is_ok_and(|d| d == dir) {
                        match c {
                            Client::Live => self.applied.remove(&e.file),
                            Client::Dev => self.applied_dev.remove(&e.file),
                        };
                    }
                }
            }
        }
        Ok(Some(e.file))
    }

    /// Rewrite every mission this app applied, from the remembered setups.
    pub fn repair(&self, db: &Db) -> Result<(usize, Vec<String>), String> {
        let dir = self.missions_dir()?;
        let mut n = 0;
        let mut errors = Vec::new();
        let applied = match self.client {
            Client::Live => &self.applied,
            Client::Dev => &self.applied_dev,
        };
        for (file, setup) in applied {
            match compose(db, setup) {
                Ok(c) => match write_atomic(&dir.join(file), c.text.as_bytes()) {
                    Ok(()) => n += 1,
                    Err(e) => errors.push(format!("{file}: {e}")),
                },
                Err(e) => errors.push(format!("{file}: {e}")),
            }
        }
        Ok((n, errors))
    }

    /// Every mission file this app may have written, across every UserMissions folder it used.
    pub fn owned_files(&self) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = self.journal.iter().map(|e| e.dir.clone()).collect();
        for c in [Client::Live, Client::Dev] {
            if let Ok(d) = self.missions_dir_for(c) {
                dirs.push(d);
            }
        }
        dirs.sort();
        dirs.dedup();
        let mut names: Vec<String> = self.applied.keys().chain(self.applied_dev.keys()).cloned().collect();
        names.extend(self.journal.iter().map(|e| e.file.clone()));
        names.sort();
        names.dedup();
        let mut out = Vec::new();
        for d in &dirs {
            for n in &names {
                // Only ever touch our own prefixed files.
                if n.starts_with(FILE_PREFIX) && !n.contains(['/', '\\']) {
                    let p = d.join(n);
                    if p.is_file() {
                        out.push(p);
                    }
                }
            }
        }
        out
    }
}

/// Remove mission files, the data folder and, when `delete_exe` is set (Windows), the executable.
pub fn uninstall(state: &State, data_dir: &Path, delete_exe: bool) -> Result<(), String> {
    for f in state.owned_files() {
        std::fs::remove_file(&f).map_err(|e| format!("removing {}: {e}", f.display()))?;
    }
    if data_dir.exists() {
        std::fs::remove_dir_all(data_dir).map_err(|e| format!("removing {}: {e}", data_dir.display()))?;
    }
    if delete_exe {
        schedule_self_delete()?;
    }
    Ok(())
}

#[cfg(windows)]
fn schedule_self_delete() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let old = exe.with_extension("old");
    // The running exe cannot delete itself; a detached cmd waits for it to exit, then deletes it.
    let script = format!(
        "ping 127.0.0.1 -n 3 > nul & del /f /q \"{}\" & del /f /q \"{}\"",
        exe.display(),
        old.display()
    );
    std::process::Command::new("cmd.exe")
        .args(["/C", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("scheduling removal of {}: {e}", exe.display()))?;
    Ok(())
}

#[cfg(not(windows))]
fn schedule_self_delete() -> Result<(), String> {
    // Portable builds on other systems: the user deletes the binary.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wtd_core::db::{BaseMission, Kind, Spawn, Vehicle, SCHEMA};

    fn db() -> Db {
        let base = "mission_settings{\n  player{\n    wing:t=\"p\"\n  }\n  mission{\n    level:t=\"levels/x.bin\"\n    type:t=\"testFlight\"\n  }\n}\nunits{\n  tankModels{\n    name:t=\"p\"\n    tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [0, 0, 0]]\n    unit_class:t=\"a\"\n    props{\n      army:i=1\n    }\n  }\n}\n";
        Db {
            schema: SCHEMA,
            vehicles: vec![Vehicle {
                id: "a".into(),
                kind: Kind::Ground,
                class: String::new(),
                country: String::new(),
                rank: 1,
                er: [0; 3],
                shop: true,
                ai_only: false,
                presets: vec![],
                ammo: vec![],
                name: vec![],
            }],
            bases: vec![BaseMission { id: "b".into(), path: "p".into(), kind: Kind::Ground, level: "x".into(), spawn: Spawn::Ground, player: "p".into(), blk: base.into() }],
            ..Default::default()
        }
    }

    #[test]
    fn apply_undo_repair_uninstall() {
        let root = std::env::temp_dir().join(format!("wtd-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let wt = root.join("War Thunder");
        let data = root.join("data");
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::write(wt.join("aces.vromfs.bin"), b"x").unwrap();
        let db = db();
        let mut st = State { wt_dir: Some(wt.clone()), ..Default::default() };
        let setup = Setup { vehicle: "a".into(), base: "b".into(), ..Default::default() };
        let target = wt.join("UserMissions").join("wtd_ground.blk");

        st.apply(&data, &db, &setup).unwrap();
        let first = std::fs::read_to_string(&target).unwrap();
        let mut s2 = setup.clone();
        s2.weather = "rain".into();
        st.apply(&data, &db, &s2).unwrap();
        assert!(std::fs::read_to_string(&target).unwrap().contains("rain"));
        assert_eq!(st.undo().unwrap().as_deref(), Some("wtd_ground.blk"));
        assert_eq!(std::fs::read_to_string(&target).unwrap(), first, "previous content restored");
        assert_eq!(st.undo().unwrap().as_deref(), Some("wtd_ground.blk"));
        assert!(!target.exists(), "first apply undone removes the file");
        assert_eq!(st.undo().unwrap(), None);

        st.apply(&data, &db, &setup).unwrap();
        std::fs::remove_file(&target).unwrap();
        assert_eq!(st.repair(&db).unwrap().0, 1);
        assert!(target.exists());

        st.save(&data).unwrap();
        std::fs::write(wt.join("UserMissions").join("someone_else.blk"), b"keep").unwrap();
        uninstall(&st, &data, false).unwrap();
        assert!(!target.exists());
        assert!(!data.exists());
        assert!(wt.join("UserMissions").join("someone_else.blk").exists(), "foreign files untouched");
        let _ = std::fs::remove_dir_all(&root);
    }
}
