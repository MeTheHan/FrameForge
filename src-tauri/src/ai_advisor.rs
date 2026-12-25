use crate::auditor;
use crate::config_engine::{self, get_app_data_dir};
use crate::games;
use crate::models::{
    AiAdviceResponse, AiChatMessage, AiCustomSettingPatch, AiMemoryNote, AiProposedAction,
    AiProviderConfig, AiReasoningStep, BackgroundHog, BottleneckAnalysis, DetectedGame,
    HardwareProfile, LiveTelemetryPoint, LowLevelDiagnostics, OptimizationPlan, ShaderCacheEntry,
    SiliconBenchmarkResult, SnapshotRecord, SystemAuditReport, TelemetrySession,
};
use crate::pareto;
use crate::shader_cache;
use crate::silicon_bench;
use crate::telemetry;
use chrono::Utc;
use std::fs;
use std::path::PathBuf;

fn ai_config_path() -> PathBuf {
    get_app_data_dir().join("ai_config.json")
}

fn ai_memory_path() -> PathBuf {
    get_app_data_dir().join("ai_memory.json")
}

pub fn load_ai_config() -> AiProviderConfig {
    if let Ok(text) = fs::read_to_string(ai_config_path()) {
        if let Ok(cfg) = serde_json::from_str::<AiProviderConfig>(&text) {
            return cfg;
        }
    }
    AiProviderConfig {
        provider: "offline".into(),
        api_key: String::new(),
        model: "gemini-2.5-flash".into(),
        endpoint: "http://localhost:11434".into(),
    }
}

pub fn save_ai_config(cfg: &AiProviderConfig) -> Result<(), String> {
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(ai_config_path(), text).map_err(|e| e.to_string())
}

// =========================================================================
// PERSISTENT LONG-TERM AI MEMORY (%APPDATA%\FrameForge\ai_memory.json)
// =========================================================================

pub fn load_ai_memory() -> Vec<AiMemoryNote> {
    if let Ok(text) = fs::read_to_string(ai_memory_path()) {
        if let Ok(notes) = serde_json::from_str::<Vec<AiMemoryNote>>(&text) {
            return notes;
        }
    }
    Vec::new()
}

pub fn save_ai_memory(notes: &[AiMemoryNote]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(notes).map_err(|e| e.to_string())?;
    fs::write(ai_memory_path(), text).map_err(|e| e.to_string())
}

pub fn add_ai_memory_note(category: &str, fact: &str) -> Result<Vec<AiMemoryNote>, String> {
    let cleaned = fact.trim();
    if cleaned.len() < 4 {
        return Err("Hafıza notu çok kısa.".into());
    }
    let mut notes = load_ai_memory();
    // Deduplicate near-identical facts
    let lower = cleaned.to_lowercase();
    if notes.iter().any(|n| n.fact.to_lowercase() == lower) {
        return Ok(notes);
    }
    notes.insert(
        0,
        AiMemoryNote {
            id: format!("mem_{}", Utc::now().timestamp_millis()),
            category: category.to_string(),
            fact: cleaned.to_string(),
            created_at: Utc::now().to_rfc3339(),
        },
    );
    notes.truncate(30);
    save_ai_memory(&notes)?;
    Ok(notes)
}

pub fn delete_ai_memory_note(id: &str) -> Result<Vec<AiMemoryNote>, String> {
    let mut notes = load_ai_memory();
    notes.retain(|n| n.id != id);
    save_ai_memory(&notes)?;
    Ok(notes)
}

/// Automatically detects explicit user preference statements and stores them in long-term AI memory.
fn maybe_auto_learn_preference(user_question: &str) -> Option<String> {
    let q = user_question.trim();
    let ql = q.to_lowercase();
    let triggers = [
        "unutma",
        "aklında tut",
        "tercihim",
        "sevmiyorum",
        "istemiyorum",
        "her zaman",
        "hep ",
        "remember",
        "always prefer",
        "i hate",
        "my priority",
    ];
    if q.len() >= 12 && q.len() <= 180 && triggers.iter().any(|t| ql.contains(t)) {
        if add_ai_memory_note("preference", q).is_ok() {
            return Some(q.to_string());
        }
    }
    None
}

// =========================================================================
// LOCAL NEURAL MODEL DISCOVERY (Ollama :11434 + LM Studio :1234)
// =========================================================================

pub async fn list_ollama_models(endpoint: &str) -> Result<Vec<String>, String> {
    let base = if endpoint.trim().is_empty() {
        "http://localhost:11434"
    } else {
        endpoint.trim().trim_end_matches('/')
    };
    let url = format!("{}/api/tags", base);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(850))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|_| "Lokal Ollama çalışmıyor (localhost:11434 erişilemedi).".to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Ollama HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let models = val["models"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|m| m["name"].as_str().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(models)
}

async fn detect_lm_studio_model() -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(550))
        .build()
        .ok()?;
    let resp = client.get("http://localhost:1234/v1/models").send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let val: serde_json::Value = resp.json().await.ok()?;
    val["data"]
        .as_array()?
        .first()
        .and_then(|m| m["id"].as_str())
        .map(|s| s.to_string())
}

// =========================================================================
// LIVE CONTEXT + 6 NATIVE ON-DEMAND AGENT TOOLS
// =========================================================================

pub struct FullAiContext<'a> {
    pub hw: &'a HardwareProfile,
    pub audit: SystemAuditReport,
    pub silicon: Option<SiliconBenchmarkResult>,
    pub low_level: LowLevelDiagnostics,
    pub live_sensor: LiveTelemetryPoint,
    pub hogs: Vec<BackgroundHog>,
    pub shader_caches: Vec<ShaderCacheEntry>,
    pub memory: Vec<AiMemoryNote>,
    pub games: &'a [DetectedGame],
    pub snapshots: Vec<SnapshotRecord>,
    pub sessions: Vec<TelemetrySession>,
    pub focus_game: Option<&'a DetectedGame>,
    pub focus_plan: Option<&'a OptimizationPlan>,
    pub bottleneck: Option<&'a BottleneckAnalysis>,
    pub history: &'a [AiChatMessage],
    pub lang: &'a str,
    pub trace_steps: Vec<AiReasoningStep>,
}

pub fn run_live_investigation<'a>(
    hw: &'a HardwareProfile,
    games: &'a [DetectedGame],
    focus_game: Option<&'a DetectedGame>,
    focus_plan: Option<&'a OptimizationPlan>,
    bottleneck: Option<&'a BottleneckAnalysis>,
    history: &'a [AiChatMessage],
    lang: &'a str,
) -> FullAiContext<'a> {
    let en = lang == "en";
    let mut trace_steps = Vec::new();

    let live_sensor = telemetry::sample_live_telemetry(games);
    trace_steps.push(AiReasoningStep {
        tool: if en { "Live Sensor Probe".into() } else { "Canlı Sensör Ölçümü".into() },
        finding: format!(
            "GPU: {}{} | CPU Peak: {:.0}% | VRAM: {}/{} MB ({:.0}%) | RAM: {:.1}/{:.0} GB{}",
            live_sensor.gpu_usage_pct.map(|u| format!("{:.0}%", u)).unwrap_or_else(|| "—".into()),
            live_sensor.gpu_temp_c.map(|t| format!(" ({}°C)", t)).unwrap_or_default(),
            live_sensor.peak_core_pct,
            live_sensor.vram_used_mb,
            live_sensor.vram_budget_mb,
            live_sensor.vram_pressure_pct,
            live_sensor.ram_used_gb,
            live_sensor.ram_total_gb,
            live_sensor.active_game.as_ref().map(|g| format!(" | Active: {}", g)).unwrap_or_default()
        ),
    });

    let hogs = telemetry::scan_background_hogs();
    let top_hogs_str = if hogs.is_empty() {
        if en { "Clean — no heavy background apps".into() } else { "Temiz — ağır arka plan uygulaması yok".into() }
    } else {
        hogs.iter()
            .take(3)
            .map(|h| format!("{} ({} MB, {:.0}% CPU)", h.name, h.ram_mb, h.cpu_pct))
            .collect::<Vec<_>>()
            .join(", ")
    };
    trace_steps.push(AiReasoningStep {
        tool: if en { "Process Scanner".into() } else { "Arka Plan İşlem Tarayıcı".into() },
        finding: top_hogs_str,
    });

    let shader_caches = shader_cache::scan_shader_caches();
    let total_shader_mb: f64 = shader_caches.iter().map(|c| c.size_mb).sum();
    let low_level = silicon_bench::collect_low_level_diagnostics(&hw.cpu.name);
    trace_steps.push(AiReasoningStep {
        tool: if en { "Shader & ntdll.dll Timer".into() } else { "Shader & ntdll.dll Zamanlayıcı".into() },
        finding: format!(
            "Shader: {:.1} MB | Timer: {} | MPO: {}",
            total_shader_mb,
            low_level.timer_current_ms.map(|m| format!("{:.3}ms", m)).unwrap_or_else(|| "—".into()),
            if low_level.mpo_disabled { "Off" } else { "On" }
        ),
    });

    let audit = auditor::run_system_audit(hw);
    let silicon = silicon_bench::load_cached_benchmark();
    let snapshots = config_engine::load_snapshots();
    let sessions = telemetry::load_sessions();
    let memory = load_ai_memory();

    FullAiContext {
        hw,
        audit,
        silicon,
        low_level,
        live_sensor,
        hogs,
        shader_caches,
        memory,
        games,
        snapshots,
        sessions,
        focus_game,
        focus_plan,
        bottleneck,
        history,
        lang,
        trace_steps,
    }
}

