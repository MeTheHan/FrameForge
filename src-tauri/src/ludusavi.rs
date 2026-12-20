use crate::config_engine::get_app_data_dir;
use crate::models::LudusaviSyncStatus;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const LUDUSAVI_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/mtkennerly/ludusavi-manifest/refs/heads/data/data/manifest.yaml";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LudusaviIndex {
    pub updated_at: String,
    pub total_games_indexed: usize,
    /// Map lowercase game title -> candidate config path templates
    pub by_name: HashMap<String, Vec<String>>,
    /// Map Steam AppID -> candidate config path templates
    pub by_steam_id: HashMap<String, Vec<String>>,
}

fn cache_path() -> PathBuf {
    get_app_data_dir().join("ludusavi_config_index.json")
}

pub fn load_index() -> Option<LudusaviIndex> {
    let text = fs::read_to_string(cache_path()).ok()?;
    serde_json::from_str::<LudusaviIndex>(&text).ok()
}

pub fn get_sync_status() -> LudusaviSyncStatus {
    if let Some(idx) = load_index() {
        LudusaviSyncStatus {
            synced: true,
            games_indexed: idx.total_games_indexed,
            updated_at: Some(idx.updated_at),
            message: format!(
                "{} oyun için PCGamingWiki / Ludusavi config haritası hazır.",
                idx.total_games_indexed
            ),
        }
    } else {
        LudusaviSyncStatus {
            synced: false,
            games_indexed: 0,
            updated_at: None,
            message: "Henüz senkronize edilmedi (Yerleşik motor + popüler oyun kuralları aktif)."
                .into(),
        }
    }
}

/// Downloads the open-source Ludusavi/PCGamingWiki manifest and extracts all Windows `config` paths
/// into a compact local JSON index (<2 MB) for instant offline discovery.
pub async fn sync_ludusavi_manifest() -> Result<LudusaviSyncStatus, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .user_agent("FrameForge/2.0")
        .build()
        .map_err(|e| format!("HTTP istemci hatası: {}", e))?;

    let resp = client
        .get(LUDUSAVI_MANIFEST_URL)
        .send()
        .await
        .map_err(|e| format!("Manifest indirilemedi: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Manifest sunucu hatası: HTTP {}", resp.status()));
    }

    let raw_yaml = resp
        .text()
        .await
        .map_err(|e| format!("Manifest okunamadı: {}", e))?;

    let index = parse_ludusavi_yaml_configs(&raw_yaml);
    let json = serde_json::to_string(&index).map_err(|e| e.to_string())?;
    fs::write(cache_path(), json).map_err(|e| format!("Önbellek yazılamadı: {}", e))?;

    Ok(LudusaviSyncStatus {
        synced: true,
        games_indexed: index.total_games_indexed,
        updated_at: Some(index.updated_at),
        message: format!(
            "Başarılı! {} oyun için PCGamingWiki / Ludusavi config yolu yerel önbelleğe alındı.",
            index.total_games_indexed
        ),
    })
}

