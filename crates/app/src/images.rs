//! Vehicle pictures, fetched on demand from the datamine and cached on disk.
//!
//! Sources (datamine paths, file names are the unit id in lower case):
//! - `tex.vromfs.bin_u/{tanks,aircrafts,ships}/<id>.png`  512×256 render
//! - `atlases.vromfs.bin_u/units/<id>.png`                 68×68 icon (fallback)

use crate::net;
use eframe::egui;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use wtd_core::db::{Kind, Vehicle};

const WORKERS: usize = 4;
const MAX_TEXTURES: usize = 160;

enum Slot {
    Loading,
    Ready { tex: egui::TextureHandle, used: u64 },
    Missing,
}

struct Request {
    key: String,
    urls: Vec<String>,
    file: PathBuf,
    miss: PathBuf,
}

struct Done {
    key: String,
    image: Option<egui::ColorImage>,
}

pub struct Images {
    slots: HashMap<String, Slot>,
    tx: Sender<Request>,
    rx: Receiver<Done>,
    dir: PathBuf,
    frame: u64,
}

fn folder(kind: Kind) -> &'static str {
    match kind {
        Kind::Ground => "tanks",
        Kind::Naval => "ships",
        Kind::Air | Kind::Heli => "aircrafts",
    }
}

fn decode(bytes: &[u8]) -> Option<egui::ColorImage> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    let img = if img.width() > 512 || img.height() > 512 { img.thumbnail(512, 512) } else { img };
    let rgba = img.to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

fn work(req: Request, agent: &ureq::Agent) -> Option<egui::ColorImage> {
    if let Ok(bytes) = std::fs::read(&req.file) {
        if let Some(img) = decode(&bytes) {
            return Some(img);
        }
    }
    if req.miss.exists() {
        return None;
    }
    let mut not_found = 0;
    for url in &req.urls {
        match net::get(agent, url, 4 << 20) {
            Ok(bytes) => {
                if let Some(img) = decode(&bytes) {
                    if let Some(p) = req.file.parent() {
                        let _ = std::fs::create_dir_all(p);
                    }
                    let _ = std::fs::write(&req.file, &bytes);
                    return Some(img);
                }
            }
            Err(e) if e.contains("404") => not_found += 1,
            Err(_) => {}
        }
    }
    // Remember a picture that does not exist; network errors are retried next start.
    if not_found == req.urls.len() {
        if let Some(p) = req.miss.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&req.miss, b"");
    }
    None
}

impl Images {
    pub fn new(ctx: &egui::Context, dir: PathBuf) -> Self {
        let (tx, req_rx) = mpsc::channel::<Request>();
        let (done_tx, rx) = mpsc::channel::<Done>();
        let req_rx = Arc::new(Mutex::new(req_rx));
        for _ in 0..WORKERS {
            let req_rx = Arc::clone(&req_rx);
            let done_tx = done_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let agent = net::agent();
                loop {
                    let req = match req_rx.lock() {
                        Ok(r) => r.recv(),
                        Err(_) => return,
                    };
                    let Ok(req) = req else { return };
                    let key = req.key.clone();
                    let image = work(req, &agent);
                    if done_tx.send(Done { key, image }).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
        }
        Images { slots: HashMap::new(), tx, rx, dir, frame: 0 }
    }

    /// Call once per frame: turns finished downloads into textures and evicts old ones.
    pub fn pump(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        while let Ok(done) = self.rx.try_recv() {
            let slot = match done.image {
                Some(img) => Slot::Ready { tex: ctx.load_texture(format!("veh:{}", done.key), img, egui::TextureOptions::LINEAR), used: self.frame },
                None => Slot::Missing,
            };
            self.slots.insert(done.key, slot);
        }
        let ready = self.slots.values().filter(|s| matches!(s, Slot::Ready { .. })).count();
        if ready > MAX_TEXTURES {
            let mut ages: Vec<(u64, String)> = self
                .slots
                .iter()
                .filter_map(|(k, s)| match s {
                    Slot::Ready { used, .. } => Some((*used, k.clone())),
                    _ => None,
                })
                .collect();
            ages.sort();
            for (_, k) in ages.into_iter().take(ready - MAX_TEXTURES) {
                self.slots.remove(&k);
            }
        }
    }

    /// Texture for a vehicle, requesting it if needed. `git_ref` is the datamine tag of the data in use.
    pub fn get(&mut self, v: &Vehicle, git_ref: &str) -> Option<egui::TextureHandle> {
        let key = v.id.to_lowercase();
        match self.slots.get_mut(&key) {
            Some(Slot::Ready { tex, used }) => {
                *used = self.frame;
                return Some(tex.clone());
            }
            Some(_) => return None,
            None => {}
        }
        let r = if net::valid_ref(git_ref) { git_ref } else { "master" };
        let urls = vec![
            format!("{}/{r}/tex.vromfs.bin_u/{}/{key}.png", net::DATAMINE_RAW, folder(v.kind)),
            format!("{}/{r}/atlases.vromfs.bin_u/units/{key}.png", net::DATAMINE_RAW),
        ];
        let safe: String = key.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
        let req = Request { key: key.clone(), urls, file: self.dir.join(format!("{safe}.png")), miss: self.dir.join(format!("{safe}.miss")) };
        if self.tx.send(req).is_ok() {
            self.slots.insert(key, Slot::Loading);
        }
        None
    }
}
