export interface GpuInfo {
  name: string;
  vendor: string;
  vendorId: number;
  vramTotalMb: number;
  vramBudgetMb: number;
  vramUsedMb: number;
  sharedMemoryMb: number;
  driverVersion: string | null;
  temperatureC: number | null;
  utilizationPct: number | null;
  clockMhz: number | null;
  powerDrawW: number | null;
  powerLimitW: number | null;
  fanSpeedPct: number | null;
  tierScore: number;
  isPrimary: boolean;
  supportsDlss: boolean;
  supportsFsr: boolean;
  supportsXess: boolean;
}

export interface CpuInfo {
  name: string;
  physicalCores: number;
  logicalCores: number;
  baseClockMhz: number;
  usagePct: number;
  peakCorePct: number;
  tierScore: number;
}

export interface RamInfo {
  totalGb: number;
  usedGb: number;
  availableGb: number;
  speedMhz: number | null;
  stickCount: number | null;
  channelMode: string;
}

export interface DisplayInfo {
  name: string;
  width: number;
  height: number;
  currentHz: number;
  maxHz: number;
  isPrimary: boolean;
}

export interface DiskInfo {
  mountPoint: string;
  name: string;
  fileSystem: string;
  kind: string;
  totalGb: number;
  freeGb: number;
  freePct: number;
}

export interface OsEnvironmentInfo {
  osName: string;
  osVersion: string;
  hagsEnabled: boolean | null;
  gameModeEnabled: boolean | null;
  powerPlan: string;
  isLaptop: boolean;
  onBattery: boolean;
}

export interface HardwareProfile {
  gpus: GpuInfo[];
  primaryGpu: GpuInfo | null;
  cpu: CpuInfo;
  ram: RamInfo;
  displays: DisplayInfo[];
  disks: DiskInfo[];
  os: OsEnvironmentInfo;
  overallGamingTier: string;
  scannedAt: string;
}

export interface AuditCheck {
  id: string;
  category: string;
  title: string;
  status: "pass" | "warn" | "critical" | "info";
  impact: string;
  summary: string;
  recommendation: string;
  currentValue: string;
  optimalValue: string;
  canOpenSettings: string | null;
}

export interface SystemAuditReport {
  score: number;
  criticalCount: number;
  warnCount: number;
  passCount: number;
  checks: AuditCheck[];
}

export interface BackgroundHog {
  pid: number;
  name: string;
  cpuPct: number;
  ramMb: number;
  category: string;
  note: string;
}

export interface DlssScanEntry {
  gameName: string;
  dllName: string;
  dllPath: string;
  version: string;
  isOutdated: boolean;
  statusNote: string;
}

export interface ConfigFileInfo {
  path: string;
  format: string;
  exists: boolean;
  writable: boolean;
  readOnlyLocked: boolean;
  sizeBytes: number;
  parsedSettings: Record<string, string>;
}

export interface DetectedGame {
  id: string;
  name: string;
  store: string;
  installDir: string;
  executableName: string | null;
  engine: string;
  configFile: ConfigFileInfo | null;
  isCompetitive: boolean;
  antiCheat: string | null;
  isRunning: boolean;
  profileKey: string;
  coverUrl: string | null;
}

export interface SettingLevelOption {
  value: string;
  label: string;
}

export interface SettingChange {
  key: string;
  section: string | null;
  displayName: string;
  currentValue: string;
  recommendedValue: string;
  currentLabel: string;
  recommendedLabel: string;
  availableLevels: SettingLevelOption[];
  gpuGainPct: number;
  cpuGainPct: number;
  vramDeltaMb: number;
  visualLossPct: number;
  efficiencyScore: number;
  reason: string;
  category: string;
}

export interface OptimizationPlan {
  gameId: string;
  gameName: string;
  targetMode: "competitive" | "balanced" | "visual" | "silent" | string;
  targetFps: number;
  estimatedFpsGainPct: number;
  estimatedVramSavedMb: number;
  estimatedVisualRetentionPct: number;
  predictedBottleneck: string;
  upscalerRecommendation: string;
  frameCapRecommendation: string;
  changes: SettingChange[];
  canAutoApply: boolean;
  configPath: string | null;
  safetyNote: string;
  summaryTr: string;
}

export interface DiffLine {
  lineNo: number;
  kind: "context" | "removed" | "added" | string;
  text: string;
}

