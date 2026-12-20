use crate::config_engine;
use crate::ludusavi::{self, LudusaviIndex};
use crate::models::{ConfigFileInfo, DetectedGame, DlssScanEntry};
use regex::Regex;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use sysinfo::System;
use walkdir::WalkDir;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
#[cfg(windows)]
use winreg::RegKey;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn get_running_process_names() -> HashSet<String> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes()
        .values()
        .map(|p| p.name().to_string_lossy().to_lowercase())
        .collect()
}

/// Maps Steam AppID or well-known PC game titles to crisp official Steam CDN header cover art.
pub fn resolve_cover_url(game_name: &str, steam_appid: Option<&str>) -> Option<String> {
    if let Some(id) = steam_appid {
        if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) {
            return Some(format!(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
                id
            ));
        }
    }
    let n = game_name.to_lowercase();
    let known_appid = if n.contains("assassin's creed valhalla") {
        Some("2208920")
    } else if n.contains("cyberpunk 2077") {
        Some("1091500")
    } else if n.contains("red dead redemption 2") {
        Some("1174180")
    } else if n.contains("grand theft auto v") || n.contains("gtav") || n.contains("gta v") {
        Some("271590")
    } else if n.contains("counter-strike 2") || n == "cs2" {
        Some("730")
    } else if n.contains("witcher 3") {
        Some("292030")
    } else if n.contains("elden ring") {
        Some("1245620")
    } else if n.contains("apex legends") {
        Some("1172470")
    } else if n.contains("dota 2") {
        Some("570")
    } else if n.contains("rust") && !n.contains("trust") {
        Some("252490")
    } else if n.contains("haste") {
        Some("1796470")
    } else if n.contains("hogwarts legacy") {
        Some("990080")
    } else if n.contains("baldur's gate 3") {
        Some("1086940")
    } else if n.contains("black myth") {
        Some("2358720")
    } else if n.contains("palworld") {
        Some("1623730")
    } else if n.contains("marvel rivals") {
        Some("2767030")
    } else if n.contains("helldivers 2") {
        Some("553850")
    } else if n.contains("forza horizon 5") {
        Some("1551360")
    } else if n.contains("pubg") {
        Some("578080")
    } else if n.contains("call of duty") || n.contains("warzone") {
        Some("1938090")
    } else if n.contains("rocket league") || n == "rocketleague" {
        Some("252950")
    } else if n.contains("stick fight") {
        Some("674940")
    } else if n.contains("geoguessr") {
        Some("3478870")
    } else {
        None
    };

    known_appid.map(|id| {
        format!(
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
            id
        )
    })
}

fn prettify_folder_game_name(folder: &str) -> String {
    match folder.to_lowercase().as_str() {
        "rocketleague" => "Rocket League".into(),
        "fortnite" => "Fortnite".into(),
        "gtav" => "Grand Theft Auto V".into(),
        "fallguys" => "Fall Guys".into(),
        "alanwake2" => "Alan Wake 2".into(),
        "genshinimpact" => "Genshin Impact".into(),
        _ => folder.to_string(),
    }
}

