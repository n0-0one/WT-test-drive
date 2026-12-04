//! App data location and War Thunder install detection.

use std::path::{Path, PathBuf};

/// Everything the app stores lives under this one folder, so uninstall can remove it whole.
/// Windows: `%LOCALAPPDATA%\WTTestDrive`; elsewhere `$XDG_DATA_HOME/wt-test-drive`.
pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(d) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(d).join("WTTestDrive");
        }
    }
    if let Some(d) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(d).join("wt-test-drive");
    }
    if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h).join(".local/share/wt-test-drive");
    }
    PathBuf::from("wt-test-drive-data")
}

/// A War Thunder install has `aces.vromfs.bin` in its root (the datamine's
/// `aces.vromfs.bin_u` folder is that archive unpacked).
pub fn is_wt_dir(p: &Path) -> bool {
    p.join("aces.vromfs.bin").is_file()
}

pub fn user_missions(wt: &Path) -> PathBuf {
    wt.join("UserMissions")
}

/// Candidate install folders, best first. Only folders that pass `is_wt_dir`.
pub fn detect_wt() -> Vec<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        for lib in steam_libraries() {
            c.push(lib.join("steamapps").join("common").join("War Thunder"));
        }
        if let Some(l) = std::env::var_os("LOCALAPPDATA") {
            // Gaijin launcher default install location.
            c.push(PathBuf::from(l).join("WarThunder"));
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(h) = std::env::var_os("HOME") {
            let h = PathBuf::from(h);
            c.push(h.join(".local/share/Steam/steamapps/common/War Thunder"));
            c.push(h.join("WarThunder"));
        }
    }
    let mut out = Vec::new();
    for p in c {
        if is_wt_dir(&p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

#[cfg(windows)]
fn steam_libraries() -> Vec<PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let mut libs = Vec::new();
    let steam: Option<String> = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Valve\\Steam")
        .and_then(|k| k.get_value("SteamPath"))
        .ok();
    let Some(steam) = steam else { return libs };
    let steam = PathBuf::from(steam.replace('/', "\\"));
    libs.push(steam.clone());
    if let Ok(vdf) = std::fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")) {
        libs.extend(parse_library_folders(&vdf));
    }
    libs
}

/// Extract `"path"  "D:\\SteamLibrary"` values from Steam's libraryfolders.vdf.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_library_folders(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|l| {
            let parts: Vec<&str> = l.split('"').collect();
            // ["\t\t", "path", "\t\t", "D:\\\\SteamLibrary", ""]
            if parts.len() >= 4 && parts[1].eq_ignore_ascii_case("path") {
                Some(PathBuf::from(parts[3].replace("\\\\", "\\")))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vdf_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}\n";
        let libs = parse_library_folders(vdf);
        assert_eq!(libs, vec![PathBuf::from("C:\\Program Files (x86)\\Steam"), PathBuf::from("D:\\SteamLibrary")]);
    }
}