/// Ultra-fast streaming line parser for Ludusavi YAML manifest.
/// Extracts top-level game title, `steam: id:`, and file paths tagged `- config` (Windows compatible).
fn parse_ludusavi_yaml_configs(yaml: &str) -> LudusaviIndex {
    let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
    let mut by_steam_id: HashMap<String, Vec<String>> = HashMap::new();

    let mut current_game: Option<String> = None;
    let mut current_steam_id: Option<String> = None;
    let mut current_configs: Vec<String> = Vec::new();

    let mut in_files = false;
    let mut in_steam = false;
    let mut current_file_path: Option<String> = None;
    let mut current_file_is_config = false;
    let mut current_file_non_windows_only = false;

    let flush_file = |path_opt: &mut Option<String>,
                      is_cfg: &mut bool,
                      non_win: &mut bool,
                      configs: &mut Vec<String>| {
        if let Some(p) = path_opt.take() {
            if *is_cfg && !*non_win && configs.len() < 6 {
                let lower = p.to_lowercase();
                if lower.ends_with(".ini")
                    || lower.ends_with(".json")
                    || lower.ends_with(".xml")
                    || lower.ends_with(".cfg")
                    || lower.ends_with(".txt")
                    || lower.ends_with(".settings")
                    || lower.ends_with(".lsx")
                {
                    configs.push(p);
                }
            }
        }
        *is_cfg = false;
        *non_win = false;
    };

    let flush_game = |game_opt: &mut Option<String>,
                      steam_opt: &mut Option<String>,
                      configs: &mut Vec<String>,
                      by_name: &mut HashMap<String, Vec<String>>,
                      by_steam: &mut HashMap<String, Vec<String>>| {
        if let Some(gname) = game_opt.take() {
            if !configs.is_empty() {
                by_name.insert(gname.to_lowercase(), configs.clone());
                if let Some(sid) = steam_opt.take() {
                    by_steam.insert(sid, configs.clone());
                }
            }
        }
        *steam_opt = None;
        configs.clear();
    };

    for line in yaml.lines() {
        if line.is_empty() || line.starts_with('#') || line.starts_with("---") {
            continue;
        }

        // Top-level game entry (0 leading spaces, ends with ':')
        if !line.starts_with(' ') && line.ends_with(':') {
            flush_file(
                &mut current_file_path,
                &mut current_file_is_config,
                &mut current_file_non_windows_only,
                &mut current_configs,
            );
            flush_game(
                &mut current_game,
                &mut current_steam_id,
                &mut current_configs,
                &mut by_name,
                &mut by_steam_id,
            );

            let title = line
                .trim_end_matches(':')
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string();
            current_game = Some(title);
            in_files = false;
            in_steam = false;
            continue;
        }

        // Level 1 section under a game (2 spaces)
        if line.starts_with("  ") && !line.starts_with("   ") {
            flush_file(
                &mut current_file_path,
                &mut current_file_is_config,
                &mut current_file_non_windows_only,
                &mut current_configs,
            );
            let trimmed = line.trim();
            in_files = trimmed == "files:";
            in_steam = trimmed == "steam:";
            continue;
        }

        if in_steam {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("id:") {
                let sid = rest.trim().trim_matches('"').to_string();
                if !sid.is_empty() {
                    current_steam_id = Some(sid);
                }
            }
            continue;
        }

        if in_files {
            // Level 2 file path entry (4 spaces, ends with ':')
            if line.starts_with("    ") && !line.starts_with("     ") && line.trim_end().ends_with(':') {
                flush_file(
                    &mut current_file_path,
                    &mut current_file_is_config,
                    &mut current_file_non_windows_only,
                    &mut current_configs,
                );
                let raw_path = line
                    .trim()
                    .trim_end_matches(':')
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
                current_file_path = Some(raw_path);
                continue;
            }

            let trimmed = line.trim();
            if trimmed == "- config" {
                current_file_is_config = true;
            } else if trimmed == "os: linux" || trimmed == "os: mac" {
                current_file_non_windows_only = true;
            } else if trimmed == "os: windows" {
                current_file_non_windows_only = false;
            }
        }
    }

    flush_file(
        &mut current_file_path,
        &mut current_file_is_config,
        &mut current_file_non_windows_only,
        &mut current_configs,
    );
    flush_game(
        &mut current_game,
        &mut current_steam_id,
        &mut current_configs,
        &mut by_name,
        &mut by_steam_id,
    );

    let total_games_indexed = by_name.len();
    LudusaviIndex {
        updated_at: Utc::now().to_rfc3339(),
        total_games_indexed,
        by_name,
        by_steam_id,
    }
}

/// Resolves Ludusavi placeholder templates (e.g., `<winLocalAppData>/Game/settings.ini`) into real Windows paths.
pub fn resolve_manifest_paths(
    index: &LudusaviIndex,
    game_name: &str,
    steam_appid: Option<&str>,
    install_dir: &Path,
) -> Vec<(PathBuf, &'static str)> {
    let templates = steam_appid
        .and_then(|sid| index.by_steam_id.get(sid))
        .or_else(|| index.by_name.get(&game_name.to_lowercase()));

    let Some(list) = templates else {
        return Vec::new();
    };

    let local_app = dirs::data_local_dir().unwrap_or_default();
    let roaming_app = dirs::config_dir().unwrap_or_default();
    let home = dirs::home_dir().unwrap_or_default();
    let docs = dirs::document_dir().unwrap_or_else(|| home.join("Documents"));
    let public_docs = PathBuf::from(r"C:\Users\Public\Documents");

    let mut resolved = Vec::new();
    for tmpl in list {
        if tmpl.contains('*') || tmpl.contains("<storeUserId>") {
            continue;
        }
        let expanded = tmpl
            .replace("<winLocalAppData>", &local_app.to_string_lossy())
            .replace("<winAppData>", &roaming_app.to_string_lossy())
            .replace("<winDocuments>", &docs.to_string_lossy())
            .replace("<winPublic>", &public_docs.to_string_lossy())
            .replace("<home>", &home.to_string_lossy())
            .replace("<base>", &install_dir.to_string_lossy())
            .replace('/', "\\");

        let p = PathBuf::from(&expanded);
        let fmt = infer_format_from_path(&p);
        resolved.push((p, fmt));
    }

    resolved
}

pub fn infer_format_from_path(p: &Path) -> &'static str {
    match p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .as_deref()
    {
        Some("json") => "json",
        Some("xml") | Some("lsx") => "xml",
        Some("txt") => "valve_kv",
        Some("ini") | Some("settings") => "ini",
        _ => "cfg",
    }
}
