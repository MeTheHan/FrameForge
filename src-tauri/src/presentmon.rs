use crate::config_engine::get_app_data_dir;
use crate::models::PresentMonStatus;
use std::collections::VecDeque;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Default)]
pub struct PresentMonFrameSample {
    pub frametime_ms: f32,
    pub gpu_busy_ms: Option<f32>,
    pub cpu_wait_ms: Option<f32>,
}

#[derive(Debug, Clone, Default)]
pub struct PresentMonLiveMetrics {
    pub avg_fps: f32,
    pub one_pct_low_fps: f32,
    pub zero_one_pct_low_fps: f32,
    pub stutter_score_pct: f32,
    pub frame_pacing_grade: String,
    pub avg_frametime_ms: f32,
    pub avg_gpu_busy_ms: Option<f32>,
    pub avg_cpu_wait_ms: Option<f32>,
}

struct PresentMonRuntime {
    child: Option<Child>,
    target_process: Option<String>,
    frames: VecDeque<PresentMonFrameSample>,
    last_error: Option<String>,
}

static RUNTIME: OnceLock<Arc<Mutex<PresentMonRuntime>>> = OnceLock::new();

fn runtime() -> Arc<Mutex<PresentMonRuntime>> {
    RUNTIME
        .get_or_init(|| {
            Arc::new(Mutex::new(PresentMonRuntime {
                child: None,
                target_process: None,
                frames: VecDeque::with_capacity(240),
                last_error: None,
            }))
        })
        .clone()
}

fn tools_dir() -> PathBuf {
    let d = get_app_data_dir().join("tools");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn find_presentmon_binary() -> Option<PathBuf> {
    let local_bin = tools_dir().join("PresentMon.exe");
    if local_bin.exists() {
        return Some(local_bin);
    }

    let known = [
        r"C:\Program Files\Intel\PresentMon\PresentMon.exe",
        r"C:\Program Files\Intel\PresentMon\PresentMonConsoleApplication.exe",
        r"C:\Program Files (x86)\Intel\PresentMon\PresentMon.exe",
    ];
    for p in known {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }

    // Check tools_dir for any PresentMon*.exe
    if let Ok(entries) = fs::read_dir(tools_dir()) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("presentmon") && name.ends_with(".exe") {
                return Some(e.path());
            }
        }
    }

    None
}

pub fn get_status() -> PresentMonStatus {
    let bin = find_presentmon_binary();
    let rt = runtime();
    let guard = rt.lock().ok();
    let running = guard.as_ref().map(|g| g.child.is_some()).unwrap_or(false);
    let target = guard.as_ref().and_then(|g| g.target_process.clone());
    let last_err = guard.as_ref().and_then(|g| g.last_error.clone());

    let status_message = if running {
        format!(
            "Intel PresentMon ETW aktif ({}). Gerçek FPS, %1 Low ve GPU Busy okunuyor.",
            target.as_deref().unwrap_or("Tüm Oyunlar")
        )
    } else if let Some(err) = last_err {
        err
    } else if bin.is_some() {
        "Intel PresentMon hazır. Canlı FPS ve GPU Busy için başlatabilirsin (Yönetici izni gerekebilir).".into()
    } else {
        "Intel PresentMon henüz kurulmadı. Tek tıkla resmi GitHub sürümünü indirebilirsin (Zero-Injection ETW).".into()
    };

    PresentMonStatus {
        available: bin.is_some(),
        running,
        binary_path: bin.map(|p| p.to_string_lossy().to_string()),
        target_process: target,
        status_message,
    }
}

