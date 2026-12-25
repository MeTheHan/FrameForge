pub mod ai_advisor;
pub mod auditor;
pub mod bios_guide;
pub mod config_engine;
pub mod games;
pub mod gpu_pdh;
pub mod hardware;
pub mod ludusavi;
pub mod ml_learner;
pub mod models;
pub mod net_diag;
pub mod pareto;
pub mod presentmon;
pub mod shader_cache;
pub mod share_code;
pub mod silicon_bench;
pub mod startup_cleaner;
pub mod telemetry;
pub mod ue_tuner;
pub mod updater;
pub mod win_boost;

use models::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, State, WindowEvent};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const EMBEDDED_COLAB_NOTEBOOK: &str =
    include_str!("../../training/FrameForge_1_5B_Colab_Trainer.ipynb");
const EMBEDDED_SEED_DATASET: &str =
    include_str!("../../training/seed_distillation_dataset.jsonl");

/// Resolves the Ollama CLI binary even when `%LOCALAPPDATA%\Programs\Ollama` is not yet in PATH.
fn resolve_ollama_binary() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if Command::new("ollama")
            .arg("--version")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(PathBuf::from("ollama"));
        }
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            let candidate = PathBuf::from(local_app)
                .join("Programs")
                .join("Ollama")
                .join("ollama.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
        let prog_files = PathBuf::from(r"C:\Program Files\Ollama\ollama.exe");
        if prog_files.exists() {
            return Some(prog_files);
        }
    }
    None
}

pub struct AppState {
    pub hardware_cache: Mutex<Option<HardwareProfile>>,
    pub games_cache: Mutex<Vec<DetectedGame>>,
    pub prefs: Mutex<AppPreferences>,
}

fn prefs_path() -> PathBuf {
    config_engine::get_app_data_dir().join("app_prefs.json")
}

fn default_prefs() -> AppPreferences {
    AppPreferences {
        game_sleep_mode: true,
        minimize_to_tray: true,
        language: "tr".into(),
        hud_position: "top-left".into(),
        hud_opacity: 90,
        github_repo: "MeTheHan/FrameForge".into(),
        auto_check_updates: true,
        custom_scan_dirs: Vec::new(),
        simple_mode: true,
        onboarding_completed: false,
        auto_game_boost: true,
    }
}

fn load_prefs() -> AppPreferences {
    if let Ok(text) = fs::read_to_string(prefs_path()) {
        if let Ok(mut p) = serde_json::from_str::<AppPreferences>(&text) {
            // Auto-migrate empty or full-URL github_repo to clean "MeTheHan/FrameForge"
            p.github_repo = updater::normalize_github_repo(&p.github_repo);
            return p;
        }
    }
    default_prefs()
}

fn save_prefs(p: &AppPreferences) -> Result<(), String> {
    let text = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    fs::write(prefs_path(), text).map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_hardware(state: State<'_, AppState>) -> HardwareProfile {
    let profile = hardware::collect_hardware_profile();
    if let Ok(mut guard) = state.hardware_cache.lock() {
        *guard = Some(profile.clone());
    }
    profile
}

#[tauri::command]
fn get_system_audit(state: State<'_, AppState>) -> SystemAuditReport {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(|| {
        let p = hardware::collect_hardware_profile();
        if let Ok(mut g) = state.hardware_cache.lock() {
            *g = Some(p.clone());
        }
        p
    });
    auditor::run_system_audit(&hw)
}

#[tauri::command]
fn scan_games(state: State<'_, AppState>) -> Vec<DetectedGame> {
    let custom_dirs = state
        .prefs
        .lock()
        .map(|p| p.custom_scan_dirs.clone())
        .unwrap_or_default();
    let detected = games::scan_installed_games(&custom_dirs);
    if let Ok(mut guard) = state.games_cache.lock() {
        *guard = detected.clone();
    }
    detected
}

#[tauri::command]
fn register_custom_game(
    name: String,
    config_path: String,
    state: State<'_, AppState>,
) -> Result<DetectedGame, String> {
    let game = games::build_custom_game(name, config_path)?;
    if let Ok(mut guard) = state.games_cache.lock() {
        guard.insert(0, game.clone());
    }
    Ok(game)
}

#[tauri::command]
fn build_optimization_plan(
    game: DetectedGame,
    target_mode: String,
    bottleneck: Option<BottleneckAnalysis>,
    state: State<'_, AppState>,
) -> OptimizationPlan {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(hardware::collect_hardware_profile);

    pareto::generate_optimization_plan(&hw, &game, &target_mode, bottleneck.as_ref())
}

#[tauri::command]
fn recalculate_optimization_plan(
    plan: OptimizationPlan,
    changes: Vec<SettingChange>,
) -> OptimizationPlan {
    pareto::recalculate_plan_from_edits(plan, changes)
}

#[tauri::command]
fn preview_config_diff(
    game: DetectedGame,
    changes: Vec<SettingChange>,
) -> Result<ConfigDiffPreview, String> {
    let cfg = game
        .config_file
        .as_ref()
        .ok_or_else(|| "Bu oyun için okunabilir config dosyası bulunamadı.".to_string())?;
    config_engine::preview_config_diff(&cfg.path, &cfg.format, &changes)
}

#[tauri::command]
fn apply_optimization_plan(
    game: DetectedGame,
    target_mode: String,
    changes: Vec<SettingChange>,
) -> ApplyResult {
    let Some(cfg) = game.config_file.as_ref() else {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: "Bu oyun için otomatik düzenlenebilir config dosyası henüz tespit edilmedi. Manuel rehber veya 'Özel Ekle' kullanabilirsin.".into(),
        };
    };

    config_engine::apply_changes_safely(
        &game.id,
        &game.name,
        game.executable_name.as_deref(),
        &cfg.path,
        &cfg.format,
        &target_mode,
        &changes,
    )
}

#[tauri::command]
fn list_snapshots() -> Vec<SnapshotRecord> {
    config_engine::load_snapshots()
}

#[tauri::command]
fn rollback_snapshot(snapshot_id: String) -> Result<String, String> {
    config_engine::rollback_snapshot(&snapshot_id)
}

#[tauri::command]
fn restore_game_original(game_id: String) -> Result<String, String> {
    config_engine::restore_game_original(&game_id)
}