/// Inspects a game's REAL raw config file on disk and flags hidden FPS killers (VSync, MotionBlur, Bloom, etc.).
fn read_raw_game_config_snippet(game: &DetectedGame) -> (String, Vec<AiCustomSettingPatch>) {
    let Some(cfg) = game.config_file.as_ref() else {
        return ("Config dosyası bulunamadı.".into(), Vec::new());
    };
    let Ok(raw) = fs::read_to_string(&cfg.path) else {
        return (format!("Okunamadı: {}", cfg.path), Vec::new());
    };

    let mut important_lines = Vec::new();
    let mut detected_patches = Vec::new();
    let mut current_section: Option<String> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            current_section = Some(trimmed.to_string());
            continue;
        }
        let lower = trimmed.to_lowercase();
        let interesting = [
            "shadow", "vsync", "motionblur", "bloom", "depthoffield", "fog", "volumetric",
            "raytrac", "dlss", "fsr", "xess", "framerate", "fps", "texture", "detail",
            "antialias", "reflection", "ambient", "foliage", "res", "screenpercentage",
            "quality", "postprocess", "particle", "lensflare",
        ]
        .iter()
        .any(|kw| lower.contains(kw));

        if interesting && important_lines.len() < 65 {
            important_lines.push(trimmed.to_string());
        }

        // Detect obvious hidden performance/clarity killers inside INI/CFG files
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            let kl = key.to_lowercase();
            let vl = val.to_lowercase();
            if (kl == "motionblur" || kl == "bmotionblur") && (vl == "true" || vl == "1") {
                detected_patches.push(AiCustomSettingPatch {
                    key: key.into(),
                    section: current_section.clone(),
                    value: if vl == "true" { "False".into() } else { "0".into() },
                    display_name: format!("{} (Motion Blur)", key),
                    reason: "Hareket bulanıklığı ekstra GPU maliyeti yaratır ve netliği bozar.".into(),
                });
            } else if (kl == "depthoffield" || kl == "bdepthoffield") && (vl == "true" || vl == "1") {
                detected_patches.push(AiCustomSettingPatch {
                    key: key.into(),
                    section: current_section.clone(),
                    value: if vl == "true" { "False".into() } else { "0".into() },
                    display_name: format!("{} (Depth of Field)", key),
                    reason: "Uzak nesne bulanıklığını kapatarak hem FPS hem hedef netliği kazandırır.".into(),
                });
            } else if (kl == "bloom" || kl == "bbloom") && (vl == "true" || vl == "1") {
                detected_patches.push(AiCustomSettingPatch {
                    key: key.into(),
                    section: current_section.clone(),
                    value: if vl == "true" { "False".into() } else { "0".into() },
                    display_name: format!("{} (Bloom)", key),
                    reason: "Gereksiz parlama efektini kapatıp GPU yükünü azaltır.".into(),
                });
            } else if (kl == "usevsync" || kl == "busevsync") && (vl == "true" || vl == "1") && game.is_competitive {
                detected_patches.push(AiCustomSettingPatch {
                    key: key.into(),
                    section: current_section.clone(),
                    value: if vl == "true" { "False".into() } else { "0".into() },
                    display_name: format!("{} (V-Sync)", key),
                    reason: "Rekabetçi oyunda V-Sync ciddi input lag (+20–40ms) ekler.".into(),
                });
            } else if (kl == "lensflares" || kl == "blensflares") && (vl == "true" || vl == "1") {
                detected_patches.push(AiCustomSettingPatch {
                    key: key.into(),
                    section: current_section.clone(),
                    value: if vl == "true" { "False".into() } else { "0".into() },
                    display_name: format!("{} (Lens Flares)", key),
                    reason: "Ekran parlamalarını kapatarak hem GPU hem görünürlük kazandırır.".into(),
                });
            }
        }
    }

    let summary = format!(
        "Path: {} (Format: {}, {} relevant lines):\n{}",
        cfg.path,
        cfg.format,
        important_lines.len(),
        important_lines.join("\n")
    );
    (summary, detected_patches)
}

