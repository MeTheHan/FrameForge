use crate::config_engine::get_app_data_dir;
use crate::models::{ShaderCachePurgeResult, StartupAppEntry, TempCleanupTarget};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[cfg(windows)]
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
#[cfg(windows)]
use winreg::RegKey;

fn disabled_startup_stash_path() -> PathBuf {
    get_app_data_dir().join("startup_disabled.json")
}

fn load_disabled_stash() -> HashMap<String, String> {
    fs::read_to_string(disabled_startup_stash_path())
        .ok()
        .and_then(|s| serde_json::from_str::<HashMap<String, String>>(&s).ok())
        .unwrap_or_default()
}

fn save_disabled_stash(map: &HashMap<String, String>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    fs::write(disabled_startup_stash_path(), text).map_err(|e| e.to_string())
}

fn classify_startup_impact(name: &str, cmd: &str) -> String {
    let lower = format!("{} {}", name, cmd).to_lowercase();
    if lower.contains("steam")
        || lower.contains("epic")
        || lower.contains("discord")
        || lower.contains("spotify")
        || lower.contains("teams")
        || lower.contains("overwolf")
        || lower.contains("chrome")
        || lower.contains("edge")
        || lower.contains("opera")
    {
        "Yüksek RAM / Açılış Yükü".into()
    } else if lower.contains("onedrive")
        || lower.contains("adobe")
        || lower.contains("rgb")
        || lower.contains("icue")
        || lower.contains("razer")
        || lower.contains("armoury")
    {
        "Orta Arka Plan Yükü".into()
    } else {
        "Düşük / Standart".into()
    }
}

/// Lists user-level Windows startup apps (HKCU\...\Run + reversible FrameForge disabled stash).
pub fn list_startup_apps() -> Vec<StartupAppEntry> {
    let mut entries = Vec::new();
    let stash = load_disabled_stash();

    #[cfg(windows)]
    {
        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", KEY_READ)
        {
            for item in key.enum_values().flatten() {
                let name = item.0;
                let cmd = item.1.to_string();
                let impact = classify_startup_impact(&name, &cmd);
                entries.push(StartupAppEntry {
                    name,
                    command: cmd,
                    enabled: true,
                    impact_hint: impact,
                });
            }
        }
    }

    for (name, cmd) in stash {
        if !entries.iter().any(|e| e.name.eq_ignore_ascii_case(&name)) {
            let impact = classify_startup_impact(&name, &cmd);
            entries.push(StartupAppEntry {
                name,
                command: cmd,
                enabled: false,
                impact_hint: impact,
            });
        }
    }

    entries.sort_by(|a, b| b.enabled.cmp(&a.enabled).then_with(|| a.name.cmp(&b.name)));
    entries
}

/// Safely disables or re-enables a user-level startup app with 100% reversibility!
pub fn set_startup_app_enabled(name: &str, enable: bool) -> Result<Vec<StartupAppEntry>, String> {
    let mut stash = load_disabled_stash();

    #[cfg(windows)]
    {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey_with_flags(
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                KEY_READ | KEY_WRITE,
            )
            .map_err(|e| e.to_string())?;

        if enable {
            if let Some(cmd) = stash.remove(name) {
                key.set_value(name, &cmd).map_err(|e| e.to_string())?;
                save_disabled_stash(&stash)?;
            }
        } else {
            if let Ok(cmd) = key.get_value::<String, _>(name) {
                stash.insert(name.to_string(), cmd);
                save_disabled_stash(&stash)?;
                key.delete_value(name).map_err(|e| e.to_string())?;
            }
        }
    }

    Ok(list_startup_apps())
}

fn measure_dir(path: &Path) -> (usize, f64) {
    if !path.exists() {
        return (0, 0.0);
    }
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in WalkDir::new(path).max_depth(3).into_iter().flatten() {
        if entry.file_type().is_file() {
            files += 1;
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len();
            }
        }
    }
    (files, ((bytes as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0)
}

/// Scans safe temporary junk folders (%TEMP%, Local CrashDumps, Windows WER Reports) — never touches user documents!
pub fn scan_temp_cleanup_targets() -> Vec<TempCleanupTarget> {
    let mut targets = Vec::new();

    if let Ok(temp_dir) = std::env::var("TEMP") {
        let p = PathBuf::from(&temp_dir);
        let (count, mb) = measure_dir(&p);
        targets.push(TempCleanupTarget {
            id: "user_temp".into(),
            label: "Windows Kullanıcı Geçici Dosyaları (%TEMP%)".into(),
            path: temp_dir,
            file_count: count,
            size_mb: mb,
        });
    }

    if let Some(local_app) = dirs::data_local_dir() {
        let dumps = local_app.join("CrashDumps");
        let (count, mb) = measure_dir(&dumps);
        if dumps.exists() {
            targets.push(TempCleanupTarget {
                id: "crash_dumps".into(),
                label: "Oyun & Uygulama Çökme Dökümleri (CrashDumps)".into(),
                path: dumps.to_string_lossy().to_string(),
                file_count: count,
                size_mb: mb,
            });
        }
    }

    targets
}

/// Safely removes unlocked files inside the selected temp target, skipping any file currently in use.
pub fn purge_temp_target(target_id: &str) -> ShaderCachePurgeResult {
    let targets = scan_temp_cleanup_targets();
    let selected: Vec<TempCleanupTarget> = if target_id == "all" {
        targets
    } else {
        targets.into_iter().filter(|t| t.id == target_id).collect()
    };

    let mut removed = 0usize;
    let mut skipped = 0usize;
    let mut freed_bytes = 0u64;

    for t in selected {
        let p = PathBuf::from(&t.path);
        for entry in WalkDir::new(&p).max_depth(3).into_iter().flatten() {
            if entry.file_type().is_file() {
                let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if fs::remove_file(entry.path()).is_ok() {
                    removed += 1;
                    freed_bytes += sz;
                } else {
                    skipped += 1;
                }
            }
        }
    }

    let freed_mb = ((freed_bytes as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
    ShaderCachePurgeResult {
        removed_files: removed,
        skipped_locked: skipped,
        freed_mb,
        message: format!(
            "{} geçici dosya temizlendi ({:.1} MB yer açıldı, kullanımda olan {} dosya güvenle atlandı).",
            removed, freed_mb, skipped
        ),
    }
}