/// Optimizes ALL installed games that have a detected writable config file in one click (with SHA-256 original backup for each!).
#[tauri::command]
fn optimize_all_games(
    target_mode: String,
    bottleneck: Option<BottleneckAnalysis>,
    state: State<'_, AppState>,
) -> BulkOperationResult {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(hardware::collect_hardware_profile);

    let games_list = state
        .games_cache
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let mut total_eligible = 0usize;
    let mut succeeded = 0usize;
    let mut skipped = 0usize;

    for game in &games_list {
        let Some(cfg) = game.config_file.as_ref() else {
            continue;
        };
        if !cfg.exists {
            continue;
        }
        total_eligible += 1;
        let plan = pareto::generate_optimization_plan(&hw, game, &target_mode, bottleneck.as_ref());
        let res = config_engine::apply_changes_safely(
            &game.id,
            &game.name,
            game.executable_name.as_deref(),
            &cfg.path,
            &cfg.format,
            &plan.target_mode,
            &plan.changes,
        );
        if res.success {
            succeeded += 1;
        } else {
            skipped += 1;
        }
    }

    let message = if total_eligible == 0 {
        "Otomatik düzenlenebilir config dosyası bulunan kurulu oyun tespit edilmedi.".into()
    } else {
        format!(
            "{} oyundan {} tanesi SHA-256 yedeğiyle başarıyla optimize edildi{}.",
            total_eligible,
            succeeded,
            if skipped > 0 {
                format!(" ({} oyun atlandı — açık olabilir)", skipped)
            } else {
                String::new()
            }
        )
    };

    BulkOperationResult {
        total_eligible,
        succeeded,
        skipped,
        message,
    }
}

/// Restores EVERY optimized game back to its untouched original pre-FrameForge config in one click!
#[tauri::command]
fn restore_all_games_original() -> BulkOperationResult {
    let snaps = config_engine::load_snapshots();
    let mut unique_ids = Vec::new();
    for s in snaps {
        if !unique_ids.contains(&s.game_id) {
            unique_ids.push(s.game_id);
        }
    }

    let total_eligible = unique_ids.len();
    let mut succeeded = 0usize;
    let mut skipped = 0usize;

    for gid in unique_ids {
        if config_engine::restore_game_original(&gid).is_ok() {
            succeeded += 1;
        } else {
            skipped += 1;
        }
    }

    let message = if total_eligible == 0 {
        "Geri alınacak optimize edilmiş oyun yedeği bulunamadı.".into()
    } else {
        format!(
            "{} oyunun tamamı orijinal (optimize edilmemiş) haline geri döndürüldü.",
            succeeded
        )
    };

    BulkOperationResult {
        total_eligible,
        succeeded,
        skipped,
        message,
    }
}

/// Ultra-lightweight running game detector for silent Auto Game-Boost (switches Windows Power Plan automatically).
#[tauri::command]
fn detect_running_game(state: State<'_, AppState>) -> Option<String> {
    let known = state
        .games_cache
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    if known.is_empty() {
        return None;
    }
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for proc in sys.processes().values() {
        let pname = proc.name().to_string_lossy().to_lowercase();
        for g in &known {
            if let Some(exe) = g.executable_name.as_ref() {
                if pname == exe.to_lowercase() {
                    return Some(g.name.clone());
                }
            }
        }
    }
    None
}

#[tauri::command]
fn get_low_level_diagnostics(state: State<'_, AppState>) -> LowLevelDiagnostics {
    let cpu_name = state
        .hardware_cache
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .map(|hw| hw.cpu.name)
        .unwrap_or_default();
    silicon_bench::collect_low_level_diagnostics(&cpu_name)
}

#[tauri::command]
fn get_cached_silicon_benchmark() -> Option<SiliconBenchmarkResult> {
    silicon_bench::load_cached_benchmark()
}

#[tauri::command]
async fn run_silicon_benchmark(gpu_webgl_score: u32) -> Result<SiliconBenchmarkResult, String> {
    let res = tokio::task::spawn_blocking(move || {
        silicon_bench::run_native_cpu_silicon_bench(gpu_webgl_score)
    })
    .await
    .map_err(|e| e.to_string())?;
    let _ = ml_learner::calibrate_from_silicon(&res);
    Ok(res)
}

#[tauri::command]
fn get_ml_model() -> MlPersonalModel {
    ml_learner::load_ml_model()
}

#[tauri::command]
fn retrain_ml_model() -> MlPersonalModel {
    let sessions = telemetry::load_sessions();
    ml_learner::retrain_from_all_sessions(&sessions)
}

#[tauri::command]
fn reset_ml_model() -> Result<MlPersonalModel, String> {
    ml_learner::reset_ml_model()
}

#[tauri::command]
fn save_distillation_example(
    user_prompt: String,
    teacher_provider: String,
    headline: String,
    explanation: String,
    tweaks: Vec<String>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let hw_summary = state
        .hardware_cache
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .map(|hw| {
            format!(
                "{} | GPU: {} | CPU: {} | RAM: {:.0}GB",
                hw.overall_gaming_tier,
                hw.primary_gpu.map(|g| g.name).unwrap_or_else(|| "Unknown".into()),
                hw.cpu.name,
                hw.ram.total_gb
            )
        })
        .unwrap_or_else(|| "Generic Gaming PC".into());
    ml_learner::append_distillation_example(
        &hw_summary,
        &user_prompt,
        &teacher_provider,
        &headline,
        &explanation,
        &tweaks,
    )
}

#[tauri::command]
fn export_community_ml_bundle(state: State<'_, AppState>) -> Result<String, String> {
    let hw = state
        .hardware_cache
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_else(hardware::collect_hardware_profile);
    let gpu_name = hw
        .primary_gpu
        .map(|g| g.name)
        .unwrap_or_else(|| "Unknown GPU".into());
    let sessions = telemetry::load_sessions();
    ml_learner::export_anonymized_community_bundle(
        &hw.overall_gaming_tier,
        &gpu_name,
        &hw.cpu.name,
        &sessions,
    )
}

#[tauri::command]
fn get_ludusavi_status() -> LudusaviSyncStatus {
    ludusavi::get_sync_status()
}

#[tauri::command]
async fn sync_ludusavi_manifest() -> Result<LudusaviSyncStatus, String> {
    ludusavi::sync_ludusavi_manifest().await
}

#[tauri::command]
fn scan_dlss_dlls(state: State<'_, AppState>) -> Vec<DlssScanEntry> {
    let list = state
        .games_cache
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    games::scan_upscaler_dlls(&list)
}

#[tauri::command]
fn scan_background_hogs() -> Vec<BackgroundHog> {
    telemetry::scan_background_hogs()
}

