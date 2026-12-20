use crate::config_engine::get_app_data_dir;
use crate::models::{LowLevelDiagnostics, SiliconBenchmarkResult};
use chrono::Utc;
use libloading::Library;
use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Instant;

#[cfg(windows)]
use winreg::enums::HKEY_LOCAL_MACHINE;
#[cfg(windows)]
use winreg::RegKey;

fn bench_cache_path() -> PathBuf {
    get_app_data_dir().join("silicon_benchmark.json")
}

pub fn load_cached_benchmark() -> Option<SiliconBenchmarkResult> {
    let text = fs::read_to_string(bench_cache_path()).ok()?;
    serde_json::from_str::<SiliconBenchmarkResult>(&text).ok()
}

pub fn save_benchmark_result(res: &SiliconBenchmarkResult) -> Result<(), String> {
    let text = serde_json::to_string_pretty(res).map_err(|e| e.to_string())?;
    fs::write(bench_cache_path(), text).map_err(|e| e.to_string())
}

/// Queries live Windows OS System Timer Resolution in milliseconds via pure user-space `ntdll.dll::NtQueryTimerResolution`.
/// Zero kernel drivers — reveals whether Windows is ticking at coarse 15.625ms or gaming-grade 0.5–1.0ms!
#[cfg(windows)]
fn query_windows_timer_resolution_ms() -> (Option<f32>, Option<f32>) {
    unsafe {
        let Ok(lib) = Library::new("ntdll.dll") else {
            return (None, None);
        };
        let Ok(func) = lib.get::<unsafe extern "system" fn(*mut u32, *mut u32, *mut u32) -> i32>(
            b"NtQueryTimerResolution\0",
        ) else {
            return (None, None);
        };
        let mut min_res: u32 = 0; // coarsest (in 100-ns units)
        let mut max_res: u32 = 0; // finest (in 100-ns units)
        let mut cur_res: u32 = 0;
        if func(&mut min_res, &mut max_res, &mut cur_res) == 0 {
            let cur_ms = (cur_res as f32) / 10_000.0;
            let best_ms = (max_res as f32) / 10_000.0;
            return (
                Some((cur_ms * 1000.0).round() / 1000.0),
                Some((best_ms * 1000.0).round() / 1000.0),
            );
        }
    }
    (None, None)
}

#[cfg(not(windows))]
fn query_windows_timer_resolution_ms() -> (Option<f32>, Option<f32>) {
    (None, None)
}

/// Checks Windows DWM Multi-Plane Overlay (MPO) registry state & DirectX flip optimization.
#[cfg(windows)]
fn query_mpo_disabled() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows\Dwm")
        .ok()
        .and_then(|k| k.get_value::<u32, _>("OverlayTestMode").ok())
        .map(|v| v == 5)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn query_mpo_disabled() -> bool {
    false
}

/// Collects low-level kernel-free Windows gaming engineering diagnostics (Timer Resolution, MPO, CPU Architecture Hint).
pub fn collect_low_level_diagnostics(cpu_name: &str) -> LowLevelDiagnostics {
    let (timer_cur_ms, timer_min_ms) = query_windows_timer_resolution_ms();
    let mpo_disabled = query_mpo_disabled();

    let upper = cpu_name.to_uppercase();
    let cpu_topology_hint = if upper.contains("X3D") {
        "AMD 3D V-Cache (Oyun için ultra düşük bellek gecikmesi — Windows Oyun Modu açık tutulmalı)".into()
    } else if upper.contains("12") || upper.contains("13") || upper.contains("14") || upper.contains("ULTRA") {
        if upper.contains("INTEL") || upper.contains("I5-") || upper.contains("I7-") || upper.contains("I9-") {
            "Intel Hibrit (P-Core + E-Core) — Windows 11 Thread Director ile en iyi zamanlama".into()
        } else {
            "Standart Çok Çekirdekli Mimari".into()
        }
    } else {
        "Standart Simetrik Çekirdek Mimarisi".into()
    };

    let timer_status = match timer_cur_ms {
        Some(ms) if ms <= 1.1 => format!("Hassas ({:.3} ms) — Düşük frame-pacing titreşimi", ms),
        Some(ms) => format!("Standart ({:.3} ms) — Oyun açıldığında 1.0 ms altına iner", ms),
        None => "Ölçülemedi".into(),
    };

    LowLevelDiagnostics {
        timer_current_ms: timer_cur_ms,
        timer_best_ms: timer_min_ms,
        timer_status,
        mpo_disabled,
        cpu_topology_hint,
    }
}

