//! Builds `assets/wtd.db` from a local War Thunder datamine checkout.
//!
//! usage: wtd-datagen <datamine-root> <out-file> [source-label]

use wtd_core::datamine::{build, LocalDir};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: wtd-datagen <datamine-root> <out-file> [source-label]");
        std::process::exit(2);
    }
    let root = std::path::PathBuf::from(&args[1]);
    let label = args.get(3).cloned().unwrap_or_else(|| root.display().to_string());
    match build(&LocalDir(root), &label) {
        Ok((db, report)) => {
            let bytes = db.to_bytes();
            if let Err(e) = std::fs::write(&args[2], &bytes) {
                eprintln!("write {}: {e}", args[2]);
                std::process::exit(1);
            }
            let by_kind = |k| db.vehicles.iter().filter(|v| v.kind == k && !v.ai_only).count();
            println!(
                "datamine {} -> {} ({} bytes): {} units ({} ground, {} naval, {} air, {} heli, {} AI-only), {} bases, {} languages",
                db.game_version,
                args[2],
                bytes.len(),
                report.vehicles,
                by_kind(wtd_core::db::Kind::Ground),
                by_kind(wtd_core::db::Kind::Naval),
                by_kind(wtd_core::db::Kind::Air),
                by_kind(wtd_core::db::Kind::Heli),
                db.vehicles.iter().filter(|v| v.ai_only).count(),
                report.bases,
                db.langs.len()
            );
            for s in &report.skipped_bases {
                println!("skipped base: {s}");
            }
        }
        Err(e) => {
            eprintln!("build failed: {e}");
            std::process::exit(1);
        }
    }
}