#[tauri::command]
fn get_presentmon_status() -> PresentMonStatus {
    presentmon::get_status()
}

#[tauri::command]
async fn download_presentmon() -> Result<PresentMonStatus, String> {
    presentmon::download_official_presentmon().await
}

#[tauri::command]
fn start_presentmon(target_process: Option<String>) -> Result<PresentMonStatus, String> {
    presentmon::start_stream(target_process)
}

#[tauri::command]
fn stop_presentmon() -> PresentMonStatus {
    presentmon::stop_stream()
}

#[tauri::command]
fn poll_live_telemetry(state: State<'_, AppState>) -> LiveTelemetryPoint {
    let known = state
        .games_cache
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    telemetry::sample_live_telemetry(&known)
}

#[tauri::command]
fn analyze_telemetry_samples(samples: Vec<LiveTelemetryPoint>) -> BottleneckAnalysis {
    telemetry::analyze_telemetry_window(&samples)
}

#[tauri::command]
fn save_telemetry_session(
    game_name: String,
    label: String,
    duration_secs: u64,
    samples: Vec<LiveTelemetryPoint>,
) -> Result<Vec<TelemetrySession>, String> {
    let session = telemetry::build_session_record(game_name, label, duration_secs, &samples);
    let updated = telemetry::save_session(session.clone())?;
    // Closed-loop self-learning ML update from every real session!
    let _ = ml_learner::train_from_telemetry_session(&session, &updated);
    Ok(updated)
}

#[tauri::command]
fn list_telemetry_sessions() -> Vec<TelemetrySession> {
    telemetry::load_sessions()
}

#[tauri::command]
fn get_ai_config() -> AiProviderConfig {
    ai_advisor::load_ai_config()
}

#[tauri::command]
fn update_ai_config(config: AiProviderConfig) -> Result<(), String> {
    ai_advisor::save_ai_config(&config)
}

#[tauri::command]
async fn ask_ai(
    question: String,
    game: Option<DetectedGame>,
    plan: Option<OptimizationPlan>,
    bottleneck: Option<BottleneckAnalysis>,
    history: Option<Vec<AiChatMessage>>,
    lang: Option<String>,
    state: State<'_, AppState>,
) -> Result<AiAdviceResponse, String> {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(hardware::collect_hardware_profile);

    let games_list = state
        .games_cache
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let effective_lang = lang.unwrap_or_else(|| {
        state
            .prefs
            .lock()
            .map(|p| p.language.clone())
            .unwrap_or_else(|_| "tr".into())
    });

    let cfg = ai_advisor::load_ai_config();
    let hist = history.unwrap_or_default();
    Ok(ai_advisor::ask_ai_advisor(
        &cfg,
        &hw,
        &games_list,
        game.as_ref(),
        plan.as_ref(),
        bottleneck.as_ref(),
        &hist,
        &effective_lang,
        &question,
    )
    .await)
}

#[tauri::command]
fn check_ollama_installed() -> bool {
    resolve_ollama_binary().is_some()
}

/// Downloads a compact quantized local model (e.g. qwen2.5:1.5b ~980MB, deepseek-r1:1.5b ~1.1GB, qwen2.5:3b ~1.9GB)
/// via Ollama CLI and automatically activates it in FrameForge's AI config!
#[tauri::command]
async fn pull_ollama_model(model: String) -> Result<String, String> {
    let allowed_models = [
        "qwen2.5:0.5b",
        "qwen2.5:1.5b",
        "deepseek-r1:1.5b",
        "qwen2.5:3b",
        "qwen2.5:7b",
        "deepseek-r1:7b",
        "llama3.2:3b",
    ];
    let trimmed = model.trim().to_string();
    if !allowed_models.contains(&trimmed.as_str()) {
        return Err("Yalnızca doğrulanmış kompakt Qwen / DeepSeek / Llama modelleri indirilebilir.".into());
    }

    let ollama_bin = resolve_ollama_binary()
        .ok_or_else(|| "Ollama kurulu değil. Önce ollama.com/download adresinden Ollama'yı kurup tekrar dene.".to_string())?;

    let model_for_thread = trimmed.clone();
    let res = tokio::task::spawn_blocking(move || -> Result<String, String> {
        #[cfg(windows)]
        {
            let out = Command::new(&ollama_bin)
                .args(["pull", &model_for_thread])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|_| "Ollama çalıştırılamadı. Ollama'nın arka planda açık olduğundan emin ol.".to_string())?;
            if out.status.success() {
                Ok(format!("{} başarıyla indirildi ve etkinleştirildi!", model_for_thread))
            } else {
                let err_txt = String::from_utf8_lossy(&out.stderr);
                Err(format!("Model indirilemedi: {}", err_txt.trim()))
            }
        }
        #[cfg(not(windows))]
        Err("Yalnızca Windows'ta desteklenir.".into())
    })
    .await
    .map_err(|e| e.to_string())??;

    // Auto-save active config to this newly pulled model
    let _ = ai_advisor::save_ai_config(&AiProviderConfig {
        provider: "ollama".into(),
        api_key: String::new(),
        model: trimmed,
        endpoint: "http://localhost:11434".into(),
    });
    Ok(res)
}

/// Opens a native Windows file dialog to pick a trained `.gguf` file.
#[tauri::command]
async fn pick_gguf_file() -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(|| -> Result<Option<String>, String> {
        #[cfg(windows)]
        {
            let ps_script = r#"
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = 'FrameForge — Eğitilmiş .gguf Model Dosyasını Seç'
$dlg.Filter = 'GGUF Model (*.gguf)|*.gguf|All Files (*.*)|*.*'
$dlg.CheckFileExists = $true
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
    Write-Output $dlg.FileName
}
"#;
            let out = Command::new("powershell")
                .args(["-NoProfile", "-STA", "-Command", ps_script])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Dosya seçici açılamadı: {}", e))?;
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if path.is_empty() {
                Ok(None)
            } else {
                Ok(Some(path))
            }
        }
        #[cfg(not(windows))]
        Err("Yalnızca Windows'ta desteklenir.".into())
    })
    .await
    .map_err(|e| e.to_string())?
}

const OFFICIAL_GGUF_DRIVE_VIEW_URL: &str =
    "https://drive.google.com/file/d/1uxohmEGKfRt5eroiDFFsN3jwuaHd_HSD/view?usp=sharing";
