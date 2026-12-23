use crate::config_engine::get_app_data_dir;
use crate::models::{BoostTimelineEntry, WinBoostOverview, WinBoostTweak};
use chrono::Utc;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
#[cfg(windows)]
use winreg::RegKey;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn timeline_path() -> PathBuf {
    get_app_data_dir().join("boost_timeline.json")
}

pub fn load_timeline() -> Vec<BoostTimelineEntry> {
    fs::read_to_string(timeline_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<BoostTimelineEntry>>(&s).ok())
        .unwrap_or_default()
}

fn save_timeline(entries: &[BoostTimelineEntry]) {
    if let Ok(text) = serde_json::to_string_pretty(entries) {
        let _ = fs::write(timeline_path(), text);
    }
}

fn push_timeline(tweak_id: &str, title: &str, prev: &str, new_val: &str) {
    let mut list = load_timeline();
    list.insert(
        0,
        BoostTimelineEntry {
            id: format!("bt_{}", Utc::now().timestamp_millis()),
            tweak_id: tweak_id.into(),
            title: title.into(),
            previous_value: prev.into(),
            new_value: new_val.into(),
            applied_at: Utc::now().to_rfc3339(),
        },
    );
    list.truncate(40);
    save_timeline(&list);
}

#[cfg(windows)]
fn read_hkcu_u32(subkey: &str, name: &str) -> Option<u32> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(subkey, KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<u32, _>(name).ok())
}

#[cfg(windows)]
fn read_hkcu_str(subkey: &str, name: &str) -> Option<String> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(subkey, KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<String, _>(name).ok())
}

#[cfg(windows)]
fn write_hkcu_u32(subkey: &str, name: &str, val: u32) -> Result<(), String> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey_with_flags(subkey, KEY_WRITE)
        .map_err(|e| e.to_string())?;
    key.set_value(name, &val).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn write_hkcu_str(subkey: &str, name: &str, val: &str) -> Result<(), String> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey_with_flags(subkey, KEY_WRITE)
        .map_err(|e| e.to_string())?;
    key.set_value(name, &val).map_err(|e| e.to_string())
}

fn read_active_power_plan_name() -> String {
    #[cfg(windows)]
    {
        if let Ok(out) = Command::new("powercfg")
            .arg("/getactivescheme")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let s = String::from_utf8_lossy(&out.stdout);
            if let Some(start) = s.find('(') {
                if let Some(end) = s.rfind(')') {
                    return s[start + 1..end].trim().to_string();
                }
            }
        }
    }
    "Dengeli".into()
}

