import { invoke } from "@tauri-apps/api/core";
import type {
  AiAdviceResponse,
  AiChatMessage,
  AiCustomSettingPatch,
  AiMemoryNote,
  AiProviderConfig,
  AppPreferences,
  ApplyResult,
  BackgroundHog,
  BiosGuideReport,
  BottleneckAnalysis,
  BulkOperationResult,
  ConfigDiffPreview,
  DetectedGame,
  DlssScanEntry,
  HardwareProfile,
  ImportedShareProfile,
  LiveTelemetryPoint,
  LowLevelDiagnostics,
  LudusaviSyncStatus,
  MlPersonalModel,
  NetworkDiagReport,
  OptimizationPlan,
  PresentMonStatus,
  SettingChange,
  ShaderCacheEntry,
  ShaderCachePurgeResult,
  SiliconBenchmarkResult,
  SnapshotRecord,
  StartupAppEntry,
  SystemAuditReport,
  TelemetrySession,
  TempCleanupTarget,
  UeEngineTweak,
  UeTunerPlan,
  UpdateCheckResult,
  WinBoostOverview,
} from "../types";

export const api = {
  scanHardware: () => invoke<HardwareProfile>("scan_hardware"),
  getSystemAudit: () => invoke<SystemAuditReport>("get_system_audit"),
  scanGames: () => invoke<DetectedGame[]>("scan_games"),
  registerCustomGame: (name: string, configPath: string) =>
    invoke<DetectedGame>("register_custom_game", { name, configPath }),
  buildOptimizationPlan: (
    game: DetectedGame,
    targetMode: string,
    bottleneck: BottleneckAnalysis | null
  ) =>
    invoke<OptimizationPlan>("build_optimization_plan", {
      game,
      targetMode,
      bottleneck,
    }),
  recalculateOptimizationPlan: (
    plan: OptimizationPlan,
    changes: SettingChange[]
  ) =>
    invoke<OptimizationPlan>("recalculate_optimization_plan", {
      plan,
      changes,
    }),
  previewConfigDiff: (game: DetectedGame, changes: SettingChange[]) =>
    invoke<ConfigDiffPreview>("preview_config_diff", { game, changes }),
  applyOptimizationPlan: (
    game: DetectedGame,
    targetMode: string,
    changes: SettingChange[]
  ) =>
    invoke<ApplyResult>("apply_optimization_plan", {
      game,
      targetMode,
      changes,
    }),
  listSnapshots: () => invoke<SnapshotRecord[]>("list_snapshots"),
  rollbackSnapshot: (snapshotId: string) =>
    invoke<string>("rollback_snapshot", { snapshotId }),
  restoreGameOriginal: (gameId: string) =>
    invoke<string>("restore_game_original", { gameId }),
  optimizeAllGames: (targetMode: string, bottleneck: BottleneckAnalysis | null) =>
    invoke<BulkOperationResult>("optimize_all_games", { targetMode, bottleneck }),
  restoreAllGamesOriginal: () =>
    invoke<BulkOperationResult>("restore_all_games_original"),
  detectRunningGame: () => invoke<string | null>("detect_running_game"),
  getLowLevelDiagnostics: () =>
    invoke<LowLevelDiagnostics>("get_low_level_diagnostics"),
  getCachedSiliconBenchmark: () =>
    invoke<SiliconBenchmarkResult | null>("get_cached_silicon_benchmark"),
  runSiliconBenchmark: (gpuWebglScore: number) =>
    invoke<SiliconBenchmarkResult>("run_silicon_benchmark", { gpuWebglScore }),
  getMlModel: () => invoke<MlPersonalModel>("get_ml_model"),
  retrainMlModel: () => invoke<MlPersonalModel>("retrain_ml_model"),
  resetMlModel: () => invoke<MlPersonalModel>("reset_ml_model"),
  saveDistillationExample: (
    userPrompt: string,
    teacherProvider: string,
    headline: string,
    explanation: string,
    tweaks: string[]
  ) =>
    invoke<number>("save_distillation_example", {
      userPrompt,
      teacherProvider,
      headline,
      explanation,
      tweaks,
    }),
  exportCommunityMlBundle: () =>
    invoke<string>("export_community_ml_bundle"),
  getLudusaviStatus: () => invoke<LudusaviSyncStatus>("get_ludusavi_status"),
  syncLudusaviManifest: () => invoke<LudusaviSyncStatus>("sync_ludusavi_manifest"),
  scanDlssDlls: () => invoke<DlssScanEntry[]>("scan_dlss_dlls"),
  scanBackgroundHogs: () => invoke<BackgroundHog[]>("scan_background_hogs"),
  getPresentMonStatus: () => invoke<PresentMonStatus>("get_presentmon_status"),
  downloadPresentMon: () => invoke<PresentMonStatus>("download_presentmon"),
  startPresentMon: (targetProcess: string | null) =>
    invoke<PresentMonStatus>("start_presentmon", { targetProcess }),
  stopPresentMon: () => invoke<PresentMonStatus>("stop_presentmon"),
  pollLiveTelemetry: () => invoke<LiveTelemetryPoint>("poll_live_telemetry"),
  analyzeTelemetrySamples: (samples: LiveTelemetryPoint[]) =>
    invoke<BottleneckAnalysis>("analyze_telemetry_samples", { samples }),
  saveTelemetrySession: (
    gameName: string,
    label: string,
    durationSecs: number,
    samples: LiveTelemetryPoint[]
  ) =>
    invoke<TelemetrySession[]>("save_telemetry_session", {
      gameName,
      label,
      durationSecs,
      samples,
    }),
  listTelemetrySessions: () =>
    invoke<TelemetrySession[]>("list_telemetry_sessions"),
  getAiConfig: () => invoke<AiProviderConfig>("get_ai_config"),
  updateAiConfig: (config: AiProviderConfig) =>
    invoke<void>("update_ai_config", { config }),
  askAi: (
    question: string,
    game: DetectedGame | null,
    plan: OptimizationPlan | null,
    bottleneck: BottleneckAnalysis | null,
    history?: AiChatMessage[],
    lang?: string
  ) =>
    invoke<AiAdviceResponse>("ask_ai", {
      question,
      game,
      plan,
      bottleneck,
      history: history ?? [],
      lang: lang ?? null,
    }),
  checkOllamaInstalled: () => invoke<boolean>("check_ollama_installed"),
  installAndStartOllama: () => invoke<string>("install_and_start_ollama"),
  pullOllamaModel: (model: string) =>
    invoke<string>("pull_ollama_model", { model }),
  pickGgufFile: () => invoke<string | null>("pick_gguf_file"),
  downloadOfficialFrameforgeModel: () =>
    invoke<string>("download_official_frameforge_model"),
  importGgufToOllama: (ggufPath: string, modelName?: string | null) =>
    invoke<string>("import_gguf_to_ollama", {
      ggufPath,
      modelName: modelName ?? null,
    }),
  listOllamaModels: (endpoint: string) =>
    invoke<string[]>("list_ollama_models", { endpoint }),
  getAiMemory: () => invoke<AiMemoryNote[]>("get_ai_memory"),
  addAiMemory: (category: string, fact: string) =>
    invoke<AiMemoryNote[]>("add_ai_memory", { category, fact }),
  deleteAiMemory: (id: string) =>
    invoke<AiMemoryNote[]>("delete_ai_memory", { id }),
  runAiAutopilotAudit: (
    bottleneck: BottleneckAnalysis | null,
    lang?: string
  ) =>
    invoke<AiAdviceResponse>("run_ai_autopilot_audit", {
      bottleneck,
      lang: lang ?? null,
    }),
  applyAiCustomPatch: (
    gameId: string,
    customSettings: AiCustomSettingPatch[]
  ) =>
    invoke<ApplyResult>("apply_ai_custom_patch", {
      gameId,
      customSettings,
    }),
  applyAiGameMode: (
    gameId: string,
    targetMode: string,
    bottleneck: BottleneckAnalysis | null
  ) =>
    invoke<ApplyResult>("apply_ai_game_mode", {
      gameId,
      targetMode,
      bottleneck,
    }),
  setWindowsPowerPlan: (plan: "balanced" | "high_performance") =>
    invoke<string>("set_windows_power_plan", { plan }),
  getAppPreferences: () => invoke<AppPreferences>("get_app_preferences"),
  updateAppPreferences: (prefs: AppPreferences) =>
    invoke<void>("update_app_preferences", { prefs }),
  hideToTray: () => invoke<void>("hide_to_tray"),
  showMainWindow: () => invoke<void>("show_main_window"),
  setConfigLock: (configPath: string, locked: boolean) =>
    invoke<boolean>("set_config_lock", { configPath, locked }),
  getUeTunerPlan: (game: DetectedGame) =>
    invoke<UeTunerPlan>("get_ue_tuner_plan", { game }),
  applyUeTuner: (
    game: DetectedGame,
    engineIniPath: string,
    tweaks: UeEngineTweak[]
  ) => invoke<ApplyResult>("apply_ue_tuner", { game, engineIniPath, tweaks }),
  isMicroHudOpen: () => invoke<boolean>("is_micro_hud_open"),
  toggleMicroHud: () => invoke<boolean>("toggle_micro_hud"),
  closeMicroHud: () => invoke<boolean>("close_micro_hud"),
  getBiosGuide: () => invoke<BiosGuideReport>("get_bios_guide"),
  runNetworkDiagnostics: () => invoke<NetworkDiagReport>("run_network_diagnostics"),
  getWinBoostOverview: () => invoke<WinBoostOverview>("get_win_boost_overview"),
  toggleWinBoostTweak: (tweakId: string, enable: boolean) =>
    invoke<WinBoostOverview>("toggle_win_boost_tweak", { tweakId, enable }),
  applyAllSafeBoosts: () => invoke<WinBoostOverview>("apply_all_safe_boosts"),
  listStartupApps: () => invoke<StartupAppEntry[]>("list_startup_apps"),
  setStartupAppEnabled: (name: string, enable: boolean) =>
    invoke<StartupAppEntry[]>("set_startup_app_enabled", { name, enable }),
  scanTempCleanup: () => invoke<TempCleanupTarget[]>("scan_temp_cleanup"),
  purgeTempCleanup: (targetId: string) =>
    invoke<ShaderCachePurgeResult>("purge_temp_cleanup", { targetId }),
  scanShaderCaches: () => invoke<ShaderCacheEntry[]>("scan_shader_caches"),
  purgeShaderCache: (targetId: string) =>
    invoke<ShaderCachePurgeResult>("purge_shader_cache", { targetId }),
  exportShareCode: (
    gameName: string,
    profileKey: string,
    targetMode: string,
    changes: SettingChange[]
  ) =>
    invoke<string>("export_share_code", {
      gameName,
      profileKey,
      targetMode,
      changes,
    }),
  importShareCode: (code: string) =>
    invoke<ImportedShareProfile>("import_share_code", { code }),
  checkForUpdates: (repoOverride?: string | null) =>
    invoke<UpdateCheckResult>("check_for_updates", {
      repoOverride: repoOverride ?? null,
    }),
  downloadAndInstallUpdate: (downloadUrl: string) =>
    invoke<string>("download_and_install_update", { downloadUrl }),
  prepareTrainingExportFolder: () =>
    invoke<string>("prepare_training_export_folder"),
  openDistillationFolder: () => invoke<void>("open_distillation_folder"),
  openReleaseUrl: (url: string) => invoke<void>("open_release_url", { url }),
  openWindowsUri: (uri: string) => invoke<void>("open_windows_uri", { uri }),
};