const OFFICIAL_GGUF_DIRECT_DOWNLOAD_URL: &str =
    "https://drive.usercontent.google.com/download?id=1uxohmEGKfRt5eroiDFFsN3jwuaHd_HSD&export=download&confirm=t";

/// Checks if Ollama is already installed FIRST; if not, silently installs Ollama via `winget`
/// (with automatic fallback to official `OllamaSetup.exe`), then ensures `ollama serve` is running!
async fn ensure_ollama_installed_and_running(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    // 1. ALWAYS check if Ollama is already installed first!
    let mut bin = resolve_ollama_binary();

    if bin.is_none() {
        let _ = app.emit(
            "gguf-download-progress",
            serde_json::json!({
                "downloadedMb": 0,
                "totalMb": 950,
                "pct": 5.0,
                "stage": "installing_ollama"
            }),
        );

        // Try silent winget install first (cleanest on Windows 10/11)
        let winget_ok = tokio::task::spawn_blocking(|| -> bool {
            #[cfg(windows)]
            {
                Command::new("winget")
                    .args([
                        "install",
                        "-e",
                        "--id",
                        "Ollama.Ollama",
                        "--silent",
                        "--accept-package-agreements",
                        "--accept-source-agreements",
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
            }
            #[cfg(not(windows))]
            false
        })
        .await
        .unwrap_or(false);

        if winget_ok {
            bin = resolve_ollama_binary();
        }

        // Fallback: Download official OllamaSetup.exe and run silent InnoSetup install
        if bin.is_none() {
            let installer_path = std::env::temp_dir().join("FrameForge_OllamaSetup.exe");
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(300))
                .build()
                .map_err(|e| e.to_string())?;
            let resp = client
                .get("https://ollama.com/download/OllamaSetup.exe")
                .send()
                .await
                .map_err(|e| format!("Ollama kurulum dosyası indirilemedi: {}", e))?;
            if !resp.status().is_success() {
                return Err(format!(
                    "Ollama indirilemedi (HTTP {}). Lütfen ollama.com/download üzerinden kur.",
                    resp.status()
                ));
            }
            let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
            fs::write(&installer_path, &bytes)
                .map_err(|e| format!("OllamaSetup.exe diske yazılamadı: {}", e))?;

            let installer_for_thread = installer_path.clone();
            let _ = tokio::task::spawn_blocking(move || {
                #[cfg(windows)]
                {
                    let _ = Command::new(&installer_for_thread)
                        .args(["/VERYSILENT", "/NORESTART"])
                        .creation_flags(CREATE_NO_WINDOW)
                        .output();
                }
            })
            .await;

            // Give installer a brief moment to finalize binaries
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            bin = resolve_ollama_binary();
        }
    }

    let ollama_bin = bin.ok_or_else(|| {
        "Ollama otomatik kurulamadı. Lütfen ollama.com/download adresinden 1 dakikada kurup tekrar dene."
            .to_string()
    })?;

    // 2. Ensure the local Ollama daemon (localhost:11434) is running
    if ai_advisor::list_ollama_models("http://localhost:11434").await.is_err() {
        let bin_clone = ollama_bin.clone();
        #[cfg(windows)]
        {
            let _ = Command::new(&bin_clone)
                .arg("serve")
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        for _ in 0..8 {
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            if ai_advisor::list_ollama_models("http://localhost:11434").await.is_ok() {
                break;
            }
        }
    }

    Ok(ollama_bin)
}

#[tauri::command]
async fn install_and_start_ollama(app: tauri::AppHandle) -> Result<String, String> {
    let was_installed = resolve_ollama_binary().is_some();
    let _ = ensure_ollama_installed_and_running(&app).await?;
    if was_installed {
        Ok("Ollama zaten kurulu — arka plan servisi hazır!".into())
    } else {
        Ok("Ollama otomatik olarak kuruldu ve başlatıldı!".into())
    }
}

/// Downloads the official pre-trained FrameForge-1.5B Q4_K_M (~950 MB) GGUF directly from Google Drive
/// with live progress events (`gguf-download-progress`), checking/installing Ollama automatically first,
/// then registers it in Ollama with ChatML template!
#[tauri::command]
async fn download_official_frameforge_model(app: tauri::AppHandle) -> Result<String, String> {
    // Step 1: Check if Ollama is installed; if not, install & start it automatically!
    let _ = ensure_ollama_installed_and_running(&app).await?;

    let models_dir = config_engine::get_app_data_dir().join("models");
    fs::create_dir_all(&models_dir)
        .map_err(|e| format!("Model klasörü oluşturulamadı: {}", e))?;
    let dest_path = models_dir.join("FrameForge-1.5B-Q4_K_M.gguf");
    let part_path = models_dir.join("FrameForge-1.5B-Q4_K_M.gguf.part");

    // Reuse already-downloaded valid GGUF if >= 500 MB
    let already_valid = dest_path.exists()
        && fs::metadata(&dest_path)
            .map(|m| m.len() >= 500 * 1024 * 1024)
            .unwrap_or(false);

    if !already_valid {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) FrameForge/11.1")
            .timeout(std::time::Duration::from_secs(1800))
            .build()
            .map_err(|e| e.to_string())?;

        let mut resp = client
            .get(OFFICIAL_GGUF_DIRECT_DOWNLOAD_URL)
            .send()
            .await
            .map_err(|e| format!("Google Drive bağlantısı kurulamadı: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!(
                "Google Drive indirme hatası (HTTP {}). 'Google Drive'dan İndir' butonunu kullanıp ardından '.gguf Dosyasını İçe Aktar' ile yükleyebilirsin.",
                resp.status()
            ));
        }

        // Guard against Drive returning an HTML warning/permission page instead of binary GGUF
        if let Some(ct) = resp.headers().get(reqwest::header::CONTENT_TYPE) {
            let ct_str = ct.to_str().unwrap_or("").to_lowercase();
            if ct_str.contains("text/html") {
                return Err(format!(
                    "Google Drive doğrudan indirme yerine onay sayfası döndürdü. Lütfen 'Google Drive'dan İndir' butonundan indirip '.gguf Dosyasını İçe Aktar'a tıkla ({}).",
                    OFFICIAL_GGUF_DRIVE_VIEW_URL
                ));
            }
        }

        let total_bytes = resp.content_length().unwrap_or(986_000_000);
        let mut file = fs::File::create(&part_path)
            .map_err(|e| format!("Geçici model dosyası oluşturulamadı: {}", e))?;
        let mut downloaded: u64 = 0;
        let mut last_emit_mb: u64 = 0;

        use std::io::Write;
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| format!("İndirme sırasında bağlantı koptu: {}", e))?
        {
            file.write_all(&chunk)
                .map_err(|e| format!("Diske yazma hatası: {}", e))?;
            downloaded += chunk.len() as u64;
            let current_mb = downloaded / (1024 * 1024);
            if current_mb >= last_emit_mb + 4 || downloaded >= total_bytes {
                last_emit_mb = current_mb;
                let pct = ((downloaded as f64 / total_bytes.max(1) as f64) * 100.0).min(99.0);
                let _ = app.emit(
                    "gguf-download-progress",
                    serde_json::json!({
                        "downloadedMb": current_mb,
                        "totalMb": total_bytes / (1024 * 1024),
                        "pct": pct,
                        "stage": "downloading"
                    }),
                );
            }
        }
        drop(file);

        // Verify downloaded binary looks like a real GGUF (magic header "GGUF" + size >= 50 MB)
        let size = fs::metadata(&part_path).map(|m| m.len()).unwrap_or(0);
        let mut magic = [0u8; 4];
        let valid_magic = fs::File::open(&part_path)
            .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut magic))
            .map(|_| &magic == b"GGUF")
            .unwrap_or(false);

        if size < 50 * 1024 * 1024 || !valid_magic {
            let _ = fs::remove_file(&part_path);
            return Err(
                "Google Drive dosyası otomatik indirilemedi (paylaşım izni veya onay ekranı). Lütfen 'Google Drive'dan İndir' butonundan tarayıcıyla indirip '.gguf Dosyasını İçe Aktar'a tıkla."
                    .into(),
            );
        }

        let _ = fs::remove_file(&dest_path);
        fs::rename(&part_path, &dest_path)
            .map_err(|e| format!("İndirilen model taşınamadı: {}", e))?;
    }

    let _ = app.emit(
        "gguf-download-progress",
        serde_json::json!({
            "downloadedMb": 950,
            "totalMb": 950,
            "pct": 100.0,
            "stage": "registering"
        }),
    );

    import_gguf_to_ollama(
        dest_path.to_string_lossy().to_string(),
        Some("frameforge-1.5b".to_string()),
    )
    .await
}