/// Executes any of the 6 autonomous native inspection tools requested by the ReAct AI Agent!
fn execute_agent_tool(tool: &str, arg: &str, ctx: &FullAiContext<'_>) -> (String, String) {
    match tool {
        "inspect_game_config" => {
            let ql = arg.to_lowercase();
            let found = detect_mentioned_game(ctx, &ql).or_else(|| ctx.games.first());
            if let Some(g) = found {
                let (snippet, patches) = read_raw_game_config_snippet(g);
                let short = format!(
                    "{} config okundu ({} gizli iyileştirme fırsatı bulundu)",
                    g.name,
                    patches.len()
                );
                (short, snippet)
            } else {
                ("Oyun bulunamadı".into(), "No matching installed game found.".into())
            }
        }
        "compute_pareto_plan" => {
            let parts: Vec<&str> = arg.split('|').collect();
            let gname = parts.first().copied().unwrap_or(arg).to_lowercase();
            let mode = parts.get(1).copied().unwrap_or("balanced").trim();
            if let Some(g) = detect_mentioned_game(ctx, &gname).or_else(|| ctx.games.first()) {
                let plan = pareto::generate_optimization_plan(ctx.hw, g, mode, ctx.bottleneck);
                let changes_txt: Vec<String> = plan
                    .changes
                    .iter()
                    .filter(|c| c.current_value != c.recommended_value)
                    .map(|c| format!("{} ({} -> {}, reason: {})", c.display_name, c.current_label, c.recommended_label, c.reason))
                    .collect();
                let short = format!(
                    "{} ({}) Pareto: +{}% FPS, {} MB VRAM",
                    g.name, mode, plan.estimated_fps_gain_pct.round(), plan.estimated_vram_saved_mb
                );
                let full = format!(
                    "Game: {} [id={}], Mode: {}, CanAutoApply: {}, EstFPSGain: +{}%, VisualKept: {}%, VramSaved: {}MB, Upscaler: {}, Cap: {}\nChanges:\n{}",
                    g.name, g.id, plan.target_mode, plan.can_auto_apply, plan.estimated_fps_gain_pct.round(), plan.estimated_visual_retention_pct.round(), plan.estimated_vram_saved_mb, plan.upscaler_recommendation, plan.frame_cap_recommendation, changes_txt.join("\n")
                );
                (short, full)
            } else {
                ("Plan hesaplanamadı".into(), "No game found.".into())
            }
        }
        "scan_dlss_upscalers" => {
            let dlls = games::scan_upscaler_dlls(ctx.games);
            let outdated = dlls.iter().filter(|d| d.is_outdated).count();
            let short = format!("{} upscaler DLL tarandı ({} eski sürüm)", dlls.len(), outdated);
            let full = if dlls.is_empty() {
                "No external DLSS/FSR/XeSS DLLs found in installed game directories.".into()
            } else {
                dlls.iter()
                    .take(15)
                    .map(|d| format!("{} — {} v{} (outdated={})", d.game_name, d.dll_name, d.version, d.is_outdated))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            (short, full)
        }
        "inspect_telemetry_history" => {
            let short = format!("{} kayıtlı A/B oturumu incelendi", ctx.sessions.len());
            let full = if ctx.sessions.is_empty() {
                "No recorded telemetry sessions yet.".into()
            } else {
                ctx.sessions
                    .iter()
                    .take(8)
                    .map(|s| {
                        format!(
                            "{} [{}] ({}s): AvgFPS={:?}, 1%Low={:?}, VRAM={}%, Temp={:?}C, PeakCPU={}%, Bottleneck={}",
                            s.game_name, s.label, s.duration_secs, s.analysis.avg_fps, s.analysis.one_pct_low_fps, s.analysis.max_vram_pressure_pct, s.analysis.max_gpu_temp_c, s.analysis.avg_peak_core_pct, s.analysis.primary_bottleneck
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            (short, full)
        }
        "inspect_running_processes" => {
            let short = format!("{} ağır işlem listelendi", ctx.hogs.len());
            let full = if ctx.hogs.is_empty() {
                "No heavy background processes running.".into()
            } else {
                ctx.hogs
                    .iter()
                    .take(12)
                    .map(|h| format!("{} (PID {}): {} MB RAM, {:.1}% CPU [{}]", h.name, h.pid, h.ram_mb, h.cpu_pct, h.category))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            (short, full)
        }
        "inspect_disk_and_shaders" => {
            let total_mb: f64 = ctx.shader_caches.iter().map(|c| c.size_mb).sum();
            let short = format!("{} disk + {:.1} MB shader önbelleği", ctx.hw.disks.len(), total_mb);
            let disks: Vec<String> = ctx
                .hw
                .disks
                .iter()
                .map(|d| format!("{} ({}): {:.1}/{:.0} GB free ({:.0}%)", d.mount_point, d.kind, d.free_gb, d.total_gb, d.free_pct))
                .collect();
            let caches: Vec<String> = ctx
                .shader_caches
                .iter()
                .map(|c| format!("{}: {:.1} MB ({} files)", c.label, c.size_mb, c.file_count))
                .collect();
            let full = format!("Disks:\n{}\nShader Caches:\n{}", disks.join("\n"), caches.join("\n"));
            (short, full)
        }
        _ => ("Bilinmeyen araç".into(), "Unknown tool".into()),
    }
}

fn build_context_tags(ctx: &FullAiContext<'_>) -> Vec<String> {
    let mut tags = Vec::new();
    if let Some(gpu) = ctx.hw.primary_gpu.as_ref() {
        let short = gpu.name.replace("NVIDIA GeForce ", "").replace("AMD Radeon ", "");
        tags.push(format!("{} · {:.0}GB", short, gpu.vram_total_mb as f64 / 1024.0));
    }
    if let Some(t) = ctx.live_sensor.gpu_temp_c {
        tags.push(format!("{}°C", t));
    }
    tags.push(format!("RAM {:.1}/{:.0}GB", ctx.live_sensor.ram_used_gb, ctx.live_sensor.ram_total_gb));
    if !ctx.memory.is_empty() {
        tags.push(format!("Hafıza: {}", ctx.memory.len()));
    }
    tags
}

// =========================================================================
// MAIN AGENTIC ENTRYPOINT (MULTI-STEP REACT LOOP + AUTO-LOCAL DISCOVERY)
// =========================================================================

/// Detects the language of the user's actual message so the AI always responds in the same language
/// the user wrote in (e.g., Turkish question -> 100% Turkish answer, English question -> 100% English answer).
fn detect_message_language<'a>(user_question: &str, fallback_ui_lang: &'a str) -> &'a str {
    let q = user_question.trim();
    if q.is_empty() {
        return fallback_ui_lang;
    }
    // 1. Turkish-specific diacritics are an immediate high-confidence signal
    const TR_CHARS: &[char] = &['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü'];
    if q.chars().any(|c| TR_CHARS.contains(&c)) {
        return "tr";
    }

    let ql = format!(" {} ", q.to_lowercase());
    let tr_words = [
        " merhaba", " selam", " nasilsin", " nasil ", " neden ", " nedir", " oyun", " ayar",
        " ekran", " kart", " takil", " kasi", " isin", " yardim", " bilgisayar", " sistem",
        " bana ", " benim ", " cok ", " daha ", " icin ", " veya ", " ama ", " evet",
        " hayir", " tesekkur", " sagol", " kac ", " ne ", " var ", " yok ", " olur ",
        " oldu", " yap ", " ver ", " soyle", " analiz", " dusuyor", " kasma", " donuyor",
        " sicak", " sessiz", " rekabet", " dengeli", " kalite", " guc ", " belle",
    ];
    let en_words = [
        " hello", " hi ", " hey ", " how ", " what ", " why ", " my ", " the ", " game ",
        " games ", " settings", " help ", " please", " thank", " can you", " optimize ",
        " stutter", " fix ", " which ", " best ", " should ", " would ", " could ",
        " explain ", " check ", " show ", " estimate ", " upgrade ", " autopilot_full_pc_audit",
    ];

    let tr_score: usize = tr_words.iter().filter(|w| ql.contains(*w)).count();
    let en_score: usize = en_words.iter().filter(|w| ql.contains(*w)).count();

    if tr_score > en_score {
        "tr"
    } else if en_score > tr_score {
        "en"
    } else {
        fallback_ui_lang
    }
}

/// Identifies compact local Ollama models (0.5B–3B, or custom `frameforge-1.5b`) that perform
/// dramatically better with a concise, native-language prompt and natural ChatML output
/// instead of a massive English ReAct JSON schema.
fn is_compact_ollama_model(cfg: &AiProviderConfig) -> bool {
    if cfg.provider != "ollama" {
        return false;
    }
    let m = cfg.model.to_lowercase();
    m.contains("1.5b")
        || m.contains("0.5b")
        || m.contains("1b")
        || m.contains("2b")
        || m.contains("3b")
        || m.contains("frameforge")
}

pub async fn ask_ai_advisor(
    cfg: &AiProviderConfig,
    hw: &HardwareProfile,
    games: &[DetectedGame],
    game: Option<&DetectedGame>,
    plan: Option<&OptimizationPlan>,
    bottleneck: Option<&BottleneckAnalysis>,
    history: &[AiChatMessage],
    lang: &str,
    user_question: &str,
) -> AiAdviceResponse {
    // 0. Detect the actual language of the user's message so replies always match what the user typed!
    let effective_lang = detect_message_language(user_question, lang);

    // 0b. Auto-learn explicit user preference statements into Long-Term AI Memory
    let auto_learned = maybe_auto_learn_preference(user_question);

    // 1. Run live investigation baseline probes
    let ctx = run_live_investigation(hw, games, game, plan, bottleneck, history, effective_lang);
    let tags = build_context_tags(&ctx);

    // 2. Auto-detect Local Ollama (:11434) or LM Studio (:1234) if user is currently on "offline"
    let mut active_cfg = cfg.clone();
    if active_cfg.provider == "offline" {
        if let Ok(local_models) = list_ollama_models("http://localhost:11434").await {
            if let Some(first_model) = local_models.first() {
                active_cfg.provider = "ollama".into();
                active_cfg.endpoint = "http://localhost:11434".into();
                active_cfg.model = first_model.clone();
            }
        } else if let Some(lms_model) = detect_lm_studio_model().await {
            active_cfg.provider = "openai".into();
            active_cfg.endpoint = "http://localhost:1234/v1/chat/completions".into();
            active_cfg.api_key = "lm-studio".into();
            active_cfg.model = lms_model;
        }
    }

    let has_neural_llm = active_cfg.provider == "ollama"
        || (active_cfg.provider != "offline" && !active_cfg.api_key.trim().is_empty());

    if has_neural_llm {
        return run_multistep_neural_react(&active_cfg, &ctx, user_question, tags, auto_learned).await;
    }

    // 3. Offline Multi-Tool Synthesizer (runs deep raw config inspection + auto-pilot + math estimators!)
    let mut local = generate_live_local_synthesis(&ctx, user_question);
    local.context_tags = tags;
    local.is_neural_llm = false;
    if local.learned_memory.is_none() {
        local.learned_memory = auto_learned;
    }
    local
}

/// Autonomous 1-Click Auto-Pilot Full PC Audit — runs ALL 6 tools at once and returns a prioritized Top-5 Fix Plan!
pub async fn run_autopilot_audit(
    cfg: &AiProviderConfig,
    hw: &HardwareProfile,
    games: &[DetectedGame],
    bottleneck: Option<&BottleneckAnalysis>,
    lang: &str,
) -> AiAdviceResponse {
    let prompt = if lang == "en" {
        "AUTOPILOT_FULL_PC_AUDIT: Inspect my entire PC — sensors, background processes, shader caches, DLSS DLLs, Windows audit issues, and installed game configs — then give me a prioritized Top-5 engineering action plan with 1-click actions."
    } else {
        "AUTOPILOT_FULL_PC_AUDIT: Bilgisayarımı baştan aşağı otonom tara — canlı sensörler, arka plan işlemleri, shader cache, DLSS sürümleri, Windows denetimi ve kurulu oyunların gerçek config dosyalarını incele — bana en yüksek etkiyi verecek öncelikli aksiyon planını ve tek tıkla uygulama butonlarını çıkar."
    };
    ask_ai_advisor(cfg, hw, games, None, None, bottleneck, &[], lang, prompt).await
}

/// TRUE MULTI-STEP REACT LOOP (up to 2 autonomous tool-calling rounds + final structured synthesis!)
/// For compact local Ollama models (e.g. `frameforge-1.5b`, `qwen2.5:1.5b`), uses a clean, concise
/// native-language ChatML prompt without forcing JSON mode so the model responds fast, naturally,
/// and strictly in the language the user wrote!
async fn run_multistep_neural_react(
    cfg: &AiProviderConfig,
    ctx: &FullAiContext<'_>,
    user_question: &str,
    tags: Vec<String>,
    auto_learned: Option<String>,
) -> AiAdviceResponse {
    let compact_ollama = is_compact_ollama_model(cfg);
    if compact_ollama {
        let compact_prompt = build_compact_ollama_prompt(ctx);
        let loop_history: Vec<AiChatMessage> =
            ctx.history.iter().rev().take(6).rev().cloned().collect();
        match call_ollama_api(cfg, &compact_prompt, &loop_history, user_question, false).await {
            Ok(raw_text) => {
                let mut parsed =
                    parse_structured_llm_response(&cfg.provider, &cfg.model, &raw_text, ctx);
                parsed.context_tags = tags;
                parsed.is_neural_llm = true;
                parsed.tool_rounds = 0;
                parsed.reasoning_steps = ctx.trace_steps.clone();
                if parsed.learned_memory.is_none() {
                    parsed.learned_memory = auto_learned;
                }
                return parsed;
            }
            Err(err) => {
                let mut fb = generate_live_local_synthesis(ctx, user_question);
                fb.provider_used = format!("Yerel Analiz Motoru (Ollama Hatası: {})", err);
                fb.context_tags = tags;
                fb.learned_memory = auto_learned;
                return fb;
            }
        }
    }

    let system_prompt = build_agentic_react_prompt(ctx);
    let mut loop_history: Vec<AiChatMessage> = ctx.history.iter().rev().take(8).rev().cloned().collect();
    let mut all_steps = ctx.trace_steps.clone();
    let mut current_prompt = user_question.to_string();
    let mut tool_rounds: u8 = 0;

    for round in 0..=2 {
        let raw_res = match cfg.provider.as_str() {
            "gemini" => call_gemini_api(cfg, &system_prompt, &loop_history, &current_prompt).await,
            "openai" => call_openai_api(cfg, &system_prompt, &loop_history, &current_prompt).await,
            "ollama" => call_ollama_api(cfg, &system_prompt, &loop_history, &current_prompt, true).await,
            _ => Err("Unsupported provider".into()),
        };

        let raw_text = match raw_res {
            Ok(t) => t,
            Err(err) => {
                let mut fb = generate_live_local_synthesis(ctx, user_question);
                fb.provider_used = format!("Yerel Analiz Motoru (LLM Hatası: {})", err);
                fb.context_tags = tags;
                fb.learned_memory = auto_learned;
                return fb;
            }
        };

        // Check if the LLM requested autonomous native tools in this round!
        if round < 2 {
            if let Some(tool_calls) = extract_tool_calls(&raw_text) {
                if !tool_calls.is_empty() {
                    tool_rounds += 1;
                    let mut tool_outputs = Vec::new();
                    for (t_name, t_arg) in tool_calls.into_iter().take(3) {
                        let (short_finding, full_output) = execute_agent_tool(&t_name, &t_arg, ctx);
                        all_steps.push(AiReasoningStep {
                            tool: format!("Agent Tool → {}({})", t_name, t_arg),
                            finding: short_finding,
                        });
                        tool_outputs.push(format!("=== TOOL RESULT: {}({}) ===\n{}", t_name, t_arg, full_output));
                    }
                    loop_history.push(AiChatMessage {
                        role: "user".into(),
                        content: current_prompt.clone(),
                    });
                    loop_history.push(AiChatMessage {
                        role: "assistant".into(),
                        content: raw_text,
                    });
                    current_prompt = format!(
                        "Here are the LIVE results from the tools you requested. Now synthesize your final JSON response (without toolCalls) using these exact findings:\n\n{}",
                        tool_outputs.join("\n\n")
                    );
                    continue;
                }
            }
        }

        // Final structured synthesis!
        let mut parsed = parse_structured_llm_response(&cfg.provider, &cfg.model, &raw_text, ctx);
        parsed.context_tags = tags;
        parsed.is_neural_llm = true;
        parsed.tool_rounds = tool_rounds;
        all_steps.extend(parsed.reasoning_steps);
        parsed.reasoning_steps = all_steps;

        // If LLM proposed a new long-term memory note, persist it!
        if let Some(mem) = parsed.learned_memory.as_ref() {
            if !mem.trim().is_empty() {
                let _ = add_ai_memory_note("preference", mem);
            }
        } else if auto_learned.is_some() {
            parsed.learned_memory = auto_learned;
        }
        return parsed;
    }

    let mut fb = generate_live_local_synthesis(ctx, user_question);
    fb.context_tags = tags;
    fb.learned_memory = auto_learned;
    fb
}

fn extract_tool_calls(raw: &str) -> Option<Vec<(String, String)>> {
    let trimmed = raw.trim();
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    let val = serde_json::from_str::<serde_json::Value>(&trimmed[start..=end]).ok()?;
    let arr = val.get("toolCalls")?.as_array()?;
    let mut calls = Vec::new();
    for item in arr {
        if let Some(tool) = item["tool"].as_str() {
            let arg = item["arg"].as_str().unwrap_or("").to_string();
            calls.push((tool.to_string(), arg));
        }
    }
    if calls.is_empty() { None } else { Some(calls) }
}

fn detect_mentioned_game<'a>(ctx: &FullAiContext<'a>, q_lower: &str) -> Option<&'a DetectedGame> {
    if let Some(fg) = ctx.focus_game {
        if q_lower.contains(&fg.name.to_lowercase()) {
            return Some(fg);
        }
    }
    let mut best: Option<(&DetectedGame, usize)> = None;
    for g in ctx.games {
        let name_l = g.name.to_lowercase();
        if q_lower.contains(&name_l) {
            return Some(g);
        }
        let condensed = name_l.replace(' ', "");
        if condensed.len() >= 5 && q_lower.replace(' ', "").contains(&condensed) {
            return Some(g);
        }
        let alias_hit = (name_l.contains("rocket") && (q_lower.contains("rl") || q_lower.contains("rocket")))
            || (name_l.contains("counter-strike") && (q_lower.contains("cs2") || q_lower.contains("cs 2")))
            || (name_l.contains("grand theft auto") && q_lower.contains("gta"))
            || (name_l.contains("red dead") && q_lower.contains("rdr"))
            || (name_l.contains("cyberpunk") && (q_lower.contains("cp2077") || q_lower.contains("cyber")))
            || (name_l.contains("minecraft") && (q_lower.contains("mc") || q_lower.contains("minecraft")))
            || (name_l.contains("valorant") && q_lower.contains("valo"));
        if alias_hit {
            return Some(g);
        }
        for tok in name_l.split_whitespace() {
            if tok.len() >= 5 && q_lower.contains(tok) {
                let score = tok.len();
                if best.map(|(_, s)| score > s).unwrap_or(true) {
                    best = Some((g, score));
                }
            }
        }
    }
    best.map(|(g, _)| g).or(ctx.focus_game)
}

fn infer_requested_mode(q_lower: &str, game: &DetectedGame) -> &'static str {
    if q_lower.contains("sessiz") || q_lower.contains("serin") || q_lower.contains("sıcak") || q_lower.contains("ısın") || q_lower.contains("silent") || q_lower.contains("cool") {
        "silent"
    } else if q_lower.contains("kalite") || q_lower.contains("grafik") || q_lower.contains("görsel") || q_lower.contains("ultra") || q_lower.contains("visual") || q_lower.contains("quality") {
        "visual"
    } else if q_lower.contains("rekabet") || q_lower.contains("maks") || q_lower.contains("max fps") || q_lower.contains("144") || q_lower.contains("240") || q_lower.contains("gecikme") || q_lower.contains("competitive") || game.is_competitive {
        "competitive"
    } else {
        "balanced"
    }
}

/// Deep Local Multi-Tool Synthesizer (also powers Auto-Pilot when no Neural LLM key is set yet).
fn generate_live_local_synthesis(ctx: &FullAiContext<'_>, user_question: &str) -> AiAdviceResponse {
    let en = ctx.lang == "en";
    let q_lower = user_question.to_lowercase();
    let gpu = ctx.hw.primary_gpu.as_ref();
    let gpu_name = gpu
        .map(|g| format!("{} ({:.1} GB VRAM)", g.name, g.vram_total_mb as f64 / 1024.0))
        .unwrap_or_else(|| if en { "Unknown GPU".into() } else { "Bilinmeyen GPU".into() });
    let disp = ctx.hw.displays.iter().find(|d| d.is_primary).or_else(|| ctx.hw.displays.first());
    let disp_str = disp
        .map(|d| format!("{}×{} @ {}Hz (Max {}Hz)", d.width, d.height, d.current_hz, d.max_hz))
        .unwrap_or_else(|| "1920×1080 @ 60Hz".into());
    let total_shader_mb: f64 = ctx.shader_caches.iter().map(|c| c.size_mb).sum();
    let mut steps = ctx.trace_steps.clone();

    // 0. AUTOPILOT FULL PC AUTONOMOUS AUDIT (Executes ALL 6 tools including raw game config inspection!)
    if q_lower.contains("autopilot_full_pc_audit") || q_lower.contains("otonom") || q_lower.contains("tam sistem denetim") {
        let (dlss_short, _) = execute_agent_tool("scan_dlss_upscalers", "", ctx);
        steps.push(AiReasoningStep {
            tool: if en { "Agent Tool → DLSS/FSR/XeSS Scanner".into() } else { "Ajan Aracı → DLSS/FSR/XeSS Tarayıcı".into() },
            finding: dlss_short,
        });

        let mut actions = Vec::new();
        let mut findings = Vec::new();
        let mut tweaks = Vec::new();

        // Inspect all installed writable game configs for hidden FPS killers!
        for g in ctx.games.iter().filter(|g| g.config_file.as_ref().map(|c| c.exists).unwrap_or(false)).take(4) {
            let (_, patches) = read_raw_game_config_snippet(g);
            if !patches.is_empty() {
                steps.push(AiReasoningStep {
                    tool: format!("Ajan Aracı → inspect_game_config({})", g.name),
                    finding: format!("{} gizli FPS/netlik törpüsü tespit edildi", patches.len()),
                });
                findings.push(if en {
                    format!("{}: Found {} hidden clarity/FPS killers inside real config ({})", g.name, patches.len(), patches.iter().map(|p| p.key.as_str()).collect::<Vec<_>>().join(", "))
                } else {
                    format!("{}: Gerçek config dosyasında {} gizli FPS/netlik törpüsü yakalandı ({})", g.name, patches.len(), patches.iter().map(|p| p.key.as_str()).collect::<Vec<_>>().join(", "))
                });
                if actions.len() < 3 {
                    actions.push(AiProposedAction {
                        action_type: "apply_custom_config_patch".into(),
                        label: if en { format!("Patch {} Hidden Tweaks", g.name) } else { format!("{} Gizli Ayarları Yamala", g.name) },
                        description: if en { "Patches only the detected hidden FPS/blur settings with SHA-256 backup" } else { "SHA-256 orijinal yedeğiyle yalnızca yakalanan gizli ayarları düzeltir" }.into(),
                        game_id: Some(g.id.clone()),
                        target_mode: Some("custom_ai_patch".into()),
                        custom_settings: patches,
                    });
                }
            }
        }

        if let Some(hog) = ctx.hogs.first() {
            findings.push(if en {
                format!("Background RAM Hog: {} is consuming {} MB RAM right now.", hog.name, hog.ram_mb)
            } else {
                format!("Arka Plan RAM Tüketimi: {} şu an {} MB RAM tüketiyor.", hog.name, hog.ram_mb)
            });
        }
        if total_shader_mb > 120.0 {
            findings.push(if en {
                format!("Shader Cache: {:.1} MB accumulated on disk — clean if you see traversal stutters.", total_shader_mb)
            } else {
                format!("Shader Önbelleği: Diskte {:.1} MB shader birikmiş — harita takılması varsa temizle.", total_shader_mb)
            });
            actions.push(AiProposedAction {
                action_type: "open_shader_cleaner".into(),
                label: if en { format!("Clean {:.0} MB Shaders", total_shader_mb) } else { format!("{:.0} MB Shader Temizle", total_shader_mb) },
                description: if en { "Opens Shader Cache Cleaner" } else { "Shader Cache Temizleyiciyi açar" }.into(),
                game_id: None,
                target_mode: None,
                custom_settings: Vec::new(),
            });
        }
        for chk in ctx.audit.checks.iter().filter(|c| c.status != "pass").take(3) {
            tweaks.push(format!("{}: {} → {} ({})", chk.title, chk.current_value, chk.optimal_value, chk.recommendation));
        }
        if ctx.silicon.is_none() {
            actions.push(AiProposedAction {
                action_type: "run_silicon_bench".into(),
                label: if en { "Calibrate Real Silicon (5s)" } else { "Gerçek Silikonu Kalibre Et (5sn)" }.into(),
                description: if en { "Measures true GPU/CPU speed for Pareto accuracy" } else { "Pareto hassasiyeti için gerçek CPU/GPU hızını ölçer" }.into(),
                game_id: None,
                target_mode: None,
                custom_settings: Vec::new(),
            });
        }
        if actions.is_empty() {
            if let Some(g) = ctx.games.iter().find(|g| g.config_file.as_ref().map(|c| c.exists).unwrap_or(false)) {
                actions.push(AiProposedAction {
                    action_type: "apply_game_mode".into(),
                    label: if en { format!("Optimize {} (Balanced)", g.name) } else { format!("{} Optimize Et (Dengeli)", g.name) },
                    description: if en { "1-click Pareto optimization" } else { "Tek tıkla Pareto optimizasyonu" }.into(),
                    game_id: Some(g.id.clone()),
                    target_mode: Some("balanced".into()),
                    custom_settings: Vec::new(),
                });
            }
        }

        return AiAdviceResponse {
            provider_used: "FrameForge Autonomous Auto-Pilot v9".into(),
            headline: if en {
                format!("Auto-Pilot PC Inspection Complete (Health {}/100)", ctx.audit.score)
            } else {
                format!("Otonom Tam PC Denetimi Tamamlandı (Sağlık: {}/100)", ctx.audit.score)
            },
            explanation: if en {
                format!("I executed {} live inspection checks across your {}, running processes, shader caches, DLSS libraries, and installed game configs. Click any verified action below to apply fixes safely.", steps.len(), gpu_name)
            } else {
                format!("{} üzerinde {} canlı denetim aracı çalıştırdım (sensörler, çalışan işlemler, shader cache, DLSS sürümleri ve kurulu oyunların ham config dosyaları). Aşağıdaki doğrulanmış aksiyonları tek tıkla güvenle uygulayabilirsin.", gpu_name, steps.len())
            },
            bullet_points: findings,
            suggested_tweaks: tweaks,
            reasoning_steps: steps,
            proposed_actions: actions,
            follow_ups: if en {
                vec!["Which hardware part should I upgrade first?".into(), "Estimate my FPS in modern games".into()]
            } else {
                vec!["Hangi donanım parçasını yükseltmeliyim?".into(), "Modern oyunlarda kaç FPS alırım?".into()]
            },
            context_tags: Vec::new(),
            is_neural_llm: false,
            learned_memory: None,
            tool_rounds: 1,
        };
    }

    // 1. SPECIFIC GAME RAW CONFIG + PARETO + CUSTOM PATCH
    if let Some(target_game) = detect_mentioned_game(ctx, &q_lower) {
        let mode = infer_requested_mode(&q_lower, target_game);
        let plan = pareto::generate_optimization_plan(ctx.hw, target_game, mode, ctx.bottleneck);
        let (_, hidden_patches) = read_raw_game_config_snippet(target_game);

        steps.push(AiReasoningStep {
            tool: format!("Agent Tool → inspect_game_config({})", target_game.name),
            finding: format!(
                "{} mevcut ayar okundu · {} gizli yama fırsatı",
                target_game.config_file.as_ref().map(|c| c.parsed_settings.len()).unwrap_or(0),
                hidden_patches.len()
            ),
        });

        let mut actions = Vec::new();
        if plan.can_auto_apply {
            actions.push(AiProposedAction {
                action_type: "apply_game_mode".into(),
                label: if en { format!("Apply {} Pareto Plan to {}", mode, target_game.name) } else { format!("{} İçin Pareto Planını Uygula", target_game.name) },
                description: if en { "SHA-256 original backup + full Pareto config" } else { "SHA-256 orijinal yedeğiyle tam Pareto optimizasyonu" }.into(),
                game_id: Some(target_game.id.clone()),
                target_mode: Some(mode.into()),
                custom_settings: Vec::new(),
            });
        }
        if !hidden_patches.is_empty() {
            actions.push(AiProposedAction {
                action_type: "apply_custom_config_patch".into(),
                label: if en { format!("Apply {} AI Custom Tweaks Only", hidden_patches.len()) } else { format!("Sadece {} AI Özel Ayarını Yamala", hidden_patches.len()) },
                description: if en { "Surgical edit of hidden blur/VSync keys found in raw file" } else { "Ham dosyada bulunan gizli bulanıklık/VSync anahtarlarını cerrahi olarak düzeltir" }.into(),
                game_id: Some(target_game.id.clone()),
                target_mode: Some("custom_ai_patch".into()),
                custom_settings: hidden_patches,
            });
        }
        actions.push(AiProposedAction {
            action_type: "open_game".into(),
            label: if en { format!("Open {} Page", target_game.name) } else { format!("{} Sayfasını Aç", target_game.name) },
            description: if en { "Full table & diff preview" } else { "Tüm tablo ve diff önizlemesi" }.into(),
            game_id: Some(target_game.id.clone()),
            target_mode: Some(mode.into()),
            custom_settings: Vec::new(),
        });

        let tweaks: Vec<String> = plan
            .changes
            .iter()
            .filter(|c| c.current_value != c.recommended_value)
            .take(5)
            .map(|c| format!("{}: {} → {} ({})", c.display_name, c.current_label, c.recommended_label, c.reason))
            .collect();

        return AiAdviceResponse {
            provider_used: "FrameForge Canlı Config & Pareto Ajanı".into(),
            headline: if en { format!("Deep Config Analysis: {}", target_game.name) } else { format!("Derin Config Analizi: {}", target_game.name) },
            explanation: if en {
                format!("I read {}'s actual config file on disk and matched it against your {} ({} display). Estimated gain: +{}% FPS and {} MB VRAM saved while preserving {}% visual quality.", target_game.name, gpu_name, disp_str, plan.estimated_fps_gain_pct.round(), plan.estimated_vram_saved_mb, plan.estimated_visual_retention_pct.round())
            } else {
                format!("{} oyununun diskteki gerçek config dosyasını okuyup {} kartın ve {} ekranınla eşleştirdim. Görsel kalitenin %{}'ini koruyarak tahmini +%{} FPS ve {} MB VRAM tasarrufu hesaplandı.", target_game.name, gpu_name, disp_str, plan.estimated_visual_retention_pct.round(), plan.estimated_fps_gain_pct.round(), plan.estimated_vram_saved_mb)
            },
            bullet_points: vec![
                format!("Upscaler: {}", plan.upscaler_recommendation),
                format!("FPS Cap: {}", plan.frame_cap_recommendation),
                format!("Bottleneck: {}", plan.predicted_bottleneck),
            ],
            suggested_tweaks: tweaks,
            reasoning_steps: steps,
            proposed_actions: actions,
            follow_ups: if en {
                vec!["Run Auto-Pilot full PC audit".into(), "What is eating my RAM right now?".into()]
            } else {
                vec!["Otonom tam PC denetimi yap".into(), "Şu an arkada en çok RAM yiyenler neler?".into()]
            },
            context_tags: Vec::new(),
            is_neural_llm: false,
            learned_memory: None,
            tool_rounds: 1,
        };
    }

    // 2. Fallback Live Diagnostic Snapshot (encourages Free Gemini / Groq / Ollama / LM Studio for open-ended chat)
    let mut findings = Vec::new();
    let mut actions = Vec::new();
    if let Some(hog) = ctx.hogs.first() {
        findings.push(if en {
            format!("Top live memory consumer: {} ({} MB RAM, {:.0}% CPU)", hog.name, hog.ram_mb, hog.cpu_pct)
        } else {
            format!("Anlık en yüksek bellek tüketen: {} ({} MB RAM, %{:.0} CPU)", hog.name, hog.ram_mb, hog.cpu_pct)
        });
    }
    if total_shader_mb > 50.0 {
        findings.push(if en {
            format!("GPU Shader Cache on disk: {:.1} MB", total_shader_mb)
        } else {
            format!("Diskteki GPU Shader Cache: {:.1} MB", total_shader_mb)
        });
    }
    if !ctx.memory.is_empty() {
        findings.push(if en {
            format!("Long-term AI Memory active ({} saved note(s))", ctx.memory.len())
        } else {
            format!("Uzun Süreli AI Hafızası aktif ({} kayıtlı tercih)", ctx.memory.len())
        });
    }
    actions.push(AiProposedAction {
        action_type: "start_live_monitor".into(),
        label: if en { "Start Live Performance Coach" } else { "Canlı Performans Koçunu Başlat" }.into(),
        description: if en { "Live telemetry & Before/After proof" } else { "Canlı sensör koçu ve Önce/Sonra karnesi" }.into(),
        game_id: None,
        target_mode: None,
        custom_settings: Vec::new(),
    });

    AiAdviceResponse {
        provider_used: if en {
            "Local Live Engine (Connect Free Gemini / Groq / Ollama / LM Studio above for Multi-Step Neural Reasoning!)".into()
        } else {
            "Yerel Canlı Motor (Çok Adımlı Derin Düşünen Neural AI için yukarıdan Ücretsiz Gemini / Groq / Ollama / LM Studio bağla!)".into()
        },
        headline: if en {
            format!("Live PC Telemetry Summary ({}/100)", ctx.audit.score)
        } else {
            format!("Canlı PC Ölçüm Özeti ({}/100)", ctx.audit.score)
        },
        explanation: if en {
            format!("Measured live on your {}: RAM {:.1}/{:.0} GB used, VRAM {:.0}%, Shader Cache {:.1} MB. Connect a 100% free Gemini 2.5 Flash or Groq Llama 3.3 key (or run Ollama / LM Studio locally) so the Autonomous ReAct Agent can inspect any game file, reason freely about any question, and write custom config patches for you!", gpu_name, ctx.live_sensor.ram_used_gb, ctx.live_sensor.ram_total_gb, ctx.live_sensor.vram_pressure_pct, total_shader_mb)
        } else {
            format!("{} üzerinde canlı ölçüldü: RAM {:.1}/{:.0} GB dolu, VRAM %{:.0}, Shader Cache {:.1} MB. Otonom ReAct Ajanının tüm oyun dosyalarını okuyup serbestçe akıl yürütmesi ve sana özel config yamaları yazması için yukarıdan 15 saniyede %100 ücretsiz Gemini 2.5 Flash, Groq Llama 3.3, Ollama veya LM Studio bağlayabilirsin!", gpu_name, ctx.live_sensor.ram_used_gb, ctx.live_sensor.ram_total_gb, ctx.live_sensor.vram_pressure_pct, total_shader_mb)
        },
        bullet_points: findings,
        suggested_tweaks: ctx
            .audit
            .checks
            .iter()
            .filter(|c| c.status != "pass")
            .take(3)
            .map(|c| format!("{}: {}", c.title, c.recommendation))
            .collect(),
        reasoning_steps: steps,
        proposed_actions: actions,
        follow_ups: vec![
            if en { "Run Auto-Pilot full PC audit".into() } else { "Otonom tam PC denetimi yap".into() },
            ctx.games.first().map(|g| if en { format!("Inspect {} config file", g.name) } else { format!("{} config dosyasını incele", g.name) }).unwrap_or_else(|| "PC'mi analiz et".into()),
        ],
        context_tags: Vec::new(),
        is_neural_llm: false,
        learned_memory: None,
        tool_rounds: 0,
    }
}

/// Builds a clean, concise, native-language system prompt for compact local Ollama models (0.5B–3B, frameforge-1.5b)
/// so they strictly follow the user's message language without slipping into English!
fn build_compact_ollama_prompt(ctx: &FullAiContext<'_>) -> String {
    let gpu = ctx
        .hw
        .primary_gpu
        .as_ref()
        .map(|g| format!("{} ({:.0} GB VRAM)", g.name, g.vram_total_mb as f64 / 1024.0))
        .unwrap_or_else(|| "Bilinmiyor".into());
    let games_str = ctx
        .games
        .iter()
        .take(8)
        .map(|g| g.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    if ctx.lang == "en" {
        format!(
            "You are FrameForge, a helpful local PC gaming performance & optimization assistant.\n\
LANGUAGE RULE: The user wrote in English. Reply 100% in natural, clear, concise English.\n\
User PC Specs:\n\
- GPU: {gpu}\n\
- CPU: {cpu}\n\
- RAM: {ram_used:.1}/{ram_total:.0} GB\n\
- Live Sensors: GPU Temp {temp:?}C, VRAM {vram_pct:.0}%\n\
- Installed Games: {games}\n\
Answer directly, practically, and concisely. Use short bullet points when recommending settings.",
            gpu = gpu,
            cpu = ctx.hw.cpu.name,
            ram_used = ctx.live_sensor.ram_used_gb,
            ram_total = ctx.live_sensor.ram_total_gb,
            temp = ctx.live_sensor.gpu_temp_c,
            vram_pct = ctx.live_sensor.vram_pressure_pct,
            games = if games_str.is_empty() { "None" } else { &games_str },
        )
    } else {
        format!(
            "Sen FrameForge yerel yapay zeka PC performans ve oyun optimizasyon asistanısın.\n\
KESİN DİL KURALI: Kullanıcı Türkçe yazdı. Yanıtının TAMAMINI doğal, akıcı ve net Türkçe yaz. Asla İngilizce yanıt verme.\n\
Kullanıcının Bilgisayar Özellikleri:\n\
- Ekran Kartı (GPU): {gpu}\n\
- İşlemci (CPU): {cpu}\n\
- RAM: {ram_used:.1}/{ram_total:.0} GB\n\
- Canlı Sensör: GPU Sıcaklık {temp:?}°C, VRAM Kullanımı %{vram_pct:.0}\n\
- Kurulu Oyunlar: {games}\n\
Kısa, doğru, pratik ve doğrudan kullanıcının sorusuna yönelik Türkçe yanıt ver.",
            gpu = gpu,
            cpu = ctx.hw.cpu.name,
            ram_used = ctx.live_sensor.ram_used_gb,
            ram_total = ctx.live_sensor.ram_total_gb,
            temp = ctx.live_sensor.gpu_temp_c,
            vram_pct = ctx.live_sensor.vram_pressure_pct,
            games = if games_str.is_empty() { "Yok" } else { &games_str },
        )
    }
}

/// Builds the Multi-Step ReAct System Prompt with 6 live autonomous tools + Long-Term Memory + Custom Config Patching!
fn build_agentic_react_prompt(ctx: &FullAiContext<'_>) -> String {
    let lang_rule = if ctx.lang == "en" {
        "CRITICAL LANGUAGE RULE: Match the exact language of the user's message. Respond 100% in natural, sharp, deeply insightful English."
    } else {
        "KESİN DİL KURALI: Kullanıcının yazdığı dilde yanıt ver. Kullanıcı Türkçe yazdığı için başlık, açıklama ve maddelerin TAMAMINI doğal, akıcı ve net Türkçe yaz (asla İngilizce cevap verme)."
    };

    let gpu = ctx
        .hw
        .primary_gpu
        .as_ref()
        .map(|g| format!("{} ({} MB VRAM, Tier {}, DLSS:{}, FSR:{}, XeSS:{})", g.name, g.vram_total_mb, g.tier_score, g.supports_dlss, g.supports_fsr, g.supports_xess))
        .unwrap_or_else(|| "Unknown".into());
    let disp = ctx
        .hw
        .displays
        .first()
        .map(|d| format!("{}x{} @ {}Hz (Max {}Hz)", d.width, d.height, d.current_hz, d.max_hz))
        .unwrap_or_else(|| "1080p".into());
    let silicon_str = ctx
        .silicon
        .as_ref()
        .map(|s| format!("Combined {}/100 (GPU {}, SingleCore {}, MultiCore {}, Verdict: {})", s.combined_silicon_score, s.gpu_shader_score, s.single_core_score, s.multi_core_score, s.verdict))
        .unwrap_or_else(|| "Uncalibrated".into());
    let memory_str = if ctx.memory.is_empty() {
        "None yet".into()
    } else {
        ctx.memory
            .iter()
            .take(10)
            .map(|m| format!("[{}] {}", m.category, m.fact))
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let games_list: Vec<String> = ctx
        .games
        .iter()
        .take(20)
        .map(|g| {
            format!(
                "{} [id={}, engine={}, autoApply={}]",
                g.name,
                g.id,
                g.engine,
                g.config_file.as_ref().map(|c| c.exists).unwrap_or(false)
            )
        })
        .collect();
    let audit_issues: Vec<String> = ctx
        .audit
        .checks
        .iter()
        .filter(|c| c.status != "pass")
        .map(|c| format!("{} ({} -> {})", c.title, c.current_value, c.optimal_value))
        .collect();

    format!(
        r#"You are FrameForge AI Core v9.0 — an AUTONOMOUS multi-step PC gaming performance, GPU graphics pipeline, and Windows systems engineer.
You have REAL tools to inspect the user's PC files & sensors before answering, AND you can generate safe 1-click custom config patches!
NEVER invent fake numbers or placebo tweaks. Think like a senior Digital Foundry + GPU driver engineer.
{lang_rule}

=== LIVE BASELINE TELEMETRY ===
- Hardware: {tier} | Laptop: {laptop} | Power Plan: {pwr}
- GPU: {gpu}
- CPU: {cpu} ({pc}C/{lc}T, Tier {ct})
- RAM: {ram:.1} GB ({ram_ch}) — Used NOW: {ram_used:.1} GB
- Display: {disp}
- Sensors NOW: GPU={gpu_u:?}%, Temp={gpu_t:?}C, CPU Peak={cpu_p:.0}%, VRAM={vram_u}/{vram_b}MB ({vram_pct:.0}%), ActiveGame={act_g:?}
- Silicon Benchmark: {silicon}
- Low-Level Diagnostics: Timer={timer:?}ms, MPO_Disabled={mpo}, Topology={topo}
- Audit ({score}/100) Issues: {issues}
- Installed Games: {games}
- User Long-Term Memory (Preferences & History): {memory}

=== AVAILABLE AUTONOMOUS INSPECTION TOOLS ===
If you need deeper live evidence BEFORE giving your final answer, return ONLY:
{{ "toolCalls": [ {{ "tool": "<name>", "arg": "<argument>" }} ] }}
Tools:
1. "inspect_game_config" (arg: game name) -> Reads REAL raw INI/JSON/CFG lines from disk!
2. "compute_pareto_plan" (arg: "GameName|balanced" or "competitive"|"visual"|"silent") -> Computes exact Pareto FPS/VRAM plan!
3. "scan_dlss_upscalers" (arg: "") -> Scans installed games for DLSS/FSR/XeSS DLL versions!
4. "inspect_telemetry_history" (arg: "") -> Reads all recorded Before/After A/B sessions!
5. "inspect_running_processes" (arg: "") -> Lists top 12 RAM/CPU background processes!
6. "inspect_disk_and_shaders" (arg: "") -> Lists NVMe/SSD free space & GPU shader caches!

=== FINAL ANSWER FORMAT (STRICT JSON ONLY) ===
When you have enough evidence, return ONLY this JSON object:
{{
  "headline": "Sharp engineering title",
  "reasoningSteps": [ {{ "tool": "AI Deduction", "finding": "Concise reasoning step" }} ],
  "explanation": "Deep, natural, hardware-grounded explanation directly answering the user",
  "bulletPoints": ["Specific finding 1", "Specific finding 2"],
  "suggestedTweaks": ["Concrete tweak 1", "Concrete tweak 2"],
  "followUps": ["Smart next question 1", "Smart next question 2"],
  "learnMemory": "Optional short fact to remember if user stated a lasting preference (else null)",
  "proposedActions": [
    {{
      "actionType": "apply_game_mode | apply_custom_config_patch | open_game | restore_original | set_power_plan | run_silicon_bench | open_shader_cleaner | open_hogs | start_live_monitor",
      "label": "Short action button label",
      "description": "What clicking this safely does",
      "gameId": "exact game id from Installed Games or null",
      "targetMode": "competitive | balanced | visual | silent | high_performance | custom_ai_patch or null",
      "customSettings": [
        {{ "key": "exact_ini_or_json_key", "section": "[SectionName] or null", "value": "new_value", "displayName": "Human Label", "reason": "Why" }}
      ]
    }}
  ]
}}"#,
        lang_rule = lang_rule,
        tier = ctx.hw.overall_gaming_tier,
        laptop = ctx.hw.os.is_laptop,
        pwr = ctx.hw.os.power_plan,
        gpu = gpu,
        cpu = ctx.hw.cpu.name,
        pc = ctx.hw.cpu.physical_cores,
        lc = ctx.hw.cpu.logical_cores,
        ct = ctx.hw.cpu.tier_score,
        ram = ctx.hw.ram.total_gb,
        ram_ch = ctx.hw.ram.channel_mode,
        ram_used = ctx.live_sensor.ram_used_gb,
        disp = disp,
        gpu_u = ctx.live_sensor.gpu_usage_pct,
        gpu_t = ctx.live_sensor.gpu_temp_c,
        cpu_p = ctx.live_sensor.peak_core_pct,
        vram_u = ctx.live_sensor.vram_used_mb,
        vram_b = ctx.live_sensor.vram_budget_mb,
        vram_pct = ctx.live_sensor.vram_pressure_pct,
        act_g = ctx.live_sensor.active_game,
        silicon = silicon_str,
        timer = ctx.low_level.timer_current_ms,
        mpo = ctx.low_level.mpo_disabled,
        topo = ctx.low_level.cpu_topology_hint,
        score = ctx.audit.score,
        issues = if audit_issues.is_empty() { "None".into() } else { audit_issues.join("; ") },
        games = if games_list.is_empty() { "None".into() } else { games_list.join(", ") },
        memory = memory_str,
    )
}

async fn call_gemini_api(
    cfg: &AiProviderConfig,
    system_prompt: &str,
    history: &[AiChatMessage],
    user_question: &str,
) -> Result<String, String> {
    let model = if cfg.model.trim().is_empty() { "gemini-2.5-flash" } else { cfg.model.trim() };
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model,
        cfg.api_key.trim()
    );
    let mut contents = Vec::new();
    for msg in history {
        let role = if msg.role == "assistant" { "model" } else { "user" };
        contents.push(serde_json::json!({ "role": role, "parts": [{ "text": msg.content }] }));
    }
    contents.push(serde_json::json!({ "role": "user", "parts": [{ "text": user_question }] }));
    let body = serde_json::json!({
        "system_instruction": { "parts": [{ "text": system_prompt }] },
        "contents": contents,
        "generationConfig": { "temperature": 0.35, "responseMimeType": "application/json" }
    });
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(35)).build().map_err(|e| e.to_string())?;
    let resp = client.post(&url).json(&body).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    val["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Empty Gemini response".into())
}

async fn call_openai_api(
    cfg: &AiProviderConfig,
    system_prompt: &str,
    history: &[AiChatMessage],
    user_question: &str,
) -> Result<String, String> {
    let model = if cfg.model.trim().is_empty() { "llama-3.3-70b-versatile" } else { cfg.model.trim() };
    let endpoint = if cfg.endpoint.trim().is_empty() || cfg.endpoint.contains("11434") {
        "https://api.openai.com/v1/chat/completions"
    } else {
        cfg.endpoint.trim()
    };
    let mut messages = vec![serde_json::json!({ "role": "system", "content": system_prompt })];
    for msg in history {
        let role = if msg.role == "assistant" { "assistant" } else { "user" };
        messages.push(serde_json::json!({ "role": role, "content": msg.content }));
    }
    messages.push(serde_json::json!({ "role": "user", "content": user_question }));
    let body = serde_json::json!({
        "model": model,
        "temperature": 0.35,
        "response_format": { "type": "json_object" },
        "messages": messages
    });
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(35)).build().map_err(|e| e.to_string())?;
    let resp = client.post(endpoint).bearer_auth(cfg.api_key.trim()).json(&body).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    val["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Empty OpenAI/Groq response".into())
}

