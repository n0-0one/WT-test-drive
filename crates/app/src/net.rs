//! Network: vehicle data refresh from the public datamine and app self-update
//! from GitHub releases. Runs on worker threads; nothing here touches the UI.

use std::path::Path;
use std::time::Duration;
use wtd_core::datamine::{self, Source};
use wtd_core::db::Db;

const DATAMINE_RAW: &str = "https://raw.githubusercontent.com/gszabi99/War-Thunder-Datamine";
const MAX_FILE: u64 = 128 << 20;

fn agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(180)))
        .user_agent(concat!("wt-test-drive/", env!("CARGO_PKG_VERSION")))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .into()
}

fn get(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut resp = agent.get(url).call().map_err(|e| format!("{url}: {e}"))?;
    resp.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| format!("{url}: {e}"))
}

/// Datamine ref names are branch names, tags like `2.61.0.65` or commit hashes.
pub fn valid_ref(r: &str) -> bool {
    !r.is_empty() && r.len() <= 64 && r.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

struct HttpSource {
    agent: ureq::Agent,
    git_ref: String,
}

impl Source for HttpSource {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        get(&self.agent, &format!("{DATAMINE_RAW}/{}/{path}", self.git_ref), MAX_FILE)
    }
    fn describe(&self) -> String {
        format!("gszabi99/War-Thunder-Datamine@{}", self.git_ref)
    }
}

/// Rebuild the database from the public datamine at `git_ref` and cache it.
pub fn refresh_data(git_ref: &str, cache: &Path) -> Result<Db, String> {
    if !valid_ref(git_ref) {
        return Err(format!("'{git_ref}' is not a valid branch or tag name"));
    }
    let src = HttpSource { agent: agent(), git_ref: git_ref.to_string() };
    let (db, report) = datamine::build(&src, &src.describe())?;
    if db.bases.is_empty() {
        return Err(format!("no base missions could be read: {}", report.skipped_bases.join("; ")));
    }
    crate::store::write_atomic(cache, &db.to_bytes()).map_err(|e| format!("saving {}: {e}", cache.display()))?;
    Ok(db)
}

#[derive(Debug, Clone)]
pub struct Release {
    pub version: String,
    pub asset_url: Option<String>,
    pub page: String,
}

pub fn parse_version(v: &str) -> Option<(u32, u32, u32)> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let core = v.split(['-', '+']).next()?;
    let mut it = core.split('.').map(|x| x.parse::<u32>().ok());
    Some((it.next()??, it.next().flatten().unwrap_or(0), it.next().flatten().unwrap_or(0)))
}

pub fn check_release(repo: &str) -> Result<Release, String> {
    if repo.split('/').count() != 2 || !repo.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.')) {
        return Err(format!("'{repo}' is not an owner/repo name"));
    }
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let body = get(&agent(), &url, 4 << 20)?;
    let j: serde_json::Value = serde_json::from_slice(&body).map_err(|e| format!("release info: {e}"))?;
    let tag = j.get("tag_name").and_then(|t| t.as_str()).ok_or("release has no tag")?.to_string();
    let asset_url = j
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|a| {
            a.iter().find(|x| {
                x.get("name").and_then(|n| n.as_str()).is_some_and(|n| n.eq_ignore_ascii_case("wt-test-drive.exe"))
            })
        })
        .and_then(|x| x.get("browser_download_url"))
        .and_then(|u| u.as_str())
        .map(str::to_string);
    let page = j.get("html_url").and_then(|u| u.as_str()).unwrap_or("").to_string();
    Ok(Release { version: tag, asset_url, page })
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    matches!((parse_version(remote), parse_version(local)), (Some(r), Some(l)) if r > l)
}

/// Download the new exe next to the running one, swap them, and start the new one.
#[cfg(windows)]
pub fn install_release(rel: &Release) -> Result<(), String> {
    let url = rel.asset_url.as_ref().ok_or("the release has no wt-test-drive.exe asset")?;
    let bytes = get(&agent(), url, 64 << 20)?;
    // A Windows PE starts with "MZ"; refuse anything else.
    if bytes.len() < 1024 || &bytes[..2] != b"MZ" {
        return Err("downloaded file is not a Windows executable".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let new = exe.with_extension("new");
    let old = exe.with_extension("old");
    std::fs::write(&new, &bytes).map_err(|e| format!("writing {}: {e}", new.display()))?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(|e| format!("moving {}: {e}", exe.display()))?;
    if let Err(e) = std::fs::rename(&new, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(format!("installing update: {e}"));
    }
    std::process::Command::new(&exe).spawn().map_err(|e| format!("starting new version: {e}"))?;
    std::process::exit(0);
}

#[cfg(not(windows))]
pub fn install_release(_rel: &Release) -> Result<(), String> {
    Err("self-update is only available in the Windows build".into())
}

/// Remove the previous exe left by an update (it was still running during the swap).
pub fn cleanup_old_exe() {
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("old");
        if old.is_file() {
            let _ = std::fs::remove_file(old);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_refs() {
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(is_newer("1.0", "0.9.9"));
        assert_eq!(parse_version("v1.2.3-beta"), Some((1, 2, 3)));
        assert!(valid_ref("master") && valid_ref("2.61.0.65"));
        assert!(!valid_ref("../etc") && !valid_ref("a b") && !valid_ref(""));
    }
}