/// 1-Click Import: Writes a proper Qwen2.5 ChatML Modelfile with stop tokens, runs `ollama create frameforge-1.5b`,
/// and automatically activates the imported model in FrameForge!
#[tauri::command]
async fn import_gguf_to_ollama(
    gguf_path: String,
    model_name: Option<String>,
) -> Result<String, String> {
    let clean_path = gguf_path.trim().trim_matches('"').to_string();
    let gguf = PathBuf::from(&clean_path);
    if !gguf.exists() || !gguf.is_file() {
        return Err("Seçilen .gguf dosyası bulunamadı. Lütfen geçerli bir .gguf dosyası seç.".into());
    }

    let ollama_bin = resolve_ollama_binary().ok_or_else(|| {
        "Ollama bilgisayarında kurulu görünmüyor. Önce https://ollama.com/download adresinden Ollama'yı kur ve arka planda aç.".to_string()
    })?;

    let target_name = model_name
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == ':'))
        .unwrap_or_else(|| "frameforge-1.5b".to_string());

    // Write temporary Modelfile with exact Qwen2.5 ChatML template + stop tokens + bilingual language matching
    let modelfile_path = config_engine::get_app_data_dir().join("Modelfile.frameforge");
    let escaped_gguf = clean_path.replace('\\', "/");
    let modelfile_content = format!(
        "FROM \"{}\"\n\
TEMPLATE \"\"\"{{{{- if .System }}}}<|im_start|>system\n\
{{{{ .System }}}}<|im_end|>\n\
{{{{- end }}}}\n\
<|im_start|>user\n\
{{{{ .Prompt }}}}<|im_end|>\n\
<|im_start|>assistant\n\
\"\"\"\n\
SYSTEM \"\"\"Sen FrameForge yerel yapay zeka asistanısın. Kullanıcı hangi dilde yazarsa kesinlikle o dilde yanıt ver (Türkçe soruya Türkçe, İngilizce soruya İngilizce). Kısa, doğru ve net yanıtlar ver.\"\"\"\n\
PARAMETER stop \"<|im_end|>\"\n\
PARAMETER stop \"<|endoftext|>\"\n\
PARAMETER temperature 0.4\n",
        escaped_gguf
    );
    fs::write(&modelfile_path, modelfile_content)
        .map_err(|e| format!("Geçici Modelfile oluşturulamadı: {}", e))?;

    let target_for_thread = target_name.clone();
    let modelfile_for_thread = modelfile_path.clone();
    let res = tokio::task::spawn_blocking(move || -> Result<String, String> {
        #[cfg(windows)]
        {
            let out = Command::new(&ollama_bin)
                .args([
                    "create",
                    &target_for_thread,
                    "-f",
                    &modelfile_for_thread.to_string_lossy(),
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Ollama çalıştırılamadı: {}", e))?;
            if out.status.success() {
                Ok(format!(
                    "'{}' modeli ChatML şablonuyla Ollama'ya kaydedildi ve FrameForge'da aktif edildi!",
                    target_for_thread
                ))
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr);
                let stdout = String::from_utf8_lossy(&out.stdout);
                let detail = if !stderr.trim().is_empty() {
                    stderr.trim().to_string()
                } else {
                    stdout.trim().to_string()
                };
                Err(format!(
                    "Ollama modeli kaydedemedi (Ollama'nın arka planda açık olduğundan emin ol): {}",
                    detail
                ))
            }
        }
        #[cfg(not(windows))]
        Err("Yalnızca Windows'ta desteklenir.".into())
    })
    .await
    .map_err(|e| e.to_string())??;

    // Auto-select the newly imported model in FrameForge!
    let _ = ai_advisor::save_ai_config(&AiProviderConfig {
        provider: "ollama".into(),
        api_key: String::new(),
        model: target_name,
        endpoint: "http://localhost:11434".into(),
    });
    Ok(res)
}

#[tauri::command]
async fn list_ollama_models(endpoint: String) -> Result<Vec<String>, String> {
    ai_advisor::list_ollama_models(&endpoint).await
}

#[tauri::command]
fn get_ai_memory() -> Vec<AiMemoryNote> {
    ai_advisor::load_ai_memory()
}

