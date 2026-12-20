use crate::models::{ApplyResult, ConfigDiffPreview, ConfigFileInfo, DiffLine, SettingChange, SnapshotRecord};
use chrono::Utc;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::System;
use uuid::Uuid;

pub fn get_app_data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("FrameForge");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn get_snapshots_dir() -> PathBuf {
    let dir = get_app_data_dir().join("snapshots");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn snapshots_index_path() -> PathBuf {
    get_snapshots_dir().join("index.json")
}

pub fn load_snapshots() -> Vec<SnapshotRecord> {
    let path = snapshots_index_path();
    if let Ok(text) = fs::read_to_string(path) {
        if let Ok(list) = serde_json::from_str::<Vec<SnapshotRecord>>(&text) {
            return list;
        }
    }
    Vec::new()
}

fn save_snapshots(list: &[SnapshotRecord]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    fs::write(snapshots_index_path(), text).map_err(|e| e.to_string())
}

fn compute_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Reads and parses INI, JSON, XML, Valve KeyValues, or CFG config files safely without modifying them.
pub fn inspect_config_file(path: &Path, format: &str) -> ConfigFileInfo {
    let exists = path.exists();
    let meta = fs::metadata(path).ok();
    let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let read_only_locked = meta
        .as_ref()
        .map(|m| m.permissions().readonly())
        .unwrap_or(false);
    // Writable is true whenever file exists (FrameForge safely unlocks read-only lock before writing)
    let writable = exists;

    let mut parsed_settings = HashMap::new();
    if let Ok(content) = fs::read_to_string(path) {
        match format {
            "json" => parse_json_settings(&content, &mut parsed_settings),
            "valve_kv" => parse_valve_kv(&content, &mut parsed_settings),
            "xml" => parse_xml_settings(&content, &mut parsed_settings),
            _ => parse_ini_settings(&content, &mut parsed_settings),
        }
    }

    ConfigFileInfo {
        path: path.to_string_lossy().to_string(),
        format: format.to_string(),
        exists,
        writable,
        read_only_locked,
        size_bytes,
        parsed_settings,
    }
}

fn parse_ini_settings(content: &str, out: &mut HashMap<String, String>) {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with(';')
            || trimmed.starts_with('#')
            || trimmed.starts_with('[')
        {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim().to_string();
            let val = v.trim().trim_matches('"').to_string();
            if !key.is_empty() {
                out.insert(key, val);
            }
        }
    }
}

fn parse_valve_kv(content: &str, out: &mut HashMap<String, String>) {
    if let Ok(re) = Regex::new(r#""([^"]+)"\s+"([^"]*)""#) {
        for cap in re.captures_iter(content) {
            out.insert(cap[1].to_string(), cap[2].to_string());
        }
    }
}

/// Parses GTA V (`<ShadowQuality value="2" />`), RDR2 (`<volumetricQuality>kSettingLevel_Medium</volumetricQuality>`),
/// and Elden Ring (`<ShadowQuality>HIGH</ShadowQuality>`) XML graphics configs.
fn parse_xml_settings(content: &str, out: &mut HashMap<String, String>) {
    // Pattern 1: Self-closing value attribute: <KeyName value="2" />
    if let Ok(re_attr) = Regex::new(r#"<([A-Za-z0-9_]+)\s+value="([^"]*)"\s*/?>"#) {
        for cap in re_attr.captures_iter(content) {
            out.insert(cap[1].to_string(), cap[2].to_string());
        }
    }
    // Pattern 2: Element inner text: <KeyName>Value</KeyName>
    if let Ok(re_tag) = Regex::new(r#"<([A-Za-z0-9_]+)>([^<\r\n]+)</([A-Za-z0-9_]+)>"#) {
        for cap in re_tag.captures_iter(content) {
            if cap[1] == cap[3] {
                out.insert(cap[1].to_string(), cap[2].trim().to_string());
            }
        }
    }
}

fn parse_json_settings(content: &str, out: &mut HashMap<String, String>) {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(content) {
        if let Some(arr) = val.get("data").and_then(|d| d.as_array()) {
            for group in arr {
                if let Some(opts) = group.get("options").and_then(|o| o.as_array()) {
                    for opt in opts {
                        if let Some(name) = opt.get("name").and_then(|n| n.as_str()) {
                            let value = opt
                                .get("value")
                                .map(|v| match v {
                                    serde_json::Value::String(s) => s.clone(),
                                    other => other.to_string(),
                                })
                                .unwrap_or_default();
                            out.insert(name.to_string(), value);
                        }
                    }
                }
            }
        } else if let Some(obj) = val.as_object() {
            for (k, v) in obj {
                let s = match v {
                    serde_json::Value::String(st) => st.clone(),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    _ => continue,
                };
                out.insert(k.clone(), s);
            }
        }
    }
}