export interface ConfigDiffPreview {
  configPath: string;
  format: string;
  changedCount: number;
  lines: DiffLine[];
}

export interface LudusaviSyncStatus {
  synced: boolean;
  gamesIndexed: number;
  updatedAt: string | null;
  message: string;
}

export interface SnapshotRecord {
  id: string;
  gameId: string;
  gameName: string;
  originalPath: string;
  backupPath: string;
  sha256: string;
  targetMode: string;
  createdAt: string;
  changesCount: number;
  isOriginalBaseline?: boolean;
}

export interface ApplyResult {
  success: boolean;
  snapshot: SnapshotRecord | null;
  appliedCount: number;
  message: string;
}

export interface PresentMonStatus {
  available: boolean;
  running: boolean;
  binaryPath: string | null;
  targetProcess: string | null;
  statusMessage: string;
}

export interface LiveTelemetryPoint {
  timestampMs: number;
  cpuUsagePct: number;
  peakCorePct: number;
  gpuUsagePct: number | null;
  gpuTempC: number | null;
  gpuClockMhz: number | null;
  gpuPowerW: number | null;
  vramUsedMb: number;
  vramBudgetMb: number;
  vramPressurePct: number;
  ramUsedGb: number;
  ramTotalGb: number;
  activeGame: string | null;
  activeGamePid: number | null;
  activeGameCpuPct: number;
  activeGameRamMb: number;
  fps: number | null;
  onePctLowFps: number | null;
  zeroOnePctLowFps: number | null;
  stutterScorePct: number | null;
  framePacingGrade: string | null;
  frametimeMs: number | null;
  gpuBusyMs: number | null;
  cpuWaitMs: number | null;
}

export interface BottleneckAnalysis {
  primaryBottleneck: string;
  confidencePct: number;
  severity: "low" | "medium" | "high" | string;
  diagnosisTr: string;
  recommendedActions: string[];
  avgCpuPct: number;
  avgPeakCorePct: number;
  avgGpuPct: number | null;
  maxGpuTempC: number | null;
  maxVramPressurePct: number;
  avgFps: number | null;
  onePctLowFps: number | null;
  avgFrametimeMs: number | null;
  avgGpuBusyMs: number | null;
}

export interface TelemetrySession {
  id: string;
  gameName: string;
  label: string;
  startedAt: string;
  durationSecs: number;
  sampleCount: number;
  analysis: BottleneckAnalysis;
}

export interface AiProviderConfig {
  provider: "offline" | "gemini" | "openai" | "ollama" | string;
  apiKey: string;
  model: string;
  endpoint: string;
}

export interface AiChatMessage {
  role: "user" | "assistant";
  content: string;
}

export interface AiMemoryNote {
  id: string;
  category: string;
  fact: string;
  createdAt: string;
}

export interface AiCustomSettingPatch {
  key: string;
  section: string | null;
  value: string;
  displayName: string;
  reason: string;
}

export interface AiProposedAction {
  actionType:
    | "apply_game_mode"
    | "apply_custom_config_patch"
    | "open_game"
    | "restore_original"
    | "set_power_plan"
    | "run_silicon_bench"
    | "open_shader_cleaner"
    | "open_hogs"
    | "start_live_monitor"
    | string;
  label: string;
  description: string;
  gameId: string | null;
  targetMode: string | null;
  customSettings?: AiCustomSettingPatch[];
}

export interface AiReasoningStep {
  tool: string;
  finding: string;
}

export interface AiAdviceResponse {
  providerUsed: string;
  headline: string;
  explanation: string;
  bulletPoints: string[];
  suggestedTweaks: string[];
  reasoningSteps?: AiReasoningStep[];
  proposedActions?: AiProposedAction[];
  followUps?: string[];
  contextTags?: string[];
  isNeuralLlm?: boolean;
  learnedMemory?: string | null;
  toolRounds?: number;
}

export interface UeEngineTweak {
  key: string;
  section: string;
  value: string;
  title: string;
  description: string;
  enabled: boolean;
  alreadyPresent: boolean;
}

export interface UeTunerPlan {
  supported: boolean;
  engineIniPath: string | null;
  recommendedPoolMb: number;
  vramBudgetMb: number;
  tweaks: UeEngineTweak[];
}