/// Downloads the official Intel GameTechDev/PresentMon Console `.exe` from GitHub Releases into AppData.
pub async fn download_official_presentmon() -> Result<PresentMonStatus, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .user_agent("FrameForge/2.0")
        .build()
        .map_err(|e| format!("HTTP hatası: {}", e))?;

    let release_url = "https://api.github.com/repos/GameTechDev/PresentMon/releases/latest";
    let resp = client
        .get(release_url)
        .send()
        .await
        .map_err(|e| format!("GitHub sürümü alınamadı: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API hatası: HTTP {}", resp.status()));
    }

    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let assets = val["assets"]
        .as_array()
        .ok_or_else(|| "PresentMon release dosyaları bulunamadı.".to_string())?;

    let asset = assets
        .iter()
        .find(|a| {
            let name = a["name"].as_str().unwrap_or("").to_lowercase();
            name.contains("presentmon") && name.ends_with(".exe") && !name.contains("installer") && !name.contains("setup")
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let name = a["name"].as_str().unwrap_or("").to_lowercase();
                name.ends_with(".exe")
            })
        })
        .ok_or_else(|| "Uygun PresentMon Console .exe dosyası bulunamadı.".to_string())?;

    let dl_url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| "İndirme bağlantısı bulunamadı.".to_string())?;

    let bytes = client
        .get(dl_url)
        .send()
        .await
        .map_err(|e| format!("PresentMon indirilemedi: {}", e))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    let dest = tools_dir().join("PresentMon.exe");
    fs::write(&dest, &bytes).map_err(|e| format!("Dosya yazılamadı: {}", e))?;

    Ok(get_status())
}

/// Starts Intel PresentMon Console in pure ETW `--output_stdout` mode (zero DLL injection!).
pub fn start_stream(target_process: Option<String>) -> Result<PresentMonStatus, String> {
    stop_stream();

    let bin = find_presentmon_binary()
        .ok_or_else(|| "PresentMon.exe bulunamadı. Önce 'PresentMon ETW Kur' butonunu kullan.".to_string())?;

    let mut cmd = Command::new(&bin);
    cmd.args(["--output_stdout", "--no_console_stats", "--stop_existing_session"]);
    if let Some(ref proc_name) = target_process {
        if !proc_name.trim().is_empty() {
            cmd.args(["--process_name", proc_name.trim()]);
        }
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("PresentMon başlatılamadı (ETW için Yönetici yetkisi gerekebilir): {}", e))?;

    let stdout = child.stdout.take();
    let rt = runtime();
    {
        let mut g = rt.lock().map_err(|e| e.to_string())?;
        g.frames.clear();
        g.last_error = None;
        g.target_process = target_process.clone();
        g.child = Some(child);
    }

    if let Some(out) = stdout {
        let rt_clone = rt.clone();
        thread::spawn(move || {
            let reader = BufReader::new(out);
            let mut idx_frametime: Option<usize> = None;
            let mut idx_gpubusy: Option<usize> = None;
            let mut idx_cpuwait: Option<usize> = None;

            for line_res in reader.lines() {
                let Ok(line) = line_res else { break };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let cols: Vec<&str> = trimmed.split(',').collect();

                // Header detection (supports both PresentMon v1 & v2 CSV column names)
                if idx_frametime.is_none() {
                    for (i, h) in cols.iter().enumerate() {
                        let hl = h.trim().to_lowercase();
                        if hl == "msbetweenpresents" || hl == "frametime" {
                            idx_frametime = Some(i);
                        } else if hl == "msgpubusy" || hl == "gpubusy" || hl == "gpuactive" {
                            idx_gpubusy = Some(i);
                        } else if hl == "mscpuwait" || hl == "cpuwait" {
                            idx_cpuwait = Some(i);
                        }
                    }
                    continue;
                }

                if let Some(ft_i) = idx_frametime {
                    if let Some(ft) = cols.get(ft_i).and_then(|s| s.trim().parse::<f32>().ok()) {
                        if ft > 0.2 && ft < 1000.0 {
                            let gb = idx_gpubusy
                                .and_then(|i| cols.get(i))
                                .and_then(|s| s.trim().parse::<f32>().ok());
                            let cw = idx_cpuwait
                                .and_then(|i| cols.get(i))
                                .and_then(|s| s.trim().parse::<f32>().ok());

                            if let Ok(mut g) = rt_clone.lock() {
                                if g.frames.len() >= 240 {
                                    g.frames.pop_front();
                                }
                                g.frames.push_back(PresentMonFrameSample {
                                    frametime_ms: ft,
                                    gpu_busy_ms: gb,
                                    cpu_wait_ms: cw,
                                });
                            }
                        }
                    }
                }
            }

            if let Ok(mut g) = rt_clone.lock() {
                if g.frames.is_empty() && g.child.is_some() {
                    g.last_error = Some(
                        "PresentMon ETW akışı veri alamadı (ETW oturumu için FrameForge'u Yönetici olarak çalıştır).".into(),
                    );
                }
                g.child = None;
            }
        });
    }

    Ok(get_status())
}