/// Inspects 100% safe, transparent, reversible Windows gaming tweaks (NEVER touches Defender / HVCI / Spectre!).
pub fn inspect_win_boost() -> WinBoostOverview {
    #[cfg(windows)]
    let (game_mode, game_dvr, mouse_speed, windowed_opt, transparency) = {
        let gm = read_hkcu_u32(r"Software\Microsoft\GameBar", "AutoGameModeEnabled").unwrap_or(1);
        let dvr = read_hkcu_u32(r"System\GameConfigStore", "GameDVR_Enabled").unwrap_or(1);
        let ms = read_hkcu_str(r"Control Panel\Mouse", "MouseSpeed").unwrap_or_else(|| "1".into());
        let dx_str = read_hkcu_str(r"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings")
            .unwrap_or_default();
        let wopt = dx_str.contains("SwapEffectUpgradeEnable=1");
        let transp = read_hkcu_u32(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
        )
        .unwrap_or(1);
        (gm, dvr, ms, wopt, transp)
    };

    #[cfg(not(windows))]
    let (game_mode, game_dvr, mouse_speed, windowed_opt, transparency) =
        (1u32, 0u32, "0".to_string(), true, 0u32);

    let power_name = read_active_power_plan_name();
    let power_is_high = power_name.to_lowercase().contains("high")
        || power_name.to_lowercase().contains("yüksek")
        || power_name.to_lowercase().contains("ultimate")
        || power_name.to_lowercase().contains("nihai");

    let tweaks = vec![
        WinBoostTweak {
            id: "game_mode".into(),
            title: "Windows Oyun Modu (Game Mode)".into(),
            category: "CPU / Zamanlayıcı".into(),
            summary: "Oyun açıkken Windows Update yeniden başlatmalarını durdurur ve CPU çekirdeklerini (özellikle AMD X3D / Hibrit) oyuna önceliklendirir.".into(),
            what_changes: r"HKCU\Software\Microsoft\GameBar → AutoGameModeEnabled = 1".into(),
            current_value: if game_mode == 1 { "Açık (1)".into() } else { "Kapalı (0)".into() },
            optimal_value: "Açık (1)".into(),
            is_applied: game_mode == 1,
            safety_badge: "Zero-Risk · Anında Geri Alınır".into(),
        },
        WinBoostTweak {
            id: "disable_gamedvr".into(),
            title: "Xbox Game DVR & Arka Plan Kaydını Kapat".into(),
            category: "FPS & %1 Low".into(),
            summary: "Sessizce arka planda çalışan ekran kaydı tamponunu kapatarak GPU/VRAM yükünü ve mikro-takılmaları azaltır.".into(),
            what_changes: r"HKCU\System\GameConfigStore → GameDVR_Enabled = 0 & HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR → AppCaptureEnabled = 0".into(),
            current_value: if game_dvr == 0 { "Kapalı (0)".into() } else { "Açık (1)".into() },
            optimal_value: "Kapalı (0)".into(),
            is_applied: game_dvr == 0,
            safety_badge: "Zero-Risk · Anında Geri Alınır".into(),
        },
        WinBoostTweak {
            id: "raw_mouse".into(),
            title: "Fare İvmesini (Pointer Precision) Kapat".into(),
            category: "E-Spor / Input Lag".into(),
            summary: "Windows'un yapay fare hızlandırmasını kapatarak CS2, VALORANT ve Apex'te %100 birebir kas hafızası nişan doğruluğu sağlar.".into(),
            what_changes: r"HKCU\Control Panel\Mouse → MouseSpeed = 0, MouseThreshold1 = 0, MouseThreshold2 = 0".into(),
            current_value: if mouse_speed == "0" { "Kapalı (1:1 Raw)".into() } else { "Açık (İvmeli)".into() },
            optimal_value: "Kapalı (1:1 Raw)".into(),
            is_applied: mouse_speed == "0",
            safety_badge: "Zero-Risk · Anında Geri Alınır".into(),
        },
        WinBoostTweak {
            id: "windowed_dx11_opt".into(),
            title: "Pencereli Oyun Optimizasyonu (DirectX Flip Model)".into(),
            category: "Gecikme (Latency)".into(),
            summary: "Borderless/Windowed DX10/DX11 oyunları modern Flip sunum modeline yükselterek input lag'i düşürür ve VRR/G-Sync'i iyileştirir.".into(),
            what_changes: r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences → DirectXUserGlobalSettings += SwapEffectUpgradeEnable=1".into(),
            current_value: if windowed_opt { "Aktif".into() } else { "Varsayılan".into() },
            optimal_value: "Aktif".into(),
            is_applied: windowed_opt,
            safety_badge: "Zero-Risk · Windows 11 Resmi".into(),
        },
        WinBoostTweak {
            id: "power_high_perf".into(),
            title: "Yüksek Performans Güç Planı".into(),
            category: "CPU Boost".into(),
            summary: "İşlemcinin oyun sırasında agresif uyku (C-State / Core Parking) geçişleriyle %1 Low FPS düşürmesini engeller.".into(),
            what_changes: "powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c".into(),
            current_value: power_name,
            optimal_value: "Yüksek Performans".into(),
            is_applied: power_is_high,
            safety_badge: "Zero-Risk · Tek Tıkla Dengeli'ye Döner".into(),
        },
        WinBoostTweak {
            id: "disable_transparency".into(),
            title: "Windows Şeffaflık Efektlerini Kapat (DWM Rahatlatma)".into(),
            category: "GPU / DWM".into(),
            summary: "Arka planda çalışan masaüstü bulanıklık (Acrylic/Mica) kompozitör yükünü kapatarak özellikle alt-tab ve düşük VRAM'li sistemleri rahatlatır.".into(),
            what_changes: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize → EnableTransparency = 0".into(),
            current_value: if transparency == 0 { "Kapalı (0)".into() } else { "Açık (1)".into() },
            optimal_value: "Kapalı (0)".into(),
            is_applied: transparency == 0,
            safety_badge: "Zero-Risk · Anında Geri Alınır".into(),
        },
    ];

    WinBoostOverview {
        tweaks,
        timeline: load_timeline(),
        security_guarantee: "Güvenlik Garantisi: FrameForge ASLA Windows Defender, Bellek Bütünlüğü (HVCI), Çekirdek Yalıtımı veya Spectre güvenlik korumalarını kapatmaz ve WinRing0 sürücüsü kurmaz.".into(),
    }
}