export interface ShaderCacheEntry {
  id: string;
  vendor: string;
  label: string;
  path: string;
  fileCount: number;
  sizeMb: number;
  healthNote: string;
}

export interface ShaderCachePurgeResult {
  removedFiles: number;
  skippedLocked: number;
  freedMb: number;
  message: string;
}

export interface ImportedShareProfile {
  gameName: string;
  profileKey: string;
  targetMode: string;
  gpuHint: string;
  settings: Record<string, string>;
}

export interface LowLevelDiagnostics {
  timerCurrentMs: number | null;
  timerBestMs: number | null;
  timerStatus: string;
  mpoDisabled: boolean;
  cpuTopologyHint: string;
}

export interface SiliconBenchmarkResult {
  singleCoreScore: number;
  multiCoreScore: number;
  gpuShaderScore: number;
  combinedSiliconScore: number;
  singleCoreMops: number;
  multiCoreMops: number;
  threadsUsed: number;
  verdict: string;
  measuredAt: string;
}

export interface MlLearningEvent {
  timestamp: string;
  source: string;
  summary: string;
  gpuWeightAfter: number;
  cpuWeightAfter: number;
  vramWeightAfter: number;
}

export interface MlPersonalModel {
  gpuShaderWeight: number;
  cpuDrawcallWeight: number;
  vramSensitivity: number;
  thermalSensitivity: number;
  sessionsTrained: number;
  confidencePct: number;
  distilledExamplesCount: number;
  lastTrainedAt: string | null;
  recentEvents: MlLearningEvent[];
  insightSummary: string;
}

export interface BiosMenuStep {
  title: string;
  menuPath: string;
  targetValue: string;
  benefit: string;
}

export interface BiosGuideReport {
  boardVendor: string;
  boardModel: string;
  biosVendor: string;
  biosVersion: string;
  biosReleaseDate: string;
  biosAgeMonths: number | null;
  biosAgeWarning: string | null;
  enterBiosKey: string;
  brandFamily: string;
  steps: BiosMenuStep[];
}

export interface PingTargetResult {
  id: string;
  label: string;
  host: string;
  avgMs: number | null;
  minMs: number | null;
  maxMs: number | null;
  jitterMs: number | null;
  packetLossPct: number;
  status: "excellent" | "good" | "warn" | "bad" | string;
}

export interface NetworkDiagReport {
  connectionType: string;
  adapterName: string;
  gatewayIp: string | null;
  diagnosisTitle: string;
  diagnosisDetail: string;
  recommendation: string;
  verdict: "excellent" | "wifi_issue" | "isp_issue" | "offline" | string;
  targets: PingTargetResult[];
}

export interface WinBoostTweak {
  id: string;
  title: string;
  category: string;
  summary: string;
  whatChanges: string;
  currentValue: string;
  optimalValue: string;
  isApplied: boolean;
  safetyBadge: string;
}

export interface BoostTimelineEntry {
  id: string;
  tweakId: string;
  title: string;
  previousValue: string;
  newValue: string;
  appliedAt: string;
}

export interface WinBoostOverview {
  tweaks: WinBoostTweak[];
  timeline: BoostTimelineEntry[];
  securityGuarantee: string;
}

export interface StartupAppEntry {
  name: string;
  command: string;
  enabled: boolean;
  impactHint: string;
}

export interface TempCleanupTarget {
  id: string;
  label: string;
  path: string;
  fileCount: number;
  sizeMb: number;
}

export interface UpdateCheckResult {
  currentVersion: string;
  latestVersion: string | null;
  updateAvailable: boolean;
  releaseTitle: string | null;
  releaseNotes: string | null;
  downloadUrl: string | null;
  releasePageUrl: string | null;
  checkedRepo: string;
  statusMessage: string;
}

export interface BulkOperationResult {
  totalEligible: number;
  succeeded: number;
  skipped: number;
  message: string;
}

export interface AppPreferences {
  gameSleepMode: boolean;
  minimizeToTray: boolean;
  language: "tr" | "en" | string;
  hudPosition: "top-left" | "top-right" | "bottom-left" | "bottom-right" | string;
  hudOpacity: number;
  githubRepo: string;
  autoCheckUpdates: boolean;
  customScanDirs: string[];
  simpleMode?: boolean;
  onboardingCompleted?: boolean;
  autoGameBoost?: boolean;
}

export type ActiveTab = "games" | "ai" | "performance" | "system" | "settings";