/// Computes an exact line-by-line diff preview BEFORE touching disk — 100% transparency!
pub fn preview_config_diff(
    config_path: &str,
    format: &str,
    changes: &[SettingChange],
) -> Result<ConfigDiffPreview, String> {
    let path = PathBuf::from(config_path);
    let original_text = fs::read_to_string(&path)
        .map_err(|e| format!("Config dosyası okunamadı: {}", e))?;

    let (updated_text, changed_count) = apply_patch_in_memory(&original_text, format, changes);

    let orig_lines: Vec<&str> = original_text.lines().collect();
    let new_lines: Vec<&str> = updated_text.lines().collect();
    let max_len = orig_lines.len().max(new_lines.len());

    let mut diff_lines: Vec<DiffLine> = Vec::new();

    for i in 0..max_len {
        let o = orig_lines.get(i).copied();
        let n = new_lines.get(i).copied();
        if o == n {
            continue;
        }
        // Include 1 line of context above if not already added
        if i > 0 {
            if let Some(prev) = orig_lines.get(i - 1) {
                let already_last = diff_lines
                    .last()
                    .map(|l| l.line_no == i && l.kind == "context")
                    .unwrap_or(false);
                if !already_last && orig_lines.get(i - 1) == new_lines.get(i - 1) {
                    diff_lines.push(DiffLine {
                        line_no: i,
                        kind: "context".into(),
                        text: (*prev).to_string(),
                    });
                }
            }
        }
        if let Some(old_line) = o {
            diff_lines.push(DiffLine {
                line_no: i + 1,
                kind: "removed".into(),
                text: old_line.to_string(),
            });
        }
        if let Some(new_line) = n {
            diff_lines.push(DiffLine {
                line_no: i + 1,
                kind: "added".into(),
                text: new_line.to_string(),
            });
        }
    }

    Ok(ConfigDiffPreview {
        config_path: config_path.to_string(),
        format: format.to_string(),
        changed_count,
        lines: diff_lines,
    })
}

fn apply_patch_in_memory(
    original_text: &str,
    format: &str,
    changes: &[SettingChange],
) -> (String, usize) {
    match format {
        "json" => patch_json_text(original_text, changes),
        "valve_kv" => patch_valve_kv_text(original_text, changes),
        "xml" => patch_xml_text(original_text, changes),
        _ => patch_ini_text(original_text, changes),
    }
}

fn is_executable_running(exe_name: Option<&str>) -> bool {
    let Some(target) = exe_name else {
        return false;
    };
    let needle = target.to_lowercase();
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes()
        .values()
        .any(|p| p.name().to_string_lossy().to_lowercase() == needle)
}

pub fn apply_changes_safely(
    game_id: &str,
    game_name: &str,
    exe_name: Option<&str>,
    config_path: &str,
    format: &str,
    target_mode: &str,
    changes: &[SettingChange],
) -> ApplyResult {
    if is_executable_running(exe_name) {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: format!(
                "Anti-Cheat ve dosya güvenliği için {} çalışırken config değiştirilemez. Önce oyunu kapat.",
                game_name
            ),
        };
    }

    let path = PathBuf::from(config_path);
    if !path.exists() {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: "Config dosyası diskte bulunamadı.".into(),
        };
    }

    // If Steam Cloud Read-Only shield was active, temporarily unlock before atomic write
    let was_locked = fs::metadata(&path)
        .map(|m| m.permissions().readonly())
        .unwrap_or(false);
    if was_locked {
        let _ = set_config_readonly_lock(config_path, false);
    }

    let raw_bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            return ApplyResult {
                success: false,
                snapshot: None,
                applied_count: 0,
                message: format!("Config dosyası okunamadı: {}", e),
            };
        }
    };

    let sha = compute_sha256(&raw_bytes);
    let snap_id = Uuid::new_v4().to_string();
    let backup_path = get_snapshots_dir().join(format!("{}.bak", snap_id));

    if let Err(e) = fs::write(&backup_path, &raw_bytes) {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: format!("Yedek snapshot oluşturulamadı: {}", e),
        };
    }

    let original_text = String::from_utf8_lossy(&raw_bytes).to_string();
    let (updated_text, applied_count) = apply_patch_in_memory(&original_text, format, changes);

    let tmp_path = path.with_extension("frameforge.tmp");
    if let Err(e) = fs::write(&tmp_path, updated_text.as_bytes()) {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: format!("Geçici dosya yazılamadı (izin hatası olabilir): {}", e),
        };
    }

    if let Err(e) = fs::rename(&tmp_path, &path) {
        if let Err(e2) = fs::copy(&tmp_path, &path) {
            let _ = fs::remove_file(&tmp_path);
            return ApplyResult {
                success: false,
                snapshot: None,
                applied_count: 0,
                message: format!("Atomik yazma başarısız: {} / {}", e, e2),
            };
        }
        let _ = fs::remove_file(&tmp_path);
    }

    if was_locked {
        let _ = set_config_readonly_lock(config_path, true);
    }

    let mut all = load_snapshots();
    let has_baseline = all
        .iter()
        .any(|s| s.game_id == game_id && s.original_path == config_path && s.is_original_baseline);

    let record = SnapshotRecord {
        id: snap_id,
        game_id: game_id.to_string(),
        game_name: game_name.to_string(),
        original_path: config_path.to_string(),
        backup_path: backup_path.to_string_lossy().to_string(),
        sha256: sha,
        target_mode: target_mode.to_string(),
        created_at: Utc::now().to_rfc3339(),
        changes_count: applied_count,
        is_original_baseline: !has_baseline,
    };

    all.insert(0, record.clone());
    let _ = save_snapshots(&all);

    ApplyResult {
        success: true,
        snapshot: Some(record),
        applied_count,
        message: format!(
            "{} ayar başarıyla uygulandı. SHA-256 doğrulamalı yedek kasa içine kaydedildi.",
            applied_count
        ),
    }
}