#[tauri::command]
fn add_ai_memory(category: String, fact: String) -> Result<Vec<AiMemoryNote>, String> {
    ai_advisor::add_ai_memory_note(&category, &fact)
}

#[tauri::command]
fn delete_ai_memory(id: String) -> Result<Vec<AiMemoryNote>, String> {
    ai_advisor::delete_ai_memory_note(&id)
}

#[tauri::command]
async fn run_ai_autopilot_audit(
    bottleneck: Option<BottleneckAnalysis>,
    lang: Option<String>,
    state: State<'_, AppState>,
) -> Result<AiAdviceResponse, String> {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(hardware::collect_hardware_profile);

    let games_list = state
        .games_cache
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let effective_lang = lang.unwrap_or_else(|| {
        state
            .prefs
            .lock()
            .map(|p| p.language.clone())
            .unwrap_or_else(|_| "tr".into())
    });

    let cfg = ai_advisor::load_ai_config();
    Ok(ai_advisor::run_autopilot_audit(
        &cfg,
        &hw,
        &games_list,
        bottleneck.as_ref(),
        &effective_lang,
    )
    .await)
}

/// Applies AI-generated arbitrary custom config key edits safely with SHA-256 untouched original backup!
#[tauri::command]
fn apply_ai_custom_patch(
    game_id: String,
    custom_settings: Vec<AiCustomSettingPatch>,
    state: State<'_, AppState>,
) -> ApplyResult {
    let game_opt = state
        .games_cache
        .lock()
        .ok()
        .and_then(|g| g.iter().find(|x| x.id == game_id).cloned());

    let Some(game) = game_opt else {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: "Oyun bulunamadı — lütfen oyunları yeniden tara.".into(),
        };
    };

    let Some(cfg) = game.config_file.as_ref() else {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: format!("{} için yazılabilir config dosyası bulunamadı.", game.name),
        };
    };

    let changes: Vec<SettingChange> = custom_settings
        .into_iter()
        .map(|cs| {
            let cur = cfg
                .parsed_settings
                .get(&cs.key)
                .cloned()
                .unwrap_or_else(|| "Auto".into());
            SettingChange {
                key: cs.key,
                section: cs.section,
                display_name: cs.display_name,
                current_value: cur.clone(),
                recommended_value: cs.value.clone(),
                current_label: cur,
                recommended_label: cs.value,
                available_levels: Vec::new(),
                gpu_gain_pct: 4.0,
                cpu_gain_pct: 1.0,
                vram_delta_mb: 0,
                visual_loss_pct: 1.0,
                efficiency_score: 90.0,
                reason: cs.reason,
                category: "AI Patch".into(),
            }
        })
        .collect();

    config_engine::apply_changes_safely(
        &game.id,
        &game.name,
        game.executable_name.as_deref(),
        &cfg.path,
        &cfg.format,
        "ai_custom_patch",
        &changes,
    )
}

#[tauri::command]
fn apply_ai_game_mode(
    game_id: String,
    target_mode: String,
    bottleneck: Option<BottleneckAnalysis>,
    state: State<'_, AppState>,
) -> ApplyResult {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(hardware::collect_hardware_profile);

    let game_opt = state
        .games_cache
        .lock()
        .ok()
        .and_then(|g| g.iter().find(|x| x.id == game_id).cloned());

    let Some(game) = game_opt else {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: "Oyun bulunamadı — lütfen önce oyunları yeniden tara.".into(),
        };
    };

    let Some(cfg) = game.config_file.as_ref() else {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: format!(
                "{} için otomatik yazılabilir config dosyası bulunamadı. Oyun sayfasından rehbere bakabilirsin.",
                game.name
            ),
        };
    };

    let plan = pareto::generate_optimization_plan(&hw, &game, &target_mode, bottleneck.as_ref());
    config_engine::apply_changes_safely(
        &game.id,
        &game.name,
        game.executable_name.as_deref(),
        &cfg.path,
        &cfg.format,
        &plan.target_mode,
        &plan.changes,
    )
}

#[tauri::command]
fn set_windows_power_plan(plan: String) -> Result<String, String> {
    #[cfg(windows)]
    {
        let (guid, label) = match plan.as_str() {
            "high_performance" => ("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", "Yüksek Performans"),
            "balanced" => ("381b4222-f694-41f0-9685-ff5bb260df2e", "Dengeli"),
            _ => return Err("Geçersiz güç planı.".into()),
        };
        let out = Command::new("powercfg")
            .args(["/setactive", guid])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            return Ok(format!("Windows Güç Planı '{}' olarak ayarlandı.", label));
        } else {
            return Err("Bu sistemde ilgili güç planı GUID'i bulunamadı (Modern Standby laptop olabilir).".into());
        }
    }
    #[cfg(not(windows))]
    Err("Yalnızca Windows'ta desteklenir.".into())
}

#[tauri::command]
fn get_app_preferences(state: State<'_, AppState>) -> AppPreferences {
    state
        .prefs
        .lock()
        .map(|p| p.clone())
        .unwrap_or_else(|_| default_prefs())
}

#[tauri::command]
fn set_config_lock(config_path: String, locked: bool) -> Result<bool, String> {
    config_engine::set_config_readonly_lock(&config_path, locked)
}

#[tauri::command]
fn get_ue_tuner_plan(game: DetectedGame, state: State<'_, AppState>) -> UeTunerPlan {
    let hw = {
        let guard = state.hardware_cache.lock().ok();
        guard.and_then(|g| g.clone())
    }
    .unwrap_or_else(hardware::collect_hardware_profile);
    ue_tuner::build_ue_tuner_plan(&hw, &game)
}

#[tauri::command]
fn apply_ue_tuner(
    game: DetectedGame,
    engine_ini_path: String,
    tweaks: Vec<UeEngineTweak>,
) -> ApplyResult {
    ue_tuner::apply_ue_engine_tweaks(&game, &engine_ini_path, &tweaks)
}

#[tauri::command]
fn is_micro_hud_open(app: tauri::AppHandle) -> bool {
    app.get_webview_window("hud").is_some()
}

fn compute_hud_coords(
    app: &tauri::AppHandle,
    pos: &str,
    hud_w: i32,
    hud_h: i32,
) -> (i32, i32) {
    let margin = 22i32;
    let (mon_w, mon_h) = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| (m.size().width as i32, m.size().height as i32))
        .unwrap_or((1920, 1080));

    match pos {
        "top-right" => ((mon_w - hud_w - margin).max(margin), margin),
        "bottom-left" => (margin, (mon_h - hud_h - 62).max(margin)),
        "bottom-right" => (
            (mon_w - hud_w - margin).max(margin),
            (mon_h - hud_h - 62).max(margin),
        ),
        _ => (margin, margin),
    }
}