fn find_steam_root() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
            if let Ok(path) = hkcu.get_value::<String, _>("SteamPath") {
                let p = PathBuf::from(path);
                if p.exists() {
                    return Some(p);
                }
            }
        }
        if let Ok(hklm) =
            RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam")
        {
            if let Ok(path) = hklm.get_value::<String, _>("InstallPath") {
                let p = PathBuf::from(path);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    for cand in [r"C:\Program Files (x86)\Steam", r"C:\Steam", r"D:\Steam"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn parse_steam_library_folders(steam_root: &Path) -> Vec<PathBuf> {
    let mut libs = vec![steam_root.to_path_buf()];
    let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(content) = fs::read_to_string(&vdf_path) {
        if let Ok(re) = Regex::new(r#""path"\s+"([^"]+)""#) {
            for cap in re.captures_iter(&content) {
                let raw = cap[1].replace("\\\\", "\\");
                let p = PathBuf::from(raw);
                if p.exists() && !libs.contains(&p) {
                    libs.push(p);
                }
            }
        }
    }
    libs
}

fn extract_acf_field(content: &str, key: &str) -> Option<String> {
    let pattern = format!(r#"(?i)"{}"\s+"([^"]+)""#, regex::escape(key));
    let re = Regex::new(&pattern).ok()?;
    re.captures(content).map(|c| c[1].to_string())
}

fn is_ignored_app_name(name: &str, appid: &str) -> bool {
    let n = name.to_lowercase();
    let ignored_ids = ["228980", "1070560", "1391110", "1493710", "1826330", "1628350"];
    if !appid.is_empty() && ignored_ids.contains(&appid) {
        return true;
    }
    n.contains("steamworks")
        || n.contains("proton ")
        || n.contains("steam linux runtime")
        || n.contains("redistributable")
        || n.contains("dedicated server")
        || n.contains("wallpaper engine")
        || n.contains("soundtrack")
        || n.contains(" sdk")
        || n == "gamesave"
        || n.contains("launcher")
        || n.contains("social club")
        || n.contains("vanguard")
        || n.contains("anti-cheat")
        || n.contains("riot client")
}

pub fn detect_engine(install_dir: &Path, game_name: &str) -> String {
    let n = game_name.to_lowercase();
    if n.contains("counter-strike 2") || n.contains("dota 2") || n.contains("deadlock") {
        return "Source 2".into();
    }
    if n.contains("cyberpunk 2077") || n.contains("witcher 3") {
        return "REDengine".into();
    }
    if n.contains("assassin's creed") {
        return "Ubisoft Anvil".into();
    }
    if n.contains("grand theft auto") || n.contains("gtav") || n.contains("red dead redemption") {
        return "RAGE Engine".into();
    }
    if n.contains("minecraft") {
        return "Bedrock / Java".into();
    }
    if n.contains("rocket league") || n == "rocketleague" {
        return "Unreal Engine 3 (Rocket League)".into();
    }
    if n.contains("valorant")
        || n.contains("fortnite")
        || n.contains("marvel rivals")
        || n.contains("black myth")
        || n.contains("hogwarts")
        || n.contains("s.t.a.l.k.e.r. 2")
        || n.contains("palworld")
    {
        if n.contains("valorant") || n.contains("hogwarts") {
            return "Unreal Engine 4".into();
        }
        return "Unreal Engine 5".into();
    }
    if n.contains("apex legends") {
        return "Source (Modified)".into();
    }
    if n.contains("league of legends") || n.contains("teamfight tactics") {
        return "Riot Engine".into();
    }
    if n.contains("resident evil") || n.contains("monster hunter") || n.contains("dragon's dogma") {
        return "RE Engine".into();
    }

    if install_dir.exists() {
        if install_dir.join("Engine").join("Binaries").exists() {
            let ue5_hint = install_dir
                .join("Engine")
                .join("Binaries")
                .join("ThirdParty")
                .join("NVIDIA")
                .join("NVaftermath")
                .exists()
                || install_dir
                    .join("Engine")
                    .join("Plugins")
                    .join("Experimental")
                    .exists();
            if ue5_hint {
                return "Unreal Engine 5".into();
            }
            return "Unreal Engine 4".into();
        }
        if install_dir.join("UnityPlayer.dll").exists() {
            return "Unity".into();
        }
        if install_dir
            .join("game")
            .join("bin")
            .join("win64")
            .join("engine2.dll")
            .exists()
        {
            return "Source 2".into();
        }
        if install_dir.join("re_chunk_000.pak").exists() {
            return "RE Engine".into();
        }
        if let Ok(entries) = fs::read_dir(install_dir) {
            for entry in entries.flatten().take(30) {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.ends_with("_data") && entry.path().is_dir() {
                    return "Unity".into();
                }
                if name == "engine" && entry.path().join("Binaries").exists() {
                    return "Unreal Engine 4/5".into();
                }
            }
        }
    }

    "PC Oyun Motoru".into()
}

fn infer_metadata(game_name: &str) -> (bool, Option<String>, String, Option<String>) {
    let n = game_name.to_lowercase();
    if n.contains("counter-strike 2") || n == "cs2" {
        return (true, Some("VAC".into()), "cs2".into(), Some("cs2.exe".into()));
    }
    if n.contains("rocket league") || n == "rocketleague" {
        return (
            true,
            None,
            "rocketleague".into(),
            Some("RocketLeague.exe".into()),
        );
    }
    if n.contains("valorant") {
        return (
            true,
            Some("Riot Vanguard".into()),
            "valorant".into(),
            Some("VALORANT-Win64-Shipping.exe".into()),
        );
    }
    if n.contains("league of legends") || n.contains("teamfight tactics") {
        return (
            true,
            Some("Riot Vanguard".into()),
            "lol".into(),
            Some("League of Legends.exe".into()),
        );
    }
    if n.contains("fortnite") {
        return (
            true,
            Some("EAC / BattlEye".into()),
            "fortnite".into(),
            Some("FortniteClient-Win64-Shipping.exe".into()),
        );
    }
    if n.contains("apex legends") {
        return (
            true,
            Some("Easy Anti-Cheat".into()),
            "apex".into(),
            Some("r5apex.exe".into()),
        );
    }
    if n.contains("cyberpunk 2077") {
        return (
            false,
            None,
            "cyberpunk2077".into(),
            Some("Cyberpunk2077.exe".into()),
        );
    }
    if n.contains("grand theft auto v") || n.contains("gtav") || n.contains("gta v") {
        return (
            false,
            Some("BattlEye (Online)".into()),
            "gtav".into(),
            Some("GTA5.exe".into()),
        );
    }
    if n.contains("red dead redemption 2") {
        return (false, None, "rdr2".into(), Some("RDR2.exe".into()));
    }
    if n.contains("assassin's creed valhalla") {
        return (false, None, "generic".into(), Some("ACValhalla.exe".into()));
    }
    if n.contains("marvel rivals") {
        return (
            true,
            Some("Anti-Cheat Expert".into()),
            "unreal_comp".into(),
            Some("Marvel-Win64-Shipping.exe".into()),
        );
    }
    if n.contains("pubg") {
        return (
            true,
            Some("BattlEye / Wellbia".into()),
            "unreal_comp".into(),
            Some("TslGame.exe".into()),
        );
    }
    if n.contains("rust") && !n.contains("trust") {
        return (
            true,
            Some("Easy Anti-Cheat".into()),
            "rust".into(),
            Some("RustClient.exe".into()),
        );
    }
    if n.contains("dota 2") {
        return (true, Some("VAC".into()), "dota2".into(), Some("dota2.exe".into()));
    }
    if n.contains("call of duty") || n.contains("warzone") {
        return (
            true,
            Some("RICOCHET Anti-Cheat".into()),
            "cod".into(),
            Some("cod.exe".into()),
        );
    }
    if n.contains("elden ring") {
        return (
            false,
            Some("Easy Anti-Cheat".into()),
            "elden_ring".into(),
            Some("eldenring.exe".into()),
        );
    }
    if n.contains("witcher 3") {
        return (false, None, "witcher3".into(), Some("witcher3.exe".into()));
    }
    if n.contains("hogwarts legacy") {
        return (
            false,
            None,
            "unreal_aaa".into(),
            Some("HogwartsLegacy.exe".into()),
        );
    }
    if n.contains("black myth") {
        return (
            false,
            None,
            "unreal_aaa".into(),
            Some("b1-Win64-Shipping.exe".into()),
        );
    }
    if n.contains("palworld") {
        return (
            false,
            None,
            "unreal_aaa".into(),
            Some("Palworld-Win64-Shipping.exe".into()),
        );
    }
    if n.contains("baldur's gate 3") {
        return (false, None, "bg3".into(), Some("bg3_dx11.exe".into()));
    }
    if n.contains("helldivers 2") {
        return (
            false,
            Some("nProtect GameGuard".into()),
            "generic_aaa".into(),
            Some("helldivers2.exe".into()),
        );
    }
    (false, None, "generic".into(), None)
}

fn find_primary_exe(install_dir: &Path) -> Option<String> {
    if !install_dir.exists() || !install_dir.is_dir() {
        return None;
    }
    let mut best: Option<(u64, String)> = None;
    for entry in WalkDir::new(install_dir)
        .max_depth(4)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if let Some(ext) = path.extension() {
            if ext.eq_ignore_ascii_case("exe") {
                let fname = entry.file_name().to_string_lossy().to_string();
                let lower = fname.to_lowercase();
                if lower.contains("unins")
                    || lower.contains("crash")
                    || lower.contains("redist")
                    || lower.contains("setup")
                    || lower.contains("helper")
                    || lower.contains("unitycrash")
                    || lower.contains("vcredist")
                    || lower.contains("dxsetup")
                    || lower.contains("updater")
                    || lower.contains("easyanticheat")
                    || lower.contains("_eac")
                    || lower == "launcher.exe"
                    || lower == "gamelaunchhelper.exe"
                {
                    continue;
                }
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if size < 80 * 1024 {
                    continue;
                }
                if best.as_ref().map(|(s, _)| size > *s).unwrap_or(true) {
                    best = Some((size, fname));
                }
            }
        }
    }
    best.map(|(_, n)| n)
}

pub fn discover_config_file(
    game_name: &str,
    steam_appid: Option<&str>,
    profile_key: &str,
    engine: &str,
    install_dir: &Path,
    steam_root: Option<&Path>,
    ludusavi_index: Option<&LudusaviIndex>,
) -> Option<ConfigFileInfo> {
    let local_app = dirs::data_local_dir().unwrap_or_default();
    let roaming_app = dirs::config_dir().unwrap_or_default();
    let home = dirs::home_dir().unwrap_or_default();
    let docs = dirs::document_dir().unwrap_or_else(|| home.join("Documents"));
    let mut doc_roots = vec![docs.clone()];
    let std_docs = home.join("Documents");
    if std_docs.exists() && !doc_roots.contains(&std_docs) {
        doc_roots.push(std_docs);
    }
    let onedrive_docs = home.join(r"OneDrive\Documents");
    if onedrive_docs.exists() && !doc_roots.contains(&onedrive_docs) {
        doc_roots.push(onedrive_docs);
    }
    let lower_name = game_name.to_lowercase();

    let mut candidates: Vec<(PathBuf, &str)> = Vec::new();

    if profile_key == "rocketleague" {
        for dr in &doc_roots {
            candidates.push((
                dr.join(r"My Games\Rocket League\TAGame\Config\TASystemSettings.ini"),
                "ini",
            ));
        }
        candidates.push((
            install_dir.join(r"TAGame\Config\DefaultSystemSettings.ini"),
            "ini",
        ));
    }

    if lower_name.contains("assassin's creed valhalla") {
        candidates.push((
            docs.join(r"Assassin's Creed Valhalla\ACValhalla.ini"),
            "ini",
        ));
    }

    match profile_key {
        "cyberpunk2077" => {
            candidates.push((
                local_app.join(r"CD Projekt Red\Cyberpunk 2077\UserSettings.json"),
                "json",
            ));
        }
        "fortnite" => {
            candidates.push((
                local_app.join(r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini"),
                "ini",
            ));
        }
        "apex" => {
            candidates.push((
                home.join(r"Saved Games\Respawn\Apex\local\videoconfig.txt"),
                "valve_kv",
            ));
        }
        "gtav" => {
            candidates.push((docs.join(r"Rockstar Games\GTA V\settings.xml"), "xml"));
            candidates.push((
                docs.join(r"Rockstar Games\GTAV Enhanced\settings.xml"),
                "xml",
            ));
        }
        "rdr2" => {
            candidates.push((
                docs.join(r"Rockstar Games\Red Dead Redemption 2\Settings\system.xml"),
                "xml",
            ));
        }
        "witcher3" => {
            candidates.push((docs.join(r"The Witcher 3\dx12user.settings"), "ini"));
            candidates.push((docs.join(r"The Witcher 3\user.settings"), "ini"));
        }
        "lol" => {
            candidates.push((install_dir.join(r"Config\game.cfg"), "ini"));
            candidates.push((
                PathBuf::from(r"C:\Riot Games\League of Legends\Config\game.cfg"),
                "ini",
            ));
        }
        "valorant" => {
            let val_base = local_app.join(r"VALORANT\Saved\Config");
            if let Ok(entries) = fs::read_dir(&val_base) {
                for e in entries.flatten() {
                    let p = e.path().join(r"Windows\GameUserSettings.ini");
                    if p.exists() {
                        candidates.push((p, "ini"));
                    }
                }
            }
        }
        "cs2" => {
            if let Some(root) = steam_root {
                let userdata = root.join("userdata");
                if let Ok(entries) = fs::read_dir(&userdata) {
                    for e in entries.flatten() {
                        let p = e.path().join(r"730\local\cfg\cs2_video.txt");
                        if p.exists() {
                            candidates.push((p, "valve_kv"));
                        }
                    }
                }
            }
        }
        "bg3" => {
            candidates.push((
                local_app.join(r"Larian Studios\Baldur's Gate 3\graphicSettings.lsx"),
                "xml",
            ));
        }
        "elden_ring" => {
            candidates.push((roaming_app.join(r"EldenRing\GraphicsConfig.xml"), "xml"));
        }
        "dota2" => {
            candidates.push((install_dir.join(r"game\dota\cfg\video.txt"), "valve_kv"));
        }
        "rust" => {
            candidates.push((install_dir.join(r"cfg\client.cfg"), "cfg"));
        }
        "cod" => {
            candidates.push((docs.join(r"Call of Duty\players\s.1.0.cod24.txt0"), "cfg"));
            candidates.push((docs.join(r"Call of Duty\players\options.4.cod24.cst"), "cfg"));
            candidates.push((docs.join(r"Call of Duty\players\options.3.cod23.cst"), "cfg"));
        }
        _ => {}
    }

    // Ludusavi / PCGamingWiki synced manifest
    if let Some(idx) = ludusavi_index {
        for (p, fmt) in ludusavi::resolve_manifest_paths(idx, game_name, steam_appid, install_dir) {
            candidates.push((p, fmt));
        }
    }

    // Universal Unreal Engine 4 & 5 discovery
    if engine.contains("Unreal") {
        let slug_clean: String = game_name.chars().filter(|c| c.is_alphanumeric()).collect();
        let folder_name = install_dir
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default();
        let folder_clean: String = folder_name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();

        for name in [game_name.to_string(), slug_clean.clone(), folder_name, folder_clean] {
            if name.is_empty() {
                continue;
            }
            for sub in [
                r"Saved\Config\Windows\GameUserSettings.ini",
                r"Saved\Config\WindowsNoEditor\GameUserSettings.ini",
                r"Saved\Config\WindowsClient\GameUserSettings.ini",
            ] {
                candidates.push((local_app.join(&name).join(sub), "ini"));
            }
        }
    }

    // Check common Unity / indie LocalLow & install dir settings.json / config.ini
    if let Some(locallow) = home.join(r"AppData\LocalLow").exists().then(|| home.join(r"AppData\LocalLow")) {
        let needle: String = game_name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase();
        if needle.len() >= 4 {
            if let Ok(studios) = fs::read_dir(&locallow) {
                for studio in studios.flatten().take(60) {
                    if let Ok(subgames) = fs::read_dir(studio.path()) {
                        for sg in subgames.flatten().take(15) {
                            let sname: String = sg
                                .file_name()
                                .to_string_lossy()
                                .chars()
                                .filter(|c| c.is_alphanumeric())
                                .collect::<String>()
                                .to_lowercase();
                            if sname == needle {
                                for fname in ["settings.json", "Settings.json", "config.json", "video.cfg", "settings.ini"] {
                                    let p = sg.path().join(fname);
                                    if p.exists() {
                                        let fmt = ludusavi::infer_format_from_path(&p);
                                        candidates.push((p, fmt));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for (path, fmt) in candidates {
        if path.exists() && path.is_file() {
            return Some(config_engine::inspect_config_file(&path, fmt));
        }
    }

    None
}

fn push_game(
    games: &mut Vec<DetectedGame>,
    seen_names: &mut HashSet<String>,
    running_procs: &HashSet<String>,
    steam_root: Option<&Path>,
    ludusavi_index: Option<&LudusaviIndex>,
    id: String,
    name: String,
    store: &str,
    install_dir: PathBuf,
    steam_appid: Option<&str>,
    exe_hint: Option<String>,
) {
    // STRICT VERIFICATION GATE: Never show uninstalled / ghost / empty-folder games!
    if !install_dir.exists() || !install_dir.is_dir() {
        return;
    }
    let detected_exe = find_primary_exe(&install_dir);
    if detected_exe.is_none() {
        return;
    }

    let trimmed = name.trim().to_string();
    if trimmed.is_empty() || is_ignored_app_name(&trimmed, steam_appid.unwrap_or("")) {
        return;
    }
    let norm = trimmed.to_lowercase();
    if !seen_names.insert(norm) {
        return;
    }

    let engine = detect_engine(&install_dir, &trimmed);
    let (is_comp, anti_cheat, mut profile_key, known_exe) = infer_metadata(&trimmed);
    if profile_key == "generic" && engine.contains("Unreal") {
        profile_key = "unreal_aaa".into();
    }
    let exe = known_exe.or(exe_hint).or(detected_exe);
    let is_running = exe
        .as_ref()
        .map(|e| running_procs.contains(&e.to_lowercase()))
        .unwrap_or(false);
    let config_file = discover_config_file(
        &trimmed,
        steam_appid,
        &profile_key,
        &engine,
        &install_dir,
        steam_root,
        ludusavi_index,
    );
    let cover_url = resolve_cover_url(&trimmed, steam_appid);

    games.push(DetectedGame {
        id,
        name: trimmed,
        store: store.to_string(),
        install_dir: install_dir.to_string_lossy().to_string(),
        executable_name: exe,
        engine,
        config_file,
        is_competitive: is_comp,
        anti_cheat,
        is_running,
        profile_key,
        cover_url,
    });
}

/// 9-Source Universal PC Game Discovery Engine:
/// Steam (VDF + Uninstall Registry), Epic, Ubisoft Connect, Riot Metadata, EA App, Rockstar, GOG, XboxGames, and Local/Custom Folders!
pub fn scan_installed_games(custom_scan_dirs: &[String]) -> Vec<DetectedGame> {
    let mut games: Vec<DetectedGame> = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();
    let running_procs = get_running_process_names();
    let steam_root = find_steam_root();
    let ludusavi_index = ludusavi::load_index();

    // 1. Steam Libraries (VDF + ACF)
    if let Some(ref root) = steam_root {
        let libs = parse_steam_library_folders(root);
        for lib in libs {
            let steamapps = lib.join("steamapps");
            if let Ok(entries) = fs::read_dir(&steamapps) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let fname = entry.file_name().to_string_lossy().to_string();
                    if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                        continue;
                    }
                    if let Ok(content) = fs::read_to_string(&path) {
                        let appid = extract_acf_field(&content, "appid").unwrap_or_default();
                        let name = extract_acf_field(&content, "name").unwrap_or_default();
                        let installdir = extract_acf_field(&content, "installdir").unwrap_or_default();
                        let full_dir = steamapps.join("common").join(&installdir);
                        push_game(
                            &mut games,
                            &mut seen_names,
                            &running_procs,
                            Some(root.as_path()),
                            ludusavi_index.as_ref(),
                            format!("steam_{}", appid),
                            name,
                            "Steam",
                            full_dir,
                            Some(&appid),
                            None,
                        );
                    }
                }
            }
        }
    }

    // 1b. Steam Uninstall Registry Fallback (catches Steam games even if SteamPath registry is missing!)
    #[cfg(windows)]
    {
        for hive_path in [
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ] {
            if let Ok(uninstall) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(hive_path) {
                for sub_name in uninstall.enum_keys().flatten() {
                    if let Some(appid) = sub_name.strip_prefix("Steam App ") {
                        if let Ok(sk) = uninstall.open_subkey(&sub_name) {
                            let name = sk.get_value::<String, _>("DisplayName").unwrap_or_default();
                            let loc = sk.get_value::<String, _>("InstallLocation").unwrap_or_default();
                            if !name.is_empty() {
                                push_game(
                                    &mut games,
                                    &mut seen_names,
                                    &running_procs,
                                    steam_root.as_deref(),
                                    ludusavi_index.as_ref(),
                                    format!("steam_{}", appid),
                                    name,
                                    "Steam",
                                    PathBuf::from(loc),
                                    Some(appid),
                                    None,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Epic Games Store (Manifests + LauncherInstalled.dat + Direct Epic Games Folders!)
    let epic_dir = PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    if epic_dir.exists() {
        if let Ok(entries) = fs::read_dir(&epic_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "item").unwrap_or(false) {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                            let name = val["DisplayName"].as_str().unwrap_or("").to_string();
                            let install_loc = val["InstallLocation"].as_str().unwrap_or("").to_string();
                            let app_name = val["AppName"].as_str().unwrap_or("epic").to_string();
                            let launch_exe = val["LaunchExecutable"].as_str().map(|s| {
                                Path::new(s)
                                    .file_name()
                                    .map(|f| f.to_string_lossy().to_string())
                                    .unwrap_or_else(|| s.to_string())
                            });
                            push_game(
                                &mut games,
                                &mut seen_names,
                                &running_procs,
                                steam_root.as_deref(),
                                ludusavi_index.as_ref(),
                                format!("epic_{}", app_name),
                                name,
                                "Epic",
                                PathBuf::from(install_loc),
                                None,
                                launch_exe,
                            );
                        }
                    }
                }
            }
        }
    }

    let epic_dat = PathBuf::from(r"C:\ProgramData\Epic\UnrealEngineLauncher\LauncherInstalled.dat");
    if let Ok(content) = fs::read_to_string(&epic_dat) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(arr) = val["InstallationList"].as_array() {
                for item in arr {
                    let loc = item["InstallLocation"].as_str().unwrap_or("");
                    let app_name = item["AppName"].as_str().unwrap_or("");
                    let p = PathBuf::from(loc);
                    if !loc.is_empty() && p.exists() {
                        let folder_title = p
                            .file_name()
                            .map(|f| prettify_folder_game_name(&f.to_string_lossy()))
                            .unwrap_or_else(|| app_name.to_string());
                        push_game(
                            &mut games,
                            &mut seen_names,
                            &running_procs,
                            steam_root.as_deref(),
                            ludusavi_index.as_ref(),
                            format!("epic_{}", app_name.to_lowercase()),
                            folder_title,
                            "Epic",
                            p,
                            None,
                            None,
                        );
                    }
                }
            }
        }
    }

    for epic_root in [
        r"C:\Program Files\Epic Games",
        r"C:\Program Files (x86)\Epic Games",
        r"D:\Epic Games",
        r"E:\Epic Games",
    ] {
        let root = PathBuf::from(epic_root);
        if !root.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                let raw = entry.file_name().to_string_lossy().to_string();
                let lower = raw.to_lowercase();
                if lower == "launcher" || lower.starts_with("ue_") || lower.starts_with("directx") {
                    continue;
                }
                let display = prettify_folder_game_name(&raw);
                let slug: String = raw.chars().filter(|c| c.is_alphanumeric()).collect();
                push_game(
                    &mut games,
                    &mut seen_names,
                    &running_procs,
                    steam_root.as_deref(),
                    ludusavi_index.as_ref(),
                    format!("epic_dir_{}", slug.to_lowercase()),
                    display,
                    "Epic",
                    p,
                    None,
                    None,
                );
            }
        }
    }

    // 3. Ubisoft Connect (Registry Installs)
    #[cfg(windows)]
    {
        if let Ok(ubi) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs")
        {
            for key_id in ubi.enum_keys().flatten() {
                if let Ok(sk) = ubi.open_subkey(&key_id) {
                    if let Ok(dir_str) = sk.get_value::<String, _>("InstallDir") {
                        let p = PathBuf::from(dir_str.trim_end_matches(['/', '\\']));
                        if p.exists() {
                            let name = p
                                .file_name()
                                .map(|f| f.to_string_lossy().to_string())
                                .unwrap_or_else(|| format!("Ubisoft Game {}", key_id));
                            push_game(
                                &mut games,
                                &mut seen_names,
                                &running_procs,
                                steam_root.as_deref(),
                                ludusavi_index.as_ref(),
                                format!("ubisoft_{}", key_id),
                                name,
                                "Ubisoft",
                                p,
                                None,
                                None,
                            );
                        }
                    }
                }
            }
        }
    }

    // 4. Riot Games (ProgramData Metadata YAML + standard C:\Riot Games)
    let riot_meta = PathBuf::from(r"C:\ProgramData\Riot Games\Metadata");
    if riot_meta.exists() {
        if let Ok(entries) = fs::read_dir(&riot_meta) {
            for entry in entries.flatten() {
                let dir_name = entry.file_name().to_string_lossy().to_lowercase();
                if !dir_name.ends_with(".live") {
                    continue;
                }
                let friendly = if dir_name.starts_with("valorant") {
                    "VALORANT"
                } else if dir_name.starts_with("league_of_legends") {
                    "League of Legends"
                } else if dir_name.starts_with("teamfighttactics") {
                    continue; // shares LoL client/config
                } else if dir_name.starts_with("bacon") {
                    "Legends of Runeterra"
                } else if dir_name.starts_with("lion") {
                    "2XKO"
                } else {
                    continue;
                };

                // Look for product_install_full_path inside *.product_settings.yaml
                let mut install_path: Option<PathBuf> = None;
                if let Ok(files) = fs::read_dir(entry.path()) {
                    for f in files.flatten() {
                        let fname = f.file_name().to_string_lossy().to_lowercase();
                        if fname.ends_with(".product_settings.yaml") {
                            if let Ok(yaml) = fs::read_to_string(f.path()) {
                                for line in yaml.lines() {
                                    let t = line.trim();
                                    if let Some(rest) = t.strip_prefix("product_install_full_path:") {
                                        let cleaned = rest.trim().trim_matches('"').replace('/', "\\");
                                        let p = PathBuf::from(cleaned);
                                        if p.exists() {
                                            install_path = Some(p);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                if let Some(p) = install_path {
                    let slug: String = friendly.chars().filter(|c| c.is_alphanumeric()).collect();
                    push_game(
                        &mut games,
                        &mut seen_names,
                        &running_procs,
                        steam_root.as_deref(),
                        ludusavi_index.as_ref(),
                        format!("riot_{}", slug.to_lowercase()),
                        friendly.to_string(),
                        "Riot",
                        p,
                        None,
                        None,
                    );
                }
            }
        }
    }

    // 5. Rockstar Games Registry (GTA V, GTAV Enhanced, RDR2)
    #[cfg(windows)]
    {
        if let Ok(rock) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\WOW6432Node\Rockstar Games")
        {
            for sub in rock.enum_keys().flatten() {
                if is_ignored_app_name(&sub, "") {
                    continue;
                }
                if let Ok(sk) = rock.open_subkey(&sub) {
                    let folder = sk
                        .get_value::<String, _>("InstallFolder")
                        .or_else(|_| sk.get_value::<String, _>("InstallFolderEpic"))
                        .or_else(|_| sk.get_value::<String, _>("InstallFolderSteam"))
                        .unwrap_or_default();
                    let p = PathBuf::from(&folder);
                    if !folder.is_empty() && p.exists() {
                        let slug: String = sub.chars().filter(|c| c.is_alphanumeric()).collect();
                        push_game(
                            &mut games,
                            &mut seen_names,
                            &running_procs,
                            steam_root.as_deref(),
                            ludusavi_index.as_ref(),
                            format!("rockstar_{}", slug.to_lowercase()),
                            sub,
                            "Rockstar",
                            p,
                            None,
                            None,
                        );
                    }
                }
            }
        }
    }

    // 6. GOG Galaxy Registry
    #[cfg(windows)]
    {
        if let Ok(gog) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\WOW6432Node\GOG.com\Games")
        {
            for gid in gog.enum_keys().flatten() {
                if let Ok(sk) = gog.open_subkey(&gid) {
                    let name = sk.get_value::<String, _>("gameName").unwrap_or_default();
                    let path_str = sk.get_value::<String, _>("path").unwrap_or_default();
                    let p = PathBuf::from(&path_str);
                    if !name.is_empty() && p.exists() {
                        push_game(
                            &mut games,
                            &mut seen_names,
                            &running_procs,
                            steam_root.as_deref(),
                            ludusavi_index.as_ref(),
                            format!("gog_{}", gid),
                            name,
                            "GOG",
                            p,
                            None,
                            None,
                        );
                    }
                }
            }
        }
    }

    // 7. EA Games Folders
    for ea_dir in [
        r"C:\Program Files\EA Games",
        r"D:\EA Games",
        r"C:\Program Files (x86)\Origin Games",
    ] {
        let root = PathBuf::from(ea_dir);
        if root.exists() {
            if let Ok(entries) = fs::read_dir(&root) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() && find_primary_exe(&p).is_some() {
                        let name = e.file_name().to_string_lossy().to_string();
                        let slug: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
                        push_game(
                            &mut games,
                            &mut seen_names,
                            &running_procs,
                            steam_root.as_deref(),
                            ludusavi_index.as_ref(),
                            format!("ea_{}", slug.to_lowercase()),
                            name,
                            "EA",
                            p,
                            None,
                            None,
                        );
                    }
                }
            }
        }
    }

    // 8. Xbox Games across C..G (filtered cleanly — no GameSave or Launcher junk!)
    for drive in ["C", "D", "E", "F", "G"] {
        let xbox_dir = PathBuf::from(format!(r"{}:\XboxGames", drive));
        if xbox_dir.exists() {
            if let Ok(entries) = fs::read_dir(&xbox_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_dir() {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') || is_ignored_app_name(&name, "") {
                        continue;
                    }
                    let content_dir = if path.join("Content").exists() {
                        path.join("Content")
                    } else {
                        path.clone()
                    };
                    let slug: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
                    push_game(
                        &mut games,
                        &mut seen_names,
                        &running_procs,
                        steam_root.as_deref(),
                        ludusavi_index.as_ref(),
                        format!("xbox_{}", slug.to_lowercase()),
                        name,
                        "Xbox",
                        content_dir,
                        None,
                        None,
                    );
                }
            }
        }
    }

    // 9. Local & Custom Game Folders (C:\Games, D:\Games, E:\Games, Oyunlar + User Scan Folders)
    let mut local_roots: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Games"),
        PathBuf::from(r"D:\Games"),
        PathBuf::from(r"E:\Games"),
        PathBuf::from(r"C:\Oyunlar"),
        PathBuf::from(r"D:\Oyunlar"),
        PathBuf::from(r"E:\Oyunlar"),
    ];
    for custom in custom_scan_dirs {
        let p = PathBuf::from(custom.trim());
        if p.exists() && !local_roots.contains(&p) {
            local_roots.push(p);
        }
    }

    for root in local_roots {
        if !root.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                if find_primary_exe(&p).is_none() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let slug: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
                push_game(
                    &mut games,
                    &mut seen_names,
                    &running_procs,
                    steam_root.as_deref(),
                    ludusavi_index.as_ref(),
                    format!("local_{}", slug.to_lowercase()),
                    name,
                    "Yerel",
                    p,
                    None,
                    None,
                );
            }
        }
    }

    // Sort: games with config ready first, then cover art, then alphabetical
    games.sort_by(|a, b| {
        let a_has = a.config_file.is_some();
        let b_has = b.config_file.is_some();
        b_has
            .cmp(&a_has)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    games
}

pub fn build_custom_game(name: String, config_path: String) -> Result<DetectedGame, String> {
    let p = PathBuf::from(&config_path);
    if !p.exists() || !p.is_file() {
        return Err("Belirtilen config dosyası bulunamadı.".into());
    }
    let fmt = ludusavi::infer_format_from_path(&p);
    let cfg = config_engine::inspect_config_file(&p, fmt);
    let is_ue = cfg
        .parsed_settings
        .keys()
        .any(|k| k.starts_with("sg.") || k.contains("ResolutionSize"));
    let engine = if is_ue {
        "Unreal Engine 4/5".into()
    } else if fmt == "xml" {
        "XML Config Engine".into()
    } else {
        "PC Oyun Motoru".into()
    };
    let profile_key = if is_ue {
        "unreal_aaa".into()
    } else {
        "generic".into()
    };
    let slug: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
    let cover_url = resolve_cover_url(&name, None);

    Ok(DetectedGame {
        id: format!("custom_{}", slug.to_lowercase()),
        name,
        store: "Özel".into(),
        install_dir: p
            .parent()
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_default(),
        executable_name: None,
        engine,
        config_file: Some(cfg),
        is_competitive: false,
        anti_cheat: None,
        is_running: false,
        profile_key,
        cover_url,
    })
}

pub fn scan_upscaler_dlls(games: &[DetectedGame]) -> Vec<DlssScanEntry> {
    let mut results = Vec::new();
    let targets = [
        "nvngx_dlss.dll",
        "nvngx_dlssg.dll",
        "libxess.dll",
        "amd_fidelityfx_dx12.dll",
    ];

    for game in games.iter().take(40) {
        let root = PathBuf::from(&game.install_dir);
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(&root)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_lowercase();
            if targets.contains(&fname.as_str()) {
                let full_path = entry.path().to_string_lossy().to_string();
                let ver = read_pe_file_version(&full_path).unwrap_or_else(|| "Bilinmiyor".into());
                let is_outdated = fname == "nvngx_dlss.dll"
                    && (ver.starts_with("2.") || ver.starts_with("3.1") || ver.starts_with("3.5"));
                let status_note = if is_outdated {
                    "Eski DLSS sürümü — daha keskin görüntü için güncel DLSS 3.7+/4.0 önerilir (sadece tek oyunculu).".into()
                } else if fname == "nvngx_dlss.dll" {
                    "Güncel DLSS kütüphanesi.".into()
                } else {
                    "Upscaler / FrameGen kütüphanesi tespit edildi.".into()
                };

                results.push(DlssScanEntry {
                    game_name: game.name.clone(),
                    dll_name: entry.file_name().to_string_lossy().to_string(),
                    dll_path: full_path,
                    version: ver,
                    is_outdated,
                    status_note,
                });
            }
        }
    }

    results
}

fn read_pe_file_version(path: &str) -> Option<String> {
    #[cfg(windows)]
    {
        let escaped = path.replace('\'', "''");
        let cmd = format!(
            "(Get-Item -LiteralPath '{}').VersionInfo.FileVersion",
            escaped
        );
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !v.is_empty() {
                return Some(v.replace(", ", "."));
            }
        }
    }
    None
}
