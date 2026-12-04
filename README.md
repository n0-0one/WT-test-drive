# WT Test Drive

A small, portable Windows app (Rust, one ~6 MB `.exe`) that sets up **Ground, Naval, Air and
Helicopter test drives** in War Thunder as user missions. Pick a vehicle, its loadout, targets, map and
weather, press **Apply**, then load the `wtd_*` mission from **User missions** in the game's single-player missions menu.

It is a clean-room tool. Nothing in it is taken from other test drive apps: vehicle data and the base
missions come from Gaijin's own game files, as published in the
[War Thunder Datamine](https://github.com/gszabi99/War-Thunder-Datamine) by gszabi99.
Not affiliated with Gaijin Entertainment.

**Status: built and unit-tested here; not yet run against the game.** See *Verify in game* below.

## Install and uninstall

* **Install:** put `wt-test-drive.exe` anywhere and run it. There is no installer and nothing is
  registered in Windows. On first start it looks for War Thunder (Steam libraries from the registry,
  then `%LOCALAPPDATA%\WarThunder`); otherwise set the folder in **Settings**.
* **Uninstall:** **Settings → Uninstall** removes every mission file the app wrote
  (`<War Thunder>\UserMissions\wtd_*.blk`, only the ones it recorded), its data folder
  `%LOCALAPPDATA%\WTTestDrive` (settings, presets, backups, cached data) and then the `.exe` itself.
  By hand: delete those three things. The app writes nowhere else.

## Features

| Feature | State |
|---|---|
| Every vehicle of the current patch: ground, naval, planes, helicopters (3536 units incl. AI-only targets) | done |
| Ground: custom ammo (4 shell slots + counts), swappable and rotatable targets, target count, enemy aircraft and extra circling air targets | done |
| Naval: swappable targets incl. AI carriers/cruisers/battleships, War Mode (targets shoot back) | done |
| Air / Helicopter: weapon presets, map's runway or carrier start, start in the air at any altitude | done |
| Air / Helicopter targets: ground, naval and air target swap, add SPAA, add circling air targets | done |
| Air Duel: 1–128 enemy aircraft, AI skill, start distance, optional endless waves | done |
| SAM Evasion: S-300PS, S-75, MIM-23 Hawk, MIM-104 Patriot sites from the game's AI SAM units | done; launcher↔radar linking unverified |
| Experimental: indestructible player, rearm speed multiplier, aced crew, all modifications, unlimited ammo/fuel | done; untested in game |
| Presets + share codes (`WTD1-…`) | done |
| 12 UI languages (EN, RU, ZH, JA, KO, DE, ES, PL, PT-BR, TR, UK, AR); vehicle and map names from the game in each language | done; only EN and PL are hand-checked, Arabic shows unshaped letters (egui has no Arabic shaping) |
| Vehicle pictures from the game files (downloaded on demand, cached) | done |
| Live client and Dev Server client with separate data and folders | done |
| Four app styles (Carbon, Midnight, Olive, Arctic) + own background picture | done |
| Every Apply keeps a backup; **Undo last apply**; **Repair missions** rewrites all applied missions | done |
| Vehicle data refresh from the datamine (branch or tag) without a new app build | done |
| App self-update from GitHub releases of this repository | done; needs a release with a `wt-test-drive.exe` asset |
| Per-pylon custom loadouts, separate flare/chaff choice | not done: no Gaijin mission shows how a user mission sets them |
| Weapon/cannon/radar override, thrust multiplier, gravity, weightless loadout, "nuke cannon" | not done: these need unit-file changes, and no evidence in the game data shows a user mission can make them |
| Video background | not done: a video decoder would multiply the exe size |

## How missions are built

Each mode starts from one of Gaijin's own test drive missions
(`mis.vromfs.bin_u/gamedata/missions/training/testflight/…`, 53 of them), converted from the datamine
`.blkx` JSON back to text BLK. The app then changes only what the setup asks for: player `unit_class`,
`weapons`, `bullets0..3`/`bulletsCount0..3`, `applyAllMods`, `crewSkillK`, target classes and yaw,
`mission/type`, `environment`, `weather`, and adds units/areas/triggers. Every added block copies the
shape of blocks used in Gaijin missions (`unitRespawn`, `unitSetProperties{isImmortal}`,
`unitForceRearmSpeed`, `unitAttackTarget`, `unitWhenCountMatches`, armada/tankModels unit blocks).
The ground bases keep Gaijin's import of `testFlight_template.blk` (target respawn logic).

Value lists (environment, weather, AI skill, attack types) are the values seen across all 4880
datamine missions.

## Data, live client and Dev Server

The app ships two databases and switches between them with the **Live / Dev server** control in the
top bar:

| Client | Embedded data | Missions are written to |
|---|---|---|
| Live | datamine **2.61.0.65** | `<War Thunder>\UserMissions` |
| Dev server ("Spectre 35", open 4–11 Dec 2026) | datamine **2.62.0.21** (F-35A, Su-35S, J-35, King George V, …) | `<Dev Server client>\UserMissions` |

Set both folders in **Settings**. On start the app reads the datamine's tag list once and shows a
**↑ version** chip when a newer build exists; **Settings → Update vehicle data** downloads it.
Dev builds are recognised by the datamine's numbering: so far Dev Server builds used even minor
versions (2.58, 2.60, 2.62) and live builds odd ones (2.59, 2.61). That is an observed pattern, so a tag
can also be typed in by hand.

Vehicle pictures are not inside the exe: they are downloaded from the datamine
(`tex.vromfs.bin_u/{tanks,aircrafts,ships}/<id>.png`, fallback `atlases.vromfs.bin_u/units/<id>.png`)
when a vehicle is shown, and cached in `%LOCALAPPDATA%\WTTestDrive\img`.

## Build

Rust 1.95+.

On Windows:

```bash
cargo build --release -p wt-test-drive
```

Cross-compile from Linux (needs `gcc-mingw-w64-x86-64`):

```bash
rustup target add x86_64-pc-windows-gnu
```

```bash
cargo build --release -p wt-test-drive --target x86_64-pc-windows-gnu
```

Tests (blk format, database, mission composer on all 53 real bases, apply/undo/repair/uninstall):

```bash
cargo test --workspace
```

Regenerate `assets/wtd-live.db` / `assets/wtd-dev.db` from a datamine checkout (needs `version`, `char.vromfs.bin_u/config/`,
`lang.vromfs.bin_u/lang/units.csv`, `lang.vromfs.bin_u/lang/missions_locations.csv`,
`mis.vromfs.bin_u/gamedata/missions/training/testflight/`):

```bash
cargo run --release -p wtd-datagen -- /path/to/War-Thunder-Datamine assets/wtd-live.db "gszabi99/War-Thunder-Datamine@<tag>"
```

## Releasing a new version

Releases are built by GitHub Actions (`.github/workflows/release.yml`) on a Windows runner: it runs
all tests, builds `wt-test-drive.exe` and publishes it as a release. The app's updater
(**Settings → Check for updates**) looks for that release.

The workflow file must be on the default branch (`main`) for the **Run workflow** button to appear.

1. In `Cargo.toml` (repository root) set `version = "0.1.1"` under `[workspace.package]` and commit it to `main`.
2. On GitHub open the repository, click the **Actions** tab, pick **Release** in the left list, click
   **Run workflow** (right side), keep branch `main`, click the green **Run workflow** button.
3. Wait for the run to turn green (about 5–10 minutes). The release `v0.1.1` with `wt-test-drive.exe`
   is then under **Releases** on the repository's main page. If that version was already released,
   the run stops and asks you to raise the version.

Alternatively push a tag `v0.1.1` that matches `Cargo.toml`; the same workflow runs.

Do not mark releases as pre-release: the updater asks GitHub for the latest full release.

## Verify in game

1. Ground → any tank → map *Proving Ground* → Apply. Load `wtd_ground` from User missions: the tank
   spawns, targets stand where Gaijin's test drive puts them.
2. Repeat with custom ammo and swapped targets; check the shells in the loadout and the target models.
3. Air → a plane → a runway map → Apply; then again with *Start in the air*.
4. Air Duel with 2 enemies; SAM Evasion with each site (check whether the launchers fire).
5. Experimental options one at a time.

If a mission does not load, the game's log (`<War Thunder>\.game_logs\`) names the offending block; the
first thing to try is **Experimental → Keep Gaijin's testFlight mission type**.