/// Applies or reverts an individual safe Windows tweak and logs the change to the rollback timeline!
pub fn toggle_win_boost_tweak(tweak_id: &str, enable: bool) -> Result<WinBoostOverview, String> {
    #[cfg(windows)]
    {
        match tweak_id {
            "game_mode" => {
                let target = if enable { 1u32 } else { 0u32 };
                write_hkcu_u32(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", target)?;
                push_timeline(
                    "game_mode",
                    "Windows Oyun Modu",
                    if enable { "0" } else { "1" },
                    if enable { "1 (Açık)" } else { "0 (Kapalı)" },
                );
            }
            "disable_gamedvr" => {
                let target = if enable { 0u32 } else { 1u32 };
                write_hkcu_u32(r"System\GameConfigStore", "GameDVR_Enabled", target)?;
                let _ = write_hkcu_u32(
                    r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                    "AppCaptureEnabled",
                    target,
                );
                push_timeline(
                    "disable_gamedvr",
                    "Xbox Game DVR",
                    if enable { "Açık (1)" } else { "Kapalı (0)" },
                    if enable { "Kapalı (0)" } else { "Açık (1)" },
                );
            }
            "raw_mouse" => {
                if enable {
                    write_hkcu_str(r"Control Panel\Mouse", "MouseSpeed", "0")?;
                    write_hkcu_str(r"Control Panel\Mouse", "MouseThreshold1", "0")?;
                    write_hkcu_str(r"Control Panel\Mouse", "MouseThreshold2", "0")?;
                } else {
                    write_hkcu_str(r"Control Panel\Mouse", "MouseSpeed", "1")?;
                    write_hkcu_str(r"Control Panel\Mouse", "MouseThreshold1", "6")?;
                    write_hkcu_str(r"Control Panel\Mouse", "MouseThreshold2", "10")?;
                }
                push_timeline(
                    "raw_mouse",
                    "Fare İvmesi (Pointer Precision)",
                    if enable { "Açık" } else { "Kapalı" },
                    if enable { "Kapalı (1:1 Raw)" } else { "Açık (Varsayılan)" },
                );
            }
            "windowed_dx11_opt" => {
                let cur = read_hkcu_str(
                    r"Software\Microsoft\DirectX\UserGpuPreferences",
                    "DirectXUserGlobalSettings",
                )
                .unwrap_or_default();
                let next = if enable {
                    if cur.contains("SwapEffectUpgradeEnable=") {
                        cur.replace("SwapEffectUpgradeEnable=0", "SwapEffectUpgradeEnable=1")
                    } else if cur.is_empty() {
                        "SwapEffectUpgradeEnable=1;".into()
                    } else {
                        format!("{};SwapEffectUpgradeEnable=1;", cur.trim_end_matches(';'))
                    }
                } else {
                    cur.replace("SwapEffectUpgradeEnable=1", "SwapEffectUpgradeEnable=0")
                };
                write_hkcu_str(
                    r"Software\Microsoft\DirectX\UserGpuPreferences",
                    "DirectXUserGlobalSettings",
                    &next,
                )?;
                push_timeline(
                    "windowed_dx11_opt",
                    "Pencereli Oyun DirectX Flip",
                    if enable { "Varsayılan" } else { "Aktif" },
                    if enable { "Aktif" } else { "Varsayılan" },
                );
            }
            "power_high_perf" => {
                let guid = if enable {
                    "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"
                } else {
                    "381b4222-f694-41f0-9685-ff5bb260df2e"
                };
                let out = Command::new("powercfg")
                    .args(["/setactive", guid])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output()
                    .map_err(|e| e.to_string())?;
                if !out.status.success() {
                    return Err("Bu sistemde Yüksek Performans GUID'i bulunamadı (Modern Standby laptop olabilir).".into());
                }
                push_timeline(
                    "power_high_perf",
                    "Windows Güç Planı",
                    if enable { "Dengeli" } else { "Yüksek Performans" },
                    if enable { "Yüksek Performans" } else { "Dengeli" },
                );
            }
            "disable_transparency" => {
                let target = if enable { 0u32 } else { 1u32 };
                write_hkcu_u32(
                    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "EnableTransparency",
                    target,
                )?;
                push_timeline(
                    "disable_transparency",
                    "Windows Şeffaflık Efektleri",
                    if enable { "Açık (1)" } else { "Kapalı (0)" },
                    if enable { "Kapalı (0)" } else { "Açık (1)" },
                );
            }
            _ => return Err("Bilinmeyen ayar kimliği.".into()),
        }
    }
    Ok(inspect_win_boost())
}

/// Applies all safe recommended Windows boosts in 1 click (skipping any already optimal).
pub fn apply_all_safe_boosts() -> WinBoostOverview {
    let cur = inspect_win_boost();
    for tw in cur.tweaks {
        if !tw.is_applied {
            let _ = toggle_win_boost_tweak(&tw.id, true);
        }
    }
    inspect_win_boost()
}