fn patch_ini_text(content: &str, changes: &[SettingChange]) -> (String, usize) {
    let line_ending = if content.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let mut applied_keys: HashMap<String, bool> = HashMap::new();
    let mut count = 0usize;

    for change in changes {
        let mut found = false;
        for line in &mut lines {
            let trimmed = line.trim();
            if trimmed.starts_with(';') || trimmed.starts_with('#') || trimmed.starts_with('[') {
                continue;
            }
            if let Some((k, _)) = trimmed.split_once('=') {
                if k.trim().eq_ignore_ascii_case(&change.key) {
                    *line = format!("{}={}", k.trim(), change.recommended_value);
                    found = true;
                    count += 1;
                    break;
                }
            }
        }
        applied_keys.insert(change.key.clone(), found);
    }

    for change in changes {
        if *applied_keys.get(&change.key).unwrap_or(&false) {
            continue;
        }
        let target_sec = change.section.as_deref().unwrap_or("[ScalabilityGroups]");
        let sec_header = if target_sec.starts_with('[') {
            target_sec.to_string()
        } else {
            format!("[{}]", target_sec)
        };

        if let Some(pos) = lines
            .iter()
            .position(|l| l.trim().eq_ignore_ascii_case(&sec_header))
        {
            lines.insert(pos + 1, format!("{}={}", change.key, change.recommended_value));
            count += 1;
        } else {
            lines.push(String::new());
            lines.push(sec_header);
            lines.push(format!("{}={}", change.key, change.recommended_value));
            count += 1;
        }
    }

    (lines.join(line_ending) + line_ending, count)
}