#[tauri::command]
async fn close_micro_hud(app: tauri::AppHandle) -> bool {
    if let Some(existing) = app.get_webview_window("hud") {
        let _ = existing.set_always_on_top(false);
        let _ = existing.hide();
        let _ = existing.destroy();
    }
    let _ = app.emit("micro-hud-changed", false);
    false
}

/// Zero-Injection Anti-Cheat Safe Micro-HUD Overlay Window!
/// Async command avoids Windows WebView2 synchronous invoke destroy deadlock.
#[tauri::command]
async fn toggle_micro_hud(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    if let Some(existing) = app.get_webview_window("hud") {
        let _ = existing.set_always_on_top(false);
        let _ = existing.hide();
        let _ = existing.destroy();
        let _ = app.emit("micro-hud-changed", false);
        return Ok(false);
    }

    let pos = state
        .prefs
        .lock()
        .map(|p| p.hud_position.clone())
        .unwrap_or_else(|_| "top-left".into());
    let (x, y) = compute_hud_coords(&app, &pos, 560, 52);

    let hud_win = tauri::WebviewWindowBuilder::new(
        &app,
        "hud",
        tauri::WebviewUrl::App("index.html?view=hud".into()),
    )
    .title("FrameForge Micro-HUD")
    .inner_size(560.0, 52.0)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .shadow(false)
    .focused(false)
    .build()
    .map_err(|e| format!("Mikro-HUD açılamadı: {}", e))?;

    let _ = hud_win.set_position(tauri::PhysicalPosition::new(x, y));
    let _ = app.emit("micro-hud-changed", true);
    Ok(true)
}

#[tauri::command]
fn update_app_preferences(
    prefs: AppPreferences,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    save_prefs(&prefs)?;
    let pos = prefs.hud_position.clone();
    if let Ok(mut guard) = state.prefs.lock() {
        *guard = prefs;
    }
    if let Some(hud_win) = app.get_webview_window("hud") {
        let (x, y) = compute_hud_coords(&app, &pos, 470, 50);
        let _ = hud_win.set_position(tauri::PhysicalPosition::new(x, y));
    }
    Ok(())
}

#[tauri::command]
async fn check_for_updates(
    repo_override: Option<String>,
    state: State<'_, AppState>,
) -> Result<UpdateCheckResult, String> {
    let raw_repo = repo_override.unwrap_or_else(|| {
        state
            .prefs
            .lock()
            .map(|p| p.github_repo.clone())
            .unwrap_or_else(|_| updater::DEFAULT_GITHUB_REPO.to_string())
    });
    let repo = updater::normalize_github_repo(&raw_repo);
    Ok(updater::check_github_update(&repo).await)
}

#[tauri::command]
async fn download_and_install_update(download_url: String) -> Result<String, String> {
    updater::download_and_run_github_update(&download_url).await
}

/// Prepares a single clean folder (`%APPDATA%\FrameForge\training_export\`) containing BOTH
/// the latest `FrameForge_1_5B_Colab_Trainer.ipynb` AND the dataset (`distillation_dataset.jsonl`
/// if collected, otherwise `seed_distillation_dataset.jsonl`), then opens it in Explorer!
#[tauri::command]
fn prepare_training_export_folder() -> Result<String, String> {
    let app_dir = config_engine::get_app_data_dir();
    let export_dir = app_dir.join("training_export");
    fs::create_dir_all(&export_dir)
        .map_err(|e| format!("Eğitim paketi klasörü oluşturulamadı: {}", e))?;

    // Always write the latest embedded Colab notebook
    let nb_dest = export_dir.join("FrameForge_1_5B_Colab_Trainer.ipynb");
    fs::write(&nb_dest, EMBEDDED_COLAB_NOTEBOOK)
        .map_err(|e| format!("Colab defteri yazılamadı: {}", e))?;

    // Copy user's collected distillation dataset if present & non-empty; otherwise provide ready seed dataset
    let user_ds = app_dir.join("distillation_dataset.jsonl");
    let dataset_label = if user_ds.exists()
        && fs::metadata(&user_ds).map(|m| m.len() > 20).unwrap_or(false)
    {
        fs::copy(&user_ds, export_dir.join("distillation_dataset.jsonl"))
            .map_err(|e| format!("Veri seti kopyalanamadı: {}", e))?;
        "distillation_dataset.jsonl"
    } else {
        fs::write(
            export_dir.join("seed_distillation_dataset.jsonl"),
            EMBEDDED_SEED_DATASET,
        )
        .map_err(|e| format!("Başlangıç veri seti yazılamadı: {}", e))?;
        "seed_distillation_dataset.jsonl"
    };

    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(export_dir.to_string_lossy().to_string())
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(format!(
            "Eğitim paketi hazırlandı ve açıldı: {} (İçerik: FrameForge_1_5B_Colab_Trainer.ipynb + {})",
            export_dir.to_string_lossy(),
            dataset_label
        ));
    }
    #[cfg(not(windows))]
    Err("Yalnızca Windows'ta desteklenir.".into())
}

#[tauri::command]
fn open_distillation_folder() -> Result<(), String> {
    let _ = prepare_training_export_folder()?;
    Ok(())
}

#[tauri::command]
fn open_release_url(url: String) -> Result<(), String> {
    let allowed = url.starts_with("https://github.com/")
        || url.starts_with("https://aistudio.google.com/")
        || url.starts_with("https://console.groq.com/")
        || url.starts_with("https://openrouter.ai/")
        || url.starts_with("https://ollama.com/")
        || url.starts_with("https://colab.research.google.com/")
        || url.starts_with("https://drive.google.com/");
    if !allowed {
        return Err("Yalnızca resmi GitHub / Gemini / Groq / OpenRouter / Ollama / Colab / Google Drive adresleri açılabilir.".into());
    }
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    #[cfg(not(windows))]
    Err("Desteklenmiyor.".into())
}