/// Runs a deterministic ~2.4 second Native Rust Single-Core IPC + Multi-Core Compute Silicon Benchmark!
/// Measures REAL silicon speed (catches thermal throttling / 45W vs 115W power limits that GPU/CPU names hide!).
pub fn run_native_cpu_silicon_bench(gpu_webgl_score: u32) -> SiliconBenchmarkResult {
    // 1. Single-Core IPC / Floating-point + Branch Physics Kernel (~1.0s)
    let sc_start = Instant::now();
    let mut sc_iters: u64 = 0;
    let mut acc: f64 = 1.000_001;
    while sc_start.elapsed().as_millis() < 950 {
        for j in 1..=25_000u64 {
            let x = (j as f64) * 0.000_37 + acc;
            acc = (x.sin() * x.cos() + 1.000_003).fract() + 0.5;
        }
        sc_iters += 25_000;
    }
    let sc_secs = sc_start.elapsed().as_secs_f64().max(0.01);
    let sc_mops = (sc_iters as f64 / sc_secs) / 1_000_000.0;
    // Normalize: ~18 MOPS -> ~60 pts, ~32 MOPS -> ~98 pts
    let single_core_score = ((sc_mops / 33.0) * 100.0).clamp(15.0, 100.0) as u32;

    // Prevent dead-code elimination
    std::hint::black_box(acc);

    // 2. Multi-Core Parallel Compute Kernel (~1.0s across all logical threads)
    let threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(32);
    let mc_start = Instant::now();
    let mut handles = Vec::with_capacity(threads);
    for t_idx in 0..threads {
        handles.push(thread::spawn(move || -> u64 {
            let local_start = Instant::now();
            let mut local_ops: u64 = 0;
            let mut a: f64 = 1.0 + (t_idx as f64) * 0.013;
            while local_start.elapsed().as_millis() < 950 {
                for j in 1..=25_000u64 {
                    let x = (j as f64) * 0.000_41 + a;
                    a = (x.sin() * x.cos() + 1.000_007).fract() + 0.5;
                }
                local_ops += 25_000;
            }
            std::hint::black_box(a);
            local_ops
        }));
    }
    let total_mc_ops: u64 = handles
        .into_iter()
        .filter_map(|h| h.join().ok())
        .sum();
    let mc_secs = mc_start.elapsed().as_secs_f64().max(0.01);
    let mc_mops = (total_mc_ops as f64 / mc_secs) / 1_000_000.0;
    let multi_core_score = ((mc_mops / 260.0) * 100.0).clamp(15.0, 100.0) as u32;

    let gpu_score = gpu_webgl_score.clamp(15, 100);
    let combined = ((gpu_score as f32) * 0.60
        + (single_core_score as f32) * 0.25
        + (multi_core_score as f32) * 0.15) as u32;

    let verdict = if gpu_score + 14 < single_core_score {
        "GPU-Limited Silicon (Ekran kartın işlemcine göre daha erken sınıra ulaşıyor)"
    } else if single_core_score + 14 < gpu_score {
        "CPU-Limited Silicon (Tek çekirdek gücü ekran kartını beslemede kritik)"
    } else {
        "Dengeli Silikon (CPU ve GPU birbirini kusursuz besliyor)"
    }
    .to_string();

    let result = SiliconBenchmarkResult {
        single_core_score,
        multi_core_score,
        gpu_shader_score: gpu_score,
        combined_silicon_score: combined,
        single_core_mops: (sc_mops * 10.0).round() / 10.0,
        multi_core_mops: (mc_mops * 10.0).round() / 10.0,
        threads_used: threads,
        verdict,
        measured_at: Utc::now().to_rfc3339(),
    };

    let _ = save_benchmark_result(&result);
    result
}