fn patch_valve_kv_text(content: &str, changes: &[SettingChange]) -> (String, usize) {
    let mut updated = content.to_string();
    let mut count = 0usize;

    for change in changes {
        let pattern = format!(r#"("{}"\s+)"([^"]*)""#, regex::escape(&change.key));
        if let Ok(re) = Regex::new(&pattern) {
            if re.is_match(&updated) {
                let replacement = format!(r#"${{1}}"{}""#, change.recommended_value);
                updated = re.replace(&updated, replacement.as_str()).to_string();
                count += 1;
            }
        }
    }

    (updated, count)
}

fn patch_xml_text(content: &str, changes: &[SettingChange]) -> (String, usize) {
    let mut updated = content.to_string();
    let mut count = 0usize;

    for change in changes {
        let esc = regex::escape(&change.key);
        // Attribute form: <ShadowQuality value="2" />
        let pat_attr = format!(r#"(<{}\s+value=")([^"]*)(")"#, esc);
        if let Ok(re_a) = Regex::new(&pat_attr) {
            if re_a.is_match(&updated) {
                let rep = format!(r#"${{1}}{}${{3}}"#, change.recommended_value);
                updated = re_a.replace(&updated, rep.as_str()).to_string();
                count += 1;
                continue;
            }
        }
        // Inner text form: <volumetricQuality>kSettingLevel_High</volumetricQuality>
        let pat_tag = format!(r#"(<{}>)([^<\r\n]+)(</{}>)"#, esc, esc);
        if let Ok(re_t) = Regex::new(&pat_tag) {
            if re_t.is_match(&updated) {
                let rep = format!(r#"${{1}}{}${{3}}"#, change.recommended_value);
                updated = re_t.replace(&updated, rep.as_str()).to_string();
                count += 1;
            }
        }
    }

    (updated, count)
}

fn patch_json_text(content: &str, changes: &[SettingChange]) -> (String, usize) {
    let Ok(mut val) = serde_json::from_str::<serde_json::Value>(content) else {
        return (content.to_string(), 0);
    };
    let mut count = 0usize;

    if let Some(arr) = val.get_mut("data").and_then(|d| d.as_array_mut()) {
        for group in arr {
            if let Some(opts) = group.get_mut("options").and_then(|o| o.as_array_mut()) {
                for opt in opts {
                    let name = opt
                        .get("name")
                        .and_then(|n| n.as_str())
                        .unwrap_or("")
                        .to_string();
                    if let Some(change) = changes.iter().find(|c| c.key == name) {
                        if let Some(v) = opt.get_mut("value") {
                            if v.is_boolean() {
                                if let Ok(b) = change.recommended_value.parse::<bool>() {
                                    *v = serde_json::Value::Bool(b);
                                    count += 1;
                                }
                            } else if v.is_i64() {
                                if let Ok(i) = change.recommended_value.parse::<i64>() {
                                    *v = serde_json::Value::Number(i.into());
                                    count += 1;
                                }
                            } else if v.is_f64() {
                                if let Ok(f) = change.recommended_value.parse::<f64>() {
                                    if let Some(num) = serde_json::Number::from_f64(f) {
                                        *v = serde_json::Value::Number(num);
                                        count += 1;
                                    }
                                }
                            } else {
                                *v = serde_json::Value::String(change.recommended_value.clone());
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    } else if let Some(obj) = val.as_object_mut() {
        for change in changes {
            if let Some(v) = obj.get_mut(&change.key) {
                if v.is_boolean() {
                    if let Ok(b) = change.recommended_value.parse::<bool>() {
                        *v = serde_json::Value::Bool(b);
                        count += 1;
                    }
                } else if v.is_i64() {
                    if let Ok(i) = change.recommended_value.parse::<i64>() {
                        *v = serde_json::Value::Number(i.into());
                        count += 1;
                    }
                } else {
                    *v = serde_json::Value::String(change.recommended_value.clone());
                    count += 1;
                }
            }
        }
    }

    match serde_json::to_string_pretty(&val) {
        Ok(s) => (s, count),
        Err(_) => (content.to_string(), 0),
    }
}

pub fn rollback_snapshot(snapshot_id: &str) -> Result<String, String> {
    let all = load_snapshots();
    let snap = all
        .iter()
        .find(|s| s.id == snapshot_id)
        .ok_or_else(|| "Snapshot bulunamadı.".to_string())?;

    let backup_bytes =
        fs::read(&snap.backup_path).map_err(|e| format!("Yedek dosyası okunamadı: {}", e))?;

    let actual_sha = compute_sha256(&backup_bytes);
    if actual_sha != snap.sha256 {
        return Err(
            "Yedek dosyasının SHA-256 doğrulaması başarısız! Dosya bütünlüğü bozulmuş.".into(),
        );
    }

    // Unlock read-only shield if active before restoring original file
    let _ = set_config_readonly_lock(&snap.original_path, false);

    fs::write(&snap.original_path, &backup_bytes)
        .map_err(|e| format!("Orijinal dosya geri yüklenemedi: {}", e))?;

    Ok(format!(
        "{} için orijinal ayarlar SHA-256 doğrulamasıyla eksiksiz geri yüklendi.",
        snap.game_name
    ))
}

/// Restores the very first untouched pre-FrameForge original baseline config for a game!
pub fn restore_game_original(game_id: &str) -> Result<String, String> {
    let all = load_snapshots();
    // Prefer explicitly tagged original baseline; fallback to oldest snapshot for this game_id
    let target = all
        .iter()
        .find(|s| s.game_id == game_id && s.is_original_baseline)
        .or_else(|| all.iter().rev().find(|s| s.game_id == game_id))
        .ok_or_else(|| "Bu oyun için henüz optimize edilmemiş orijinal yedek bulunamadı.".to_string())?;

    rollback_snapshot(&target.id)
}

/// Steam Cloud Overwrite Shield: toggles Windows Read-Only attribute on a game's config file
/// so launchers or cloud sync cannot silently overwrite Pareto-tuned graphics settings.
pub fn set_config_readonly_lock(config_path: &str, locked: bool) -> Result<bool, String> {
    let p = PathBuf::from(config_path);
    if !p.exists() {
        return Err("Config dosyası bulunamadı.".into());
    }
    let meta = fs::metadata(&p).map_err(|e| e.to_string())?;
    let mut perms = meta.permissions();
    perms.set_readonly(locked);
    fs::set_permissions(&p, perms).map_err(|e| format!("Dosya izni değiştirilemedi: {}", e))?;
    Ok(locked)
}