pub fn stop_stream() -> PresentMonStatus {
    let rt = runtime();
    if let Ok(mut g) = rt.lock() {
        if let Some(mut child) = g.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        g.target_process = None;
    }
    get_status()
}

/// Computes rolling Avg FPS, true 1% Low FPS (99th percentile frametime), FrameTime & GPU Busy.
pub fn get_live_frame_metrics() -> Option<PresentMonLiveMetrics> {
    let rt = runtime();
    let g = rt.lock().ok()?;
    if g.frames.len() < 10 {
        return None;
    }

    let mut fts: Vec<f32> = g.frames.iter().map(|f| f.frametime_ms).collect();
    let avg_ft = fts.iter().sum::<f32>() / fts.len() as f32;
    let avg_fps = (1000.0 / avg_ft.max(0.1)).min(999.0);

    // 1% Low FPS = 99th percentile, 0.1% Low FPS = 99.9th percentile worst frametime
    fts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_ft = fts[fts.len() / 2].max(0.1);
    let p99_idx = ((fts.len() as f32 * 0.99) as usize).min(fts.len() - 1);
    let p999_idx = ((fts.len() as f32 * 0.999) as usize).min(fts.len() - 1);
    let one_pct_low = (1000.0 / fts[p99_idx].max(0.1)).min(avg_fps);
    let zero_one_pct_low = (1000.0 / fts[p999_idx].max(0.1)).min(one_pct_low);

    // Digital Foundry / CapFrameX Stutter Index: % of frames exceeding 2.0x median frametime
    let stutter_frames = fts.iter().filter(|&&ft| ft > median_ft * 2.0 && ft > 12.0).count();
    let stutter_score_pct = ((stutter_frames as f32 / fts.len() as f32) * 100.0 * 10.0).round() / 10.0;
    let frame_pacing_grade = if stutter_score_pct < 0.5 && one_pct_low / avg_fps.max(1.0) >= 0.78 {
        "S"
    } else if stutter_score_pct < 1.5 && one_pct_low / avg_fps.max(1.0) >= 0.68 {
        "A"
    } else if stutter_score_pct < 3.5 {
        "B"
    } else if stutter_score_pct < 7.0 {
        "C"
    } else {
        "D"
    }
    .to_string();

    let gbs: Vec<f32> = g.frames.iter().filter_map(|f| f.gpu_busy_ms).collect();
    let avg_gb = if !gbs.is_empty() {
        Some((gbs.iter().sum::<f32>() / gbs.len() as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    let cws: Vec<f32> = g.frames.iter().filter_map(|f| f.cpu_wait_ms).collect();
    let avg_cw = if !cws.is_empty() {
        Some((cws.iter().sum::<f32>() / cws.len() as f32 * 10.0).round() / 10.0)
    } else {
        avg_gb.map(|gb| ((avg_ft - gb).max(0.0) * 10.0).round() / 10.0)
    };

    Some(PresentMonLiveMetrics {
        avg_fps: (avg_fps * 10.0).round() / 10.0,
        one_pct_low_fps: (one_pct_low * 10.0).round() / 10.0,
        zero_one_pct_low_fps: (zero_one_pct_low * 10.0).round() / 10.0,
        stutter_score_pct,
        frame_pacing_grade,
        avg_frametime_ms: (avg_ft * 10.0).round() / 10.0,
        avg_gpu_busy_ms: avg_gb,
        avg_cpu_wait_ms: avg_cw,
    })
}
