use crate::config_engine;
use crate::models::{
    ApplyResult, DetectedGame, HardwareProfile, SettingChange, UeEngineTweak, UeTunerPlan,
};
use std::fs;
use std::path::PathBuf;

/// Inspects an Unreal Engine 4/5 game's config directory and builds a hardware-calibrated
/// `Engine.ini` stutter-killer & DXGI VRAM Pool plan.
pub fn build_ue_tuner_plan(hw: &HardwareProfile, game: &DetectedGame) -> UeTunerPlan {
    let is_ue = game.engine.contains("Unreal");
    let vram_budget_mb = hw
        .primary_gpu
        .as_ref()
        .map(|g| g.vram_budget_mb.max(g.vram_total_mb))
        .unwrap_or(6144);

    // Optimal UE4/5 texture streaming pool = ~60% of actual DXGI VRAM budget, safely clamped
    let optimal_pool_mb = ((vram_budget_mb as f64 * 0.60) as u64)
        .clamp(1536, 10240)
        / 256
        * 256;

    let engine_ini_path: Option<PathBuf> = game.config_file.as_ref().and_then(|cfg| {
        let p = PathBuf::from(&cfg.path);
        p.parent().map(|dir| dir.join("Engine.ini"))
    });

    let existing_text = engine_ini_path
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default();

    let has_key = |k: &str| {
        existing_text
            .lines()
            .any(|l| l.trim().to_lowercase().starts_with(&format!("{}=", k.to_lowercase())))
    };

    let tweaks = vec![
        UeEngineTweak {
            key: "r.Streaming.PoolSize".into(),
            section: "[/Script/Engine.RendererSettings]".into(),
            value: optimal_pool_mb.to_string(),
            title: format!("DXGI VRAM Doku Havuzu ({} MB)", optimal_pool_mb),
            description: format!(
                "Ekran kartının gerçek {} MB DXGI VRAM bütçesine göre kalibre edilir. Geç yüklenen bulanık dokuları ve VRAM kaynaklı takılmaları önler.",
                vram_budget_mb
            ),
            enabled: true,
            already_present: has_key("r.Streaming.PoolSize"),
        },
        UeEngineTweak {
            key: "r.Streaming.LimitPoolSizeToVRAM".into(),
            section: "[/Script/Engine.RendererSettings]".into(),
            value: "1".into(),
            title: "VRAM Taşma (Spillover) Koruması".into(),
            description: "Doku havuzunun sistem RAM'ine taşarak PCIe darboğazı ve mikrotakılma yaratmasını engeller.".into(),
            enabled: true,
            already_present: has_key("r.Streaming.LimitPoolSizeToVRAM"),
        },
        UeEngineTweak {
            key: "r.CreateShadersOnLoad".into(),
            section: "[/Script/Engine.RendererSettings]".into(),
            value: "1".into(),
            title: "Yükleme Anında Shader Ön-Derleme".into(),
            description: "Oyun içinde yeni efekt/bölge açıldığında yaşanan ani shader takılmalarını azaltır.".into(),
            enabled: true,
            already_present: has_key("r.CreateShadersOnLoad"),
        },
        UeEngineTweak {
            key: "r.SceneColorFringeQuality".into(),
            section: "[/Script/Engine.RendererSettings]".into(),
            value: "0".into(),
            title: "Chromatic Aberration Kapat (Keskinlik)".into(),
            description: "Kenarlardaki renk dağılması bulanıklığını kaldırır; görüntüyü netleştirir ve küçük GPU tasarrufu sağlar.".into(),
            enabled: true,
            already_present: has_key("r.SceneColorFringeQuality"),
        },
        UeEngineTweak {
            key: "r.MotionBlurQuality".into(),
            section: "[/Script/Engine.RendererSettings]".into(),
            value: "0".into(),
            title: "Motion Blur Kapat (Net Hareket)".into(),
            description: "Hızlı kamera dönüşlerinde bulanıklığı sıfırlar ve %2–4 ekstra GPU rahatlığı sunar.".into(),
            enabled: game.is_competitive,
            already_present: has_key("r.MotionBlurQuality"),
        },
    ];

    UeTunerPlan {
        supported: is_ue && engine_ini_path.is_some(),
        engine_ini_path: engine_ini_path.map(|p| p.to_string_lossy().to_string()),
        recommended_pool_mb: optimal_pool_mb,
        vram_budget_mb,
        tweaks,
    }
}

/// Safely applies selected UE4/5 `Engine.ini` tweaks with SHA-256 backup (creates `Engine.ini` if absent).
pub fn apply_ue_engine_tweaks(
    game: &DetectedGame,
    engine_ini_path: &str,
    tweaks: &[UeEngineTweak],
) -> ApplyResult {
    let selected: Vec<&UeEngineTweak> = tweaks.iter().filter(|t| t.enabled).collect();
    if selected.is_empty() {
        return ApplyResult {
            success: false,
            snapshot: None,
            applied_count: 0,
            message: "Uygulanacak en az bir UE Engine.ini ayarı seç.".into(),
        };
    }

    let path = PathBuf::from(engine_ini_path);
    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&path, "[/Script/Engine.RendererSettings]\r\n") {
            return ApplyResult {
                success: false,
                snapshot: None,
                applied_count: 0,
                message: format!("Engine.ini oluşturulamadı: {}", e),
            };
        }
    }

    let changes: Vec<SettingChange> = selected
        .iter()
        .map(|t| SettingChange {
            key: t.key.clone(),
            section: Some(t.section.clone()),
            display_name: t.title.clone(),
            current_value: String::new(),
            recommended_value: t.value.clone(),
            current_label: String::new(),
            recommended_label: t.value.clone(),
            available_levels: Vec::new(),
            gpu_gain_pct: 0.0,
            cpu_gain_pct: 0.0,
            vram_delta_mb: 0,
            visual_loss_pct: 0.0,
            efficiency_score: 10.0,
            reason: t.description.clone(),
            category: "Engine.ini".into(),
        })
        .collect();

    config_engine::apply_changes_safely(
        &game.id,
        &format!("{} (Engine.ini)", game.name),
        game.executable_name.as_deref(),
        engine_ini_path,
        "ini",
        "ue_stutter_killer",
        &changes,
    )
}
