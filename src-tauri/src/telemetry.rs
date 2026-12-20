use crate::config_engine::get_app_data_dir;
use crate::gpu_pdh;
use crate::hardware::{query_nvml_metrics, query_primary_vram_live};
use crate::models::{
    BackgroundHog, BottleneckAnalysis, DetectedGame, LiveTelemetryPoint, TelemetrySession,
};
use crate::presentmon;
use chrono::Utc;
use std::fs;
use std::path::PathBuf;
use sysinfo::System;
use uuid::Uuid;

fn sessions_file_path() -> PathBuf {
    get_app_data_dir().join("telemetry_sessions.json")
}

pub fn load_sessions() -> Vec<TelemetrySession> {
    if let Ok(text) = fs::read_to_string(sessions_file_path()) {
        if let Ok(list) = serde_json::from_str::<Vec<TelemetrySession>>(&text) {
            return list;
        }
    }
    Vec::new()
}

pub fn save_session(session: TelemetrySession) -> Result<Vec<TelemetrySession>, String> {
    let mut all = load_sessions();
    all.insert(0, session);
    if all.len() > 40 {
        all.truncate(40);
    }
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    fs::write(sessions_file_path(), text).map_err(|e| e.to_string())?;
    Ok(all)
}

/// Captures one zero-injection, anti-cheat safe real-time telemetry sample from the OS
/// including live Intel PresentMon ETW FPS / 1% Low / GPU Busy metrics when active!
pub fn sample_live_telemetry(known_games: &[DetectedGame]) -> LiveTelemetryPoint {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    std::thread::sleep(std::time::Duration::from_millis(120));
    sys.refresh_cpu_all();
    sys.refresh_memory();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let cpu_usage_pct = sys.global_cpu_usage();
    let peak_core_pct = sys
        .cpus()
        .iter()
        .map(|c| c.cpu_usage())
        .fold(0.0f32, f32::max);

    let ram_total_gb = (sys.total_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let ram_used_gb = (sys.used_memory() as f64) / (1024.0 * 1024.0 * 1024.0);

    #[cfg(windows)]
    let (vram_used_mb, vram_budget_mb) = query_primary_vram_live();
    #[cfg(not(windows))]
    let (vram_used_mb, vram_budget_mb) = (0u64, 1u64);

    let vram_pressure_pct = if vram_budget_mb > 0 {
        ((vram_used_mb as f32 / vram_budget_mb as f32) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    let nvml = query_nvml_metrics();
    let (nvml_gpu_pct, gpu_temp_c, gpu_clock_mhz, gpu_power_w) = if let Some(m) = nvml {
        (
            m.utilization_pct.map(|u| u as f32),
            m.temperature_c,
            m.clock_mhz,
            m.power_draw_w,
        )
    } else {
        (None, None, None, None)
    };
    // Vendor-independent fallback: native Win32 PDH GPU 3D utilization for AMD Radeon & Intel Arc/iGPU!
    let gpu_usage_pct = nvml_gpu_pct.or_else(gpu_pdh::sample_universal_gpu_usage);

    let pm = presentmon::get_live_frame_metrics();

    let mut active_game: Option<String> = None;
    let mut active_game_pid: Option<u32> = None;
    let mut active_game_cpu_pct: f32 = 0.0;
    let mut active_game_ram_mb: u64 = 0;

    let known_exes: Vec<(String, String)> = known_games
        .iter()
        .filter_map(|g| {
            g.executable_name
                .as_ref()
                .map(|e| (e.to_lowercase(), g.name.clone()))
        })
        .collect();

    let fallback_exes = [
        ("cs2.exe", "Counter-Strike 2"),
        ("valorant-win64-shipping.exe", "VALORANT"),
        ("cyberpunk2077.exe", "Cyberpunk 2077"),
        ("fortniteclient-win64-shipping.exe", "Fortnite"),
        ("r5apex.exe", "Apex Legends"),
        ("gta5.exe", "Grand Theft Auto V"),
        ("rdr2.exe", "Red Dead Redemption 2"),
        ("eldenring.exe", "Elden Ring"),
        ("league of legends.exe", "League of Legends"),
        ("dota2.exe", "Dota 2"),
        ("tslgame.exe", "PUBG: BATTLEGROUNDS"),
        ("rustclient.exe", "Rust"),
    ];

    let core_count = sys.cpus().len().max(1) as f32;

    for (pid, proc_) in sys.processes() {
        let pname = proc_.name().to_string_lossy().to_lowercase();
        let matched = known_exes
            .iter()
            .find(|(exe, _)| *exe == pname)
            .map(|(_, gname)| gname.clone())
            .or_else(|| {
                fallback_exes
                    .iter()
                    .find(|(exe, _)| *exe == pname)
                    .map(|(_, gname)| gname.to_string())
            });

        if let Some(gname) = matched {
            let mem_mb = proc_.memory() / (1024 * 1024);
            if mem_mb >= active_game_ram_mb {
                active_game = Some(gname);
                active_game_pid = Some(pid.as_u32());
                active_game_cpu_pct = (proc_.cpu_usage() / core_count).clamp(0.0, 100.0);
                active_game_ram_mb = mem_mb;
            }
        }
    }

    LiveTelemetryPoint {
        timestamp_ms: Utc::now().timestamp_millis(),
        cpu_usage_pct: (cpu_usage_pct * 10.0).round() / 10.0,
        peak_core_pct: (peak_core_pct * 10.0).round() / 10.0,
        gpu_usage_pct,
        gpu_temp_c,
        gpu_clock_mhz,
        gpu_power_w,
        vram_used_mb,
        vram_budget_mb,
        vram_pressure_pct: (vram_pressure_pct * 10.0).round() / 10.0,
        ram_used_gb: (ram_used_gb * 10.0).round() / 10.0,
        ram_total_gb: (ram_total_gb * 10.0).round() / 10.0,
        active_game,
        active_game_pid,
        active_game_cpu_pct: (active_game_cpu_pct * 10.0).round() / 10.0,
        active_game_ram_mb,
        fps: pm.as_ref().map(|p| p.avg_fps),
        one_pct_low_fps: pm.as_ref().map(|p| p.one_pct_low_fps),
        zero_one_pct_low_fps: pm.as_ref().map(|p| p.zero_one_pct_low_fps),
        stutter_score_pct: pm.as_ref().map(|p| p.stutter_score_pct),
        frame_pacing_grade: pm.as_ref().map(|p| p.frame_pacing_grade.clone()),
        frametime_ms: pm.as_ref().map(|p| p.avg_frametime_ms),
        gpu_busy_ms: pm.as_ref().and_then(|p| p.avg_gpu_busy_ms),
        cpu_wait_ms: pm.as_ref().and_then(|p| p.avg_cpu_wait_ms),
    }
}

/// Deterministic physics-based bottleneck classification from a recorded telemetry window,
/// upgraded with Intel PresentMon Golden Rule (`FrameTime vs GPU Busy`).
pub fn analyze_telemetry_window(samples: &[LiveTelemetryPoint]) -> BottleneckAnalysis {
    if samples.is_empty() {
        return BottleneckAnalysis {
            primary_bottleneck: "Balanced".into(),
            confidence_pct: 50,
            severity: "low".into(),
            diagnosis_tr:
                "Henüz yeterli telemetri örneği toplanmadı. Canlı İzleyiciyi başlatıp kısa süre test et."
                    .into(),
            recommended_actions: vec![
                "Canlı Telemetri oturumu başlatıp 30–60 saniye oyun oyna.".into()
            ],
            avg_cpu_pct: 0.0,
            avg_peak_core_pct: 0.0,
            avg_gpu_pct: None,
            max_gpu_temp_c: None,
            max_vram_pressure_pct: 0.0,
            avg_fps: None,
            one_pct_low_fps: None,
            avg_frametime_ms: None,
            avg_gpu_busy_ms: None,
        };
    }

    let n = samples.len() as f32;
    let avg_cpu_pct = (samples.iter().map(|s| s.cpu_usage_pct).sum::<f32>() / n * 10.0).round() / 10.0;
    let avg_peak_core_pct =
        (samples.iter().map(|s| s.peak_core_pct).sum::<f32>() / n * 10.0).round() / 10.0;
    let max_vram_pressure_pct = (samples
        .iter()
        .map(|s| s.vram_pressure_pct)
        .fold(0.0f32, f32::max)
        * 10.0)
        .round()
        / 10.0;

    let max_ram_pct = samples
        .iter()
        .map(|s| {
            if s.ram_total_gb > 0.0 {
                (s.ram_used_gb / s.ram_total_gb * 100.0) as f32
            } else {
                0.0
            }
        })
        .fold(0.0f32, f32::max);

    let gpu_vals: Vec<f32> = samples.iter().filter_map(|s| s.gpu_usage_pct).collect();
    let avg_gpu_pct = if !gpu_vals.is_empty() {
        Some((gpu_vals.iter().sum::<f32>() / gpu_vals.len() as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    let max_gpu_temp_c = samples.iter().filter_map(|s| s.gpu_temp_c).max();

    let fps_vals: Vec<f32> = samples.iter().filter_map(|s| s.fps).collect();
    let avg_fps = if !fps_vals.is_empty() {
        Some((fps_vals.iter().sum::<f32>() / fps_vals.len() as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    let low_vals: Vec<f32> = samples.iter().filter_map(|s| s.one_pct_low_fps).collect();
    let one_pct_low_fps = if !low_vals.is_empty() {
        Some((low_vals.iter().sum::<f32>() / low_vals.len() as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    let ft_vals: Vec<f32> = samples.iter().filter_map(|s| s.frametime_ms).collect();
    let avg_frametime_ms = if !ft_vals.is_empty() {
        Some((ft_vals.iter().sum::<f32>() / ft_vals.len() as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    let gb_vals: Vec<f32> = samples.iter().filter_map(|s| s.gpu_busy_ms).collect();
    let avg_gpu_busy_ms = if !gb_vals.is_empty() {
        Some((gb_vals.iter().sum::<f32>() / gb_vals.len() as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    let make = |bn: &str, conf: u32, sev: &str, diag: String, actions: Vec<String>| BottleneckAnalysis {
        primary_bottleneck: bn.into(),
        confidence_pct: conf,
        severity: sev.into(),
        diagnosis_tr: diag,
        recommended_actions: actions,
        avg_cpu_pct,
        avg_peak_core_pct,
        avg_gpu_pct,
        max_gpu_temp_c,
        max_vram_pressure_pct,
        avg_fps,
        one_pct_low_fps,
        avg_frametime_ms,
        avg_gpu_busy_ms,
    };

    // Priority 1: Thermal Throttling
    if let Some(temp) = max_gpu_temp_c {
        if temp >= 86 {
            return make(
                "Thermal Throttling",
                95,
                "high",
                format!(
                    "GPU sıcaklığı {}°C'ye ulaştı! Kart termal koruma nedeniyle saat hızını düşürüyor (thermal throttle).",
                    temp
                ),
                vec![
                    "Pareto Optimizasyon'da 'Sessiz & Serin' profilini seçip akıllı FPS kilidi koy.".into(),
                    "DLSS/FSR Quality açarak GPU güç tüketimini %20–30 azalt.".into(),
                ],
            );
        }
    }

    // Priority 2: VRAM Spillover
    if max_vram_pressure_pct >= 90.0 {
        return make(
            "VRAM Spillover",
            94,
            "high",
            format!(
                "VRAM kullanımı DXGI bütçesinin %{:.1}'ine dayandı! Sistem RAM'ine taşma (spillover) nedeniyle şiddetli mikrotakılma (stutter) oluşuyor.",
                max_vram_pressure_pct
            ),
            vec![
                "Doku Kalitesi (Textures) ayarını bir kademe düşür (Ultra → High).".into(),
                "Ray Tracing açıksa kapat (1.5–2.5 GB VRAM boşaltır).".into(),
            ],
        );
    }

    // Priority 3: PresentMon Golden Rule (FrameTime vs GPU Busy mathematical proof!)
    if let (Some(ft), Some(gb)) = (avg_frametime_ms, avg_gpu_busy_ms) {
        let delta = ft - gb;
        if delta >= 3.2 {
            return make(
                "CPU-Bound (PresentMon GPU Busy)",
                96,
                "high",
                format!(
                    "PresentMon matematiksel kanıtı: Ortalama FrameTime {:.1} ms iken GPU Busy yalnızca {:.1} ms! Ekran kartı her karede {:.1} ms boyunca CPU'yu boşta bekliyor.",
                    ft, gb, delta
                ),
                vec![
                    "Çözünürlük düşürmek FPS artırmaz! Crowd Density, Shadows, Foliage ve View Distance gibi CPU-ağır ayarları düşür.".into(),
                    "Pareto Optimizasyon'da Telemetri Geri Beslemesi açıkken yeniden hesapla.".into(),
                ],
            );
        } else if ft > 0.0 && (gb / ft) >= 0.88 {
            return make(
                "GPU-Bound",
                96,
                "medium",
                format!(
                    "PresentMon kanıtı: GPU Busy ({:.1} ms) ≈ FrameTime ({:.1} ms). Ekran kartı %100 verimle besleniyor; daha fazla FPS için GPU efektlerini Pareto ile optimize et.",
                    gb, ft
                ),
                vec![
                    "Volumetrik Sis, Global Illumination ve Yansımaları bir kademe düşür.".into(),
                    "DLSS / FSR / XeSS Kalite (Quality) aç.".into(),
                ],
            );
        }
    }

    // Priority 4: RAM Pagefile Pressure
    if max_ram_pct >= 90.0 {
        return make(
            "RAM Pressure",
            89,
            "high",
            format!(
                "Sistem RAM doluluğu %{:.0}'e çıktı! Pagefile taşması saniyelik donmalara yol açar.",
                max_ram_pct
            ),
            vec![
                "Arka Plan Kaynak Hırsızları listesindeki ağır tarayıcı/uygulamaları kapat.".into(),
            ],
        );
    }

    // Priority 5: CPU Single-Thread Bound
    let gpu_underutilized = avg_gpu_pct.map(|g| g < 82.0).unwrap_or(true);
    if avg_peak_core_pct >= 86.0 && gpu_underutilized {
        return make(
            "CPU Single-Thread Bound",
            88,
            "medium",
            format!(
                "Genel CPU %{:.0} görünse de en yoğun tek çekirdek %{:.0}'de tıkanıyor! Klasik tek-çekirdek oyun darboğazı.",
                avg_cpu_pct, avg_peak_core_pct
            ),
            vec![
                "Crowd Density, Shadows, Foliage ve View Distance ayarlarını düşür.".into(),
                "Pareto Optimizasyon'u bu telemetri verisiyle tekrar çalıştır.".into(),
            ],
        );
    }

    // Priority 6: GPU-Bound
    if let Some(gpu_avg) = avg_gpu_pct {
        if gpu_avg >= 91.0 {
            return make(
                "GPU-Bound",
                92,
                "medium",
                format!(
                    "Ekran kartı %{:.0} yükte tam kapasite çalışıyor. Pareto ile görsel kayıpsız +%15–30 FPS alınabilir.",
                    gpu_avg
                ),
                vec![
                    "Volumetrik Sis, Global Illumination ve Yansımaları bir kademe düşür.".into(),
                    "DLSS / FSR / XeSS Kalite (Quality) modunu aç.".into(),
                ],
            );
        }
    }

    make(
        "Balanced",
        84,
        "low",
        format!(
            "Sistem dengeli çalışıyor (CPU %{:.0}, Peak Çekirdek %{:.0}, VRAM Basıncı %{:.0}). Aşırı ısınma veya bellek taşması saptanmadı.",
            avg_cpu_pct, avg_peak_core_pct, max_vram_pressure_pct
        ),
        vec![
            "Mevcut yük dağılımı sağlıklı. Pareto 'Dengeli Tatlı Nokta' profili ile ekstra akıcılık kazanabilirsin.".into(),
        ],
    )
}

pub fn build_session_record(
    game_name: String,
    label: String,
    duration_secs: u64,
    samples: &[LiveTelemetryPoint],
) -> TelemetrySession {
    let analysis = analyze_telemetry_window(samples);
    TelemetrySession {
        id: Uuid::new_v4().to_string(),
        game_name,
        label,
        started_at: Utc::now().to_rfc3339(),
        duration_secs,
        sample_count: samples.len(),
        analysis,
    }
}

/// Transparently detects real background CPU/RAM/GPU-accelerated hogs (Chrome, Discord, Wallpaper Engine, OBS)
/// without blindly killing processes or running placebo "RAM boosters".
pub fn scan_background_hogs() -> Vec<BackgroundHog> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(120));
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let core_count = sys.cpus().len().max(1) as f32;

    // Aggregate by executable name (e.g. Chrome spawns 25 processes!)
    let mut grouped: std::collections::HashMap<String, (u32, f32, u64)> =
        std::collections::HashMap::new();

    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_string();
        let lower = name.to_lowercase();
        if lower == "system idle process"
            || lower == "system"
            || lower == "memory compression"
            || lower == "frameforge.exe"
            || lower == "msedgewebview2.exe"
        {
            continue;
        }
        let cpu = (proc_.cpu_usage() / core_count).clamp(0.0, 100.0);
        let ram_mb = proc_.memory() / (1024 * 1024);

        let entry = grouped.entry(name).or_insert((pid.as_u32(), 0.0, 0));
        entry.1 += cpu;
        entry.2 += ram_mb;
    }

    let mut hogs: Vec<BackgroundHog> = grouped
        .into_iter()
        .filter(|(_, (_, cpu, ram))| *ram >= 320 || *cpu >= 3.5)
        .map(|(name, (pid, cpu, ram))| {
            let nl = name.to_lowercase();
            let (cat, note) = if nl.contains("chrome")
                || nl.contains("msedge")
                || nl.contains("firefox")
                || nl.contains("brave")
                || nl.contains("opera")
            {
                (
                    "Tarayıcı (GPU/RAM)",
                    "Donanım hızlandırmalı tarayıcı sekmeleri 500 MB–2 GB VRAM ve RAM tüketip %1 Low FPS'i düşürebilir.",
                )
            } else if nl.contains("wallpaper") {
                (
                    "GPU Arka Plan",
                    "Wallpaper Engine tam ekran oyunda duraklatma ayarı kapalıysa %5–12 GPU yer.",
                )
            } else if nl.contains("discord") {
                (
                    "İletişim / Overlay",
                    "Discord Overlay ve Donanım İvmesi bazı DX12 oyunlarda mikrotakılma yapabilir.",
                )
            } else if nl.contains("obs") || nl.contains("nvidia") || nl.contains("medal") {
                (
                    "Kayıt / Yayın",
                    "Video kodlayıcı (NVENC/AMF) ve anlık tekrar belleği aktif.",
                )
            } else {
                (
                    "Arka Plan Uygulaması",
                    "Yüksek RAM veya CPU tüketimi tespit edildi; ağır AAA oyun öncesi kapatılması akıcılığı artırabilir.",
                )
            };

            BackgroundHog {
                pid,
                name,
                cpu_pct: (cpu * 10.0).round() / 10.0,
                ram_mb: ram,
                category: cat.into(),
                note: note.into(),
            }
        })
        .collect();

    hogs.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));
    hogs.truncate(8);
    hogs
}