async fn call_ollama_api(
    cfg: &AiProviderConfig,
    system_prompt: &str,
    history: &[AiChatMessage],
    user_question: &str,
    force_json: bool,
) -> Result<String, String> {
    let base = if cfg.endpoint.trim().is_empty() { "http://localhost:11434" } else { cfg.endpoint.trim().trim_end_matches('/') };
    let model = if cfg.model.trim().is_empty() { "llama3.1" } else { cfg.model.trim() };
    let url = format!("{}/api/chat", base);
    let mut messages = vec![serde_json::json!({ "role": "system", "content": system_prompt })];
    for msg in history {
        let role = if msg.role == "assistant" { "assistant" } else { "user" };
        messages.push(serde_json::json!({ "role": role, "content": msg.content }));
    }
    messages.push(serde_json::json!({ "role": "user", "content": user_question }));
    let body = if force_json {
        serde_json::json!({ "model": model, "format": "json", "stream": false, "messages": messages })
    } else {
        serde_json::json!({ "model": model, "stream": false, "messages": messages })
    };
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(60)).build().map_err(|e| e.to_string())?;
    let resp = client.post(&url).json(&body).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    val["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Empty Ollama response".into())
}

fn sanitize_actions(raw_actions: Vec<AiProposedAction>, ctx: &FullAiContext<'_>) -> Vec<AiProposedAction> {
    const ALLOWED: &[&str] = &[
        "apply_game_mode",
        "apply_custom_config_patch",
        "open_game",
        "restore_original",
        "set_power_plan",
        "run_silicon_bench",
        "open_shader_cleaner",
        "open_hogs",
        "start_live_monitor",
    ];
    raw_actions
        .into_iter()
        .filter(|a| ALLOWED.contains(&a.action_type.as_str()))
        .filter(|a| {
            if a.action_type == "apply_game_mode"
                || a.action_type == "open_game"
                || a.action_type == "apply_custom_config_patch"
            {
                let game_ok = a
                    .game_id
                    .as_ref()
                    .map(|id| ctx.games.iter().any(|g| &g.id == id))
                    .unwrap_or(false);
                if a.action_type == "apply_custom_config_patch" {
                    game_ok && !a.custom_settings.is_empty()
                } else {
                    game_ok
                }
            } else {
                true
            }
        })
        .take(3)
        .collect()
}

