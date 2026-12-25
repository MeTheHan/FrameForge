use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: String,
    pub vendor: String,
    pub vendor_id: u32,
    pub vram_total_mb: u64,
    pub vram_budget_mb: u64,
    pub vram_used_mb: u64,
    pub shared_memory_mb: u64,
    pub driver_version: Option<String>,
    pub temperature_c: Option<u32>,
    pub utilization_pct: Option<u32>,
    pub clock_mhz: Option<u32>,
    pub power_draw_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub fan_speed_pct: Option<u32>,
    pub tier_score: u32,
    pub is_primary: bool,
    pub supports_dlss: bool,
    pub supports_fsr: bool,
    pub supports_xess: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuInfo {
    pub name: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub base_clock_mhz: u64,
    pub usage_pct: f32,
    pub peak_core_pct: f32,
    pub tier_score: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamInfo {
    pub total_gb: f64,
    pub used_gb: f64,
    pub available_gb: f64,
    pub speed_mhz: Option<u32>,
    pub stick_count: Option<u32>,
    pub channel_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub current_hz: u32,
    pub max_hz: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub mount_point: String,
    pub name: String,
    pub file_system: String,
    pub kind: String,
    pub total_gb: f64,
    pub free_gb: f64,
    pub free_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OsEnvironmentInfo {
    pub os_name: String,
    pub os_version: String,
    pub hags_enabled: Option<bool>,
    pub game_mode_enabled: Option<bool>,
    pub power_plan: String,
    pub is_laptop: bool,
    pub on_battery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareProfile {
    pub gpus: Vec<GpuInfo>,
    pub primary_gpu: Option<GpuInfo>,
    pub cpu: CpuInfo,
    pub ram: RamInfo,
    pub displays: Vec<DisplayInfo>,
    pub disks: Vec<DiskInfo>,
    pub os: OsEnvironmentInfo,
    pub overall_gaming_tier: String,
    pub scanned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditCheck {
    pub id: String,
    pub category: String,
    pub title: String,
    pub status: String, // "pass" | "warn" | "critical" | "info"
    pub impact: String, // "Yüksek" | "Orta" | "Düşük"
    pub summary: String,
    pub recommendation: String,
    pub current_value: String,
    pub optimal_value: String,
    pub can_open_settings: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemAuditReport {
    pub score: u32,
    pub critical_count: usize,
    pub warn_count: usize,
    pub pass_count: usize,
    pub checks: Vec<AuditCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundHog {
    pub pid: u32,
    pub name: String,
    pub cpu_pct: f32,
    pub ram_mb: u64,
    pub category: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DlssScanEntry {
    pub game_name: String,
    pub dll_name: String,
    pub dll_path: String,
    pub version: String,
    pub is_outdated: bool,
    pub status_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFileInfo {
    pub path: String,
    pub format: String, // "ini" | "json" | "valve_kv" | "xml" | "cfg"
    pub exists: bool,
    pub writable: bool,
    pub read_only_locked: bool,
    pub size_bytes: u64,
    pub parsed_settings: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    pub id: String,
    pub name: String,
    pub store: String, // "Steam" | "Epic" | "Ubisoft" | "EA" | "Riot" | "Rockstar" | "GOG" | "Xbox" | "Yerel" | "Custom"
    pub install_dir: String,
    pub executable_name: Option<String>,
    pub engine: String,
    pub config_file: Option<ConfigFileInfo>,
    pub is_competitive: bool,
    pub anti_cheat: Option<String>,
    pub is_running: bool,
    pub profile_key: String,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingLevelOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingChange {
    pub key: String,
    pub section: Option<String>,
    pub display_name: String,
    pub current_value: String,
    pub recommended_value: String,
    pub current_label: String,
    pub recommended_label: String,
    pub available_levels: Vec<SettingLevelOption>,
    pub gpu_gain_pct: f32,
    pub cpu_gain_pct: f32,
    pub vram_delta_mb: i32,
    pub visual_loss_pct: f32,
    pub efficiency_score: f32,
    pub reason: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizationPlan {
    pub game_id: String,
    pub game_name: String,
    pub target_mode: String,
    pub target_fps: u32,
    pub estimated_fps_gain_pct: f32,
    pub estimated_vram_saved_mb: i32,
    pub estimated_visual_retention_pct: f32,
    pub predicted_bottleneck: String,
    pub upscaler_recommendation: String,
    pub frame_cap_recommendation: String,
    pub changes: Vec<SettingChange>,
    pub can_auto_apply: bool,
    pub config_path: Option<String>,
    pub safety_note: String,
    pub summary_tr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    pub line_no: usize,
    pub kind: String, // "context" | "removed" | "added"
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigDiffPreview {
    pub config_path: String,
    pub format: String,
    pub changed_count: usize,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LudusaviSyncStatus {
    pub synced: bool,
    pub games_indexed: usize,
    pub updated_at: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotRecord {
    pub id: String,
    pub game_id: String,
    pub game_name: String,
    pub original_path: String,
    pub backup_path: String,
    pub sha256: String,
    pub target_mode: String,
    pub created_at: String,
    pub changes_count: usize,
    #[serde(default)]
    pub is_original_baseline: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyResult {
    pub success: bool,
    pub snapshot: Option<SnapshotRecord>,
    pub applied_count: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentMonStatus {
    pub available: bool,
    pub running: bool,
    pub binary_path: Option<String>,
    pub target_process: Option<String>,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTelemetryPoint {
    pub timestamp_ms: i64,
    pub cpu_usage_pct: f32,
    pub peak_core_pct: f32,
    pub gpu_usage_pct: Option<f32>,
    pub gpu_temp_c: Option<u32>,
    pub gpu_clock_mhz: Option<u32>,
    pub gpu_power_w: Option<f32>,
    pub vram_used_mb: u64,
    pub vram_budget_mb: u64,
    pub vram_pressure_pct: f32,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub active_game: Option<String>,
    pub active_game_pid: Option<u32>,
    pub active_game_cpu_pct: f32,
    pub active_game_ram_mb: u64,
    // Intel PresentMon ETW live metrics (when active)
    pub fps: Option<f32>,
    pub one_pct_low_fps: Option<f32>,
    pub zero_one_pct_low_fps: Option<f32>,
    pub stutter_score_pct: Option<f32>,
    pub frame_pacing_grade: Option<String>,
    pub frametime_ms: Option<f32>,
    pub gpu_busy_ms: Option<f32>,
    pub cpu_wait_ms: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BottleneckAnalysis {
    pub primary_bottleneck: String,
    pub confidence_pct: u32,
    pub severity: String,
    pub diagnosis_tr: String,
    pub recommended_actions: Vec<String>,
    pub avg_cpu_pct: f32,
    pub avg_peak_core_pct: f32,
    pub avg_gpu_pct: Option<f32>,
    pub max_gpu_temp_c: Option<u32>,
    pub max_vram_pressure_pct: f32,
    pub avg_fps: Option<f32>,
    pub one_pct_low_fps: Option<f32>,
    pub avg_frametime_ms: Option<f32>,
    pub avg_gpu_busy_ms: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySession {
    pub id: String,
    pub game_name: String,
    pub label: String,
    pub started_at: String,
    pub duration_secs: u64,
    pub sample_count: usize,
    pub analysis: BottleneckAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderConfig {
    pub provider: String,
    pub api_key: String,
    pub model: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatMessage {
    pub role: String, // "user" | "assistant"
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiMemoryNote {
    pub id: String,
    pub category: String, // "preference" | "hardware" | "result"
    pub fact: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCustomSettingPatch {
    pub key: String,
    pub section: Option<String>,
    pub value: String,
    pub display_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProposedAction {
    pub action_type: String, // "apply_game_mode" | "apply_custom_config_patch" | "open_game" | "restore_original" | "set_power_plan" | "run_silicon_bench" | "open_shader_cleaner" | "open_hogs" | "start_live_monitor"
    pub label: String,
    pub description: String,
    pub game_id: Option<String>,
    pub target_mode: Option<String>,
    #[serde(default)]
    pub custom_settings: Vec<AiCustomSettingPatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiReasoningStep {
    pub tool: String,
    pub finding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiAdviceResponse {
    pub provider_used: String,
    pub headline: String,
    pub explanation: String,
    pub bullet_points: Vec<String>,
    pub suggested_tweaks: Vec<String>,
    #[serde(default)]
    pub reasoning_steps: Vec<AiReasoningStep>,
    #[serde(default)]
    pub proposed_actions: Vec<AiProposedAction>,
    #[serde(default)]
    pub follow_ups: Vec<String>,
    #[serde(default)]
    pub context_tags: Vec<String>,
    #[serde(default)]
    pub is_neural_llm: bool,
    #[serde(default)]
    pub learned_memory: Option<String>,
    #[serde(default)]
    pub tool_rounds: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UeEngineTweak {
    pub key: String,
    pub section: String,
    pub value: String,
    pub title: String,
    pub description: String,
    pub enabled: bool,
    pub already_present: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UeTunerPlan {
    pub supported: bool,
    pub engine_ini_path: Option<String>,
    pub recommended_pool_mb: u64,
    pub vram_budget_mb: u64,
    pub tweaks: Vec<UeEngineTweak>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShaderCacheEntry {
    pub id: String,
    pub vendor: String,
    pub label: String,
    pub path: String,
    pub file_count: usize,
    pub size_mb: f64,
    pub health_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShaderCachePurgeResult {
    pub removed_files: usize,
    pub skipped_locked: usize,
    pub freed_mb: f64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedShareProfile {
    pub game_name: String,
    pub profile_key: String,
    pub target_mode: String,
    pub gpu_hint: String,
    pub settings: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LowLevelDiagnostics {
    pub timer_current_ms: Option<f32>,
    pub timer_best_ms: Option<f32>,
    pub timer_status: String,
    pub mpo_disabled: bool,
    pub cpu_topology_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiliconBenchmarkResult {
    pub single_core_score: u32,
    pub multi_core_score: u32,
    pub gpu_shader_score: u32,
    pub combined_silicon_score: u32,
    pub single_core_mops: f64,
    pub multi_core_mops: f64,
    pub threads_used: usize,
    pub verdict: String,
    pub measured_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MlLearningEvent {
    pub timestamp: String,
    pub source: String,
    pub summary: String,
    pub gpu_weight_after: f32,
    pub cpu_weight_after: f32,
    pub vram_weight_after: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MlPersonalModel {
    pub gpu_shader_weight: f32,
    pub cpu_drawcall_weight: f32,
    pub vram_sensitivity: f32,
    pub thermal_sensitivity: f32,
    pub sessions_trained: u32,
    pub confidence_pct: u32,
    pub distilled_examples_count: usize,
    pub last_trained_at: Option<String>,
    pub recent_events: Vec<MlLearningEvent>,
    pub insight_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BiosMenuStep {
    pub title: String,
    pub menu_path: String,
    pub target_value: String,
    pub benefit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BiosGuideReport {
    pub board_vendor: String,
    pub board_model: String,
    pub bios_vendor: String,
    pub bios_version: String,
    pub bios_release_date: String,
    pub bios_age_months: Option<i64>,
    pub bios_age_warning: Option<String>,
    pub enter_bios_key: String,
    pub brand_family: String,
    pub steps: Vec<BiosMenuStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PingTargetResult {
    pub id: String,
    pub label: String,
    pub host: String,
    pub avg_ms: Option<f32>,
    pub min_ms: Option<f32>,
    pub max_ms: Option<f32>,
    pub jitter_ms: Option<f32>,
    pub packet_loss_pct: f32,
    pub status: String, // "excellent" | "good" | "warn" | "bad"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkDiagReport {
    pub connection_type: String, // "Ethernet" | "Wi-Fi" | "Unknown"
    pub adapter_name: String,
    pub gateway_ip: Option<String>,
    pub diagnosis_title: String,
    pub diagnosis_detail: String,
    pub recommendation: String,
    pub verdict: String, // "excellent" | "wifi_issue" | "isp_issue" | "offline"
    pub targets: Vec<PingTargetResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WinBoostTweak {
    pub id: String,
    pub title: String,
    pub category: String,
    pub summary: String,
    pub what_changes: String,
    pub current_value: String,
    pub optimal_value: String,
    pub is_applied: bool,
    pub safety_badge: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostTimelineEntry {
    pub id: String,
    pub tweak_id: String,
    pub title: String,
    pub previous_value: String,
    pub new_value: String,
    pub applied_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WinBoostOverview {
    pub tweaks: Vec<WinBoostTweak>,
    pub timeline: Vec<BoostTimelineEntry>,
    pub security_guarantee: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupAppEntry {
    pub name: String,
    pub command: String,
    pub enabled: bool,
    pub impact_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TempCleanupTarget {
    pub id: String,
    pub label: String,
    pub path: String,
    pub file_count: usize,
    pub size_mb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_title: Option<String>,
    pub release_notes: Option<String>,
    pub download_url: Option<String>,
    pub release_page_url: Option<String>,
    pub checked_repo: String,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkOperationResult {
    pub total_eligible: usize,
    pub succeeded: usize,
    pub skipped: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPreferences {
    pub game_sleep_mode: bool,
    pub minimize_to_tray: bool,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default = "default_hud_pos")]
    pub hud_position: String, // "top-left" | "top-right" | "bottom-left" | "bottom-right"
    #[serde(default = "default_hud_opacity")]
    pub hud_opacity: u8,
    #[serde(default = "default_github_repo")]
    pub github_repo: String,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub custom_scan_dirs: Vec<String>,
    #[serde(default = "default_true")]
    pub simple_mode: bool,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default = "default_true")]
    pub auto_game_boost: bool,
}

fn default_lang() -> String {
    "tr".to_string()
}

fn default_hud_pos() -> String {
    "top-left".to_string()
}

fn default_hud_opacity() -> u8 {
    90
}

fn default_github_repo() -> String {
    "MeTheHan/FrameForge".to_string()
}

fn default_true() -> bool {
    true
}