#[tauri::command]
fn hide_to_tray(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn show_main_window(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[tauri::command]
fn get_bios_guide(state: State<'_, AppState>) -> BiosGuideReport {
    let (cpu_name, ram_mhz) = state
        .hardware_cache
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .map(|hw| (hw.cpu.name, hw.ram.speed_mhz))
        .unwrap_or_else(|| (String::new(), None));
    bios_guide::collect_bios_guide(&cpu_name, ram_mhz)
}

#[tauri::command]
async fn run_network_diagnostics() -> Result<NetworkDiagReport, String> {
    tokio::task::spawn_blocking(net_diag::run_network_diagnostics)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_win_boost_overview() -> WinBoostOverview {
    win_boost::inspect_win_boost()
}

#[tauri::command]
fn toggle_win_boost_tweak(tweak_id: String, enable: bool) -> Result<WinBoostOverview, String> {
    win_boost::toggle_win_boost_tweak(&tweak_id, enable)
}

#[tauri::command]
fn apply_all_safe_boosts() -> WinBoostOverview {
    win_boost::apply_all_safe_boosts()
}

#[tauri::command]
fn list_startup_apps() -> Vec<StartupAppEntry> {
    startup_cleaner::list_startup_apps()
}

#[tauri::command]
fn set_startup_app_enabled(name: String, enable: bool) -> Result<Vec<StartupAppEntry>, String> {
    startup_cleaner::set_startup_app_enabled(&name, enable)
}

#[tauri::command]
fn scan_temp_cleanup() -> Vec<TempCleanupTarget> {
    startup_cleaner::scan_temp_cleanup_targets()
}

#[tauri::command]
fn purge_temp_cleanup(target_id: String) -> ShaderCachePurgeResult {
    startup_cleaner::purge_temp_target(&target_id)
}

#[tauri::command]
fn scan_shader_caches() -> Vec<ShaderCacheEntry> {
    shader_cache::scan_shader_caches()
}

#[tauri::command]
fn purge_shader_cache(target_id: String) -> ShaderCachePurgeResult {
    shader_cache::purge_shader_cache(&target_id)
}

#[tauri::command]
fn export_share_code(
    game_name: String,
    profile_key: String,
    target_mode: String,
    changes: Vec<SettingChange>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let gpu_hint = state
        .hardware_cache
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .and_then(|hw| hw.primary_gpu.map(|gp| gp.name))
        .unwrap_or_else(|| "Generic GPU".into());
    share_code::export_share_code(&game_name, &profile_key, &target_mode, &gpu_hint, &changes)
}

#[tauri::command]
fn import_share_code(code: String) -> Result<ImportedShareProfile, String> {
    share_code::import_share_code(&code)
}

#[tauri::command]
fn open_windows_uri(uri: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        if uri.starts_with("ms-settings:") {
            Command::new("cmd")
                .args(["/C", "start", "", &uri])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    Err("Yalnızca güvenli ms-settings: adresleri açılabilir.".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_prefs = load_prefs();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            hardware_cache: Mutex::new(None),
            games_cache: Mutex::new(Vec::new()),
            prefs: Mutex::new(initial_prefs),
        })
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "FrameForge'u Göster", true, None::<&str>)?;
            let close_hud_item = MenuItem::with_id(app, "close_hud", "Mikro-HUD Kapat", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "FrameForge'dan Çık", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &close_hud_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("FrameForge v11.2 — AI PC Game Optimizer (100% Free & Safe)")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "close_hud" => {
                        if let Some(h) = app.get_webview_window("hud") {
                            let _ = h.set_always_on_top(false);
                            let _ = h.hide();
                            let _ = h.destroy();
                        }
                        let _ = app.emit("micro-hud-changed", false);
                    }
                    "quit" => {
                        if let Some(h) = app.get_webview_window("hud") {
                            let _ = h.set_always_on_top(false);
                            let _ = h.hide();
                            let _ = h.destroy();
                        }
                        let _ = presentmon::stop_stream();
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                // NEVER intercept the Micro-HUD window close — always let it close & notify UI!
                if window.label() == "hud" {
                    let _ = app.emit("micro-hud-changed", false);
                    return;
                }
                if window.label() == "main" {
                    let should_hide = app
                        .state::<AppState>()
                        .prefs
                        .lock()
                        .map(|p| p.minimize_to_tray)
                        .unwrap_or(true);
                    if should_hide {
                        api.prevent_close();
                        let _ = window.hide();
                    } else {
                        if let Some(h) = app.get_webview_window("hud") {
                            let _ = h.destroy();
                        }
                        let _ = presentmon::stop_stream();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            scan_hardware,
            get_system_audit,
            scan_games,
            register_custom_game,
            build_optimization_plan,
            recalculate_optimization_plan,
            preview_config_diff,
            apply_optimization_plan,
            list_snapshots,
            rollback_snapshot,
            restore_game_original,
            optimize_all_games,
            restore_all_games_original,
            detect_running_game,
            get_low_level_diagnostics,
            get_cached_silicon_benchmark,
            run_silicon_benchmark,
            get_ml_model,
            retrain_ml_model,
            reset_ml_model,
            save_distillation_example,
            export_community_ml_bundle,
            get_ludusavi_status,
            sync_ludusavi_manifest,
            scan_dlss_dlls,
            scan_background_hogs,
            get_presentmon_status,
            download_presentmon,
            start_presentmon,
            stop_presentmon,
            poll_live_telemetry,
            analyze_telemetry_samples,
            save_telemetry_session,
            list_telemetry_sessions,
            get_ai_config,
            update_ai_config,
            ask_ai,
            check_ollama_installed,
            install_and_start_ollama,
            pull_ollama_model,
            pick_gguf_file,
            download_official_frameforge_model,
            import_gguf_to_ollama,
            list_ollama_models,
            get_ai_memory,
            add_ai_memory,
            delete_ai_memory,
            run_ai_autopilot_audit,
            apply_ai_custom_patch,
            apply_ai_game_mode,
            set_windows_power_plan,
            get_app_preferences,
            update_app_preferences,
            hide_to_tray,
            show_main_window,
            set_config_lock,
            get_ue_tuner_plan,
            apply_ue_tuner,
            is_micro_hud_open,
            toggle_micro_hud,
            close_micro_hud,
            get_bios_guide,
            run_network_diagnostics,
            get_win_boost_overview,
            toggle_win_boost_tweak,
            apply_all_safe_boosts,
            list_startup_apps,
            set_startup_app_enabled,
            scan_temp_cleanup,
            purge_temp_cleanup,
            scan_shader_caches,
            purge_shader_cache,
            export_share_code,
            import_share_code,
            check_for_updates,
            download_and_install_update,
            prepare_training_export_folder,
            open_distillation_folder,
            open_release_url,
            open_windows_uri,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FrameForge");
}