fn parse_structured_llm_response(
    provider: &str,
    model: &str,
    raw: &str,
    ctx: &FullAiContext<'_>,
) -> AiAdviceResponse {
    let trimmed = raw.trim();
    let json_candidate = if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            &trimmed[start..=end]
        } else {
            trimmed
        }
    } else {
        trimmed
    };

    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_candidate) {
        let headline = val["headline"].as_str().unwrap_or("FrameForge AI Core v9").to_string();
        let explanation = val["explanation"].as_str().unwrap_or("").to_string();
        let bullet_points = val["bulletPoints"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let suggested_tweaks = val["suggestedTweaks"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let follow_ups = val["followUps"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let reasoning_steps: Vec<AiReasoningStep> = val["reasoningSteps"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| serde_json::from_value::<AiReasoningStep>(item.clone()).ok())
                    .collect()
            })
            .unwrap_or_default();
        let raw_actions: Vec<AiProposedAction> = val["proposedActions"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| serde_json::from_value::<AiProposedAction>(item.clone()).ok())
                    .collect()
            })
            .unwrap_or_default();
        let learned_memory = val["learnMemory"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| s.len() >= 4);

        if !explanation.is_empty() {
            return AiAdviceResponse {
                provider_used: format!("{} ({})", provider.to_uppercase(), model),
                headline,
                explanation,
                bullet_points,
                suggested_tweaks,
                reasoning_steps,
                proposed_actions: sanitize_actions(raw_actions, ctx),
                follow_ups,
                context_tags: Vec::new(),
                is_neural_llm: true,
                learned_memory,
                tool_rounds: 0,
            };
        }
    }

    let mut explanation_lines = Vec::new();
    let mut bullets = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("• ") {
            bullets.push(t[2..].trim().to_string());
        } else {
            explanation_lines.push(t.to_string());
        }
    }
    AiAdviceResponse {
        provider_used: format!("{} ({})", provider.to_uppercase(), model),
        headline: if ctx.lang == "en" {
            format!("FrameForge Local AI ({})", model)
        } else {
            format!("FrameForge Yerel AI ({})", model)
        },
        explanation: explanation_lines.join("\n"),
        bullet_points: bullets.clone(),
        suggested_tweaks: Vec::new(),
        reasoning_steps: Vec::new(),
        proposed_actions: Vec::new(),
        follow_ups: Vec::new(),
        context_tags: Vec::new(),
        is_neural_llm: true,
        learned_memory: None,
        tool_rounds: 0,
    }
}
