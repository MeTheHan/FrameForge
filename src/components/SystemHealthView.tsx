import React, { useEffect, useState } from "react";
import {
  AlertTriangle,
  Brain,
  CheckCircle2,
  Clock,
  Cpu,
  Download,
  ExternalLink,
  Flame,
  Gauge,
  HardDrive,
  MemoryStick,
  Monitor,
  Play,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Trash2,
  Zap,
} from "lucide-react";
import type {
  BackgroundHog,
  DlssScanEntry,
  HardwareProfile,
  LowLevelDiagnostics,
  MlPersonalModel,
  ShaderCacheEntry,
  SiliconBenchmarkResult,
  SystemAuditReport,
} from "../types";
import { api } from "../lib/api";
import { runWebglGpuBenchmark } from "../lib/webglBench";
import { WinBoostAndStartupPanel, NetworkAndBiosPanel } from "./BoostNetworkBiosPanels";
import { t, type Lang } from "../lib/i18n";

interface SystemHealthViewProps {
  hw: HardwareProfile | null;
  audit: SystemAuditReport | null;
  lang: Lang;
  forcedSubTab?: "overview" | "boost" | "netbios" | "silicon" | "shader" | "tools" | null;
  onClearForcedSubTab?: () => void;
  onRefreshAll: () => void;
  onNotify: (kind: "success" | "error" | "info", title: string, detail?: string) => void;
}

export const SystemHealthView: React.FC<SystemHealthViewProps> = ({
  hw,
  audit,
  lang,
  forcedSubTab,
  onClearForcedSubTab,
  onRefreshAll,
  onNotify,
}) => {
  const [subTab, setSubTab] = useState<
    "overview" | "boost" | "netbios" | "silicon" | "shader" | "tools"
  >("overview");

  useEffect(() => {
    if (forcedSubTab) {
      setSubTab(forcedSubTab);
      onClearForcedSubTab?.();
    }
  }, [forcedSubTab, onClearForcedSubTab]);
  const [caches, setCaches] = useState<ShaderCacheEntry[] | null>(null);
  const [scanningCaches, setScanningCaches] = useState(false);
  const [purgingId, setPurgingId] = useState<string | null>(null);

  const [hogs, setHogs] = useState<BackgroundHog[] | null>(null);
  const [scanningHogs, setScanningHogs] = useState(false);
  const [dlssEntries, setDlssEntries] = useState<DlssScanEntry[] | null>(null);
  const [scanningDlss, setScanningDlss] = useState(false);

  // v7.0 Silicon Benchmark & Low-Level Diagnostics + v10.0 Self-Learning ML Model
  const [benchResult, setBenchResult] = useState<SiliconBenchmarkResult | null>(null);
  const [gpuBenchFps, setGpuBenchFps] = useState<number | null>(null);
  const [benchStage, setBenchStage] = useState<"idle" | "gpu" | "cpu">("idle");
  const [lowDiag, setLowDiag] = useState<LowLevelDiagnostics | null>(null);
  const [loadingDiag, setLoadingDiag] = useState(false);
  const [mlModel, setMlModel] = useState<MlPersonalModel | null>(null);
  const [mlBusy, setMlBusy] = useState(false);

  useEffect(() => {
    api.getCachedSiliconBenchmark().then(setBenchResult).catch(() => {});
    api.getLowLevelDiagnostics().then(setLowDiag).catch(() => {});
    api.getMlModel().then(setMlModel).catch(() => {});
  }, []);

  const handleRetrainMl = async () => {
    setMlBusy(true);
    try {
      const updated = await api.retrainMlModel();
      setMlModel(updated);
      onNotify(
        "success",
        lang === "en" ? "Personal ML Model Retrained" : "Kişisel ML Modeli Yeniden Eğitildi",
        updated.insightSummary
      );
    } finally {
      setMlBusy(false);
    }
  };

  const handleResetMl = async () => {
    setMlBusy(true);
    try {
      const fresh = await api.resetMlModel();
      setMlModel(fresh);
      onNotify("info", lang === "en" ? "ML Weights Reset" : "ML Ağırlıkları Sıfırlandı");
    } finally {
      setMlBusy(false);
    }
  };

  const handleExportCommunityBundle = async () => {
    try {
      const jsonStr = await api.exportCommunityMlBundle();
      const blob = new Blob([jsonStr], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `frameforge-community-ml-${Date.now()}.json`;
      a.click();
      URL.revokeObjectURL(url);
      onNotify(
        "success",
        lang === "en" ? "Anonymized ML Bundle Exported" : "Anonim Topluluk Veri Paketi İndirildi",
        lang === "en"
          ? "Zero personal info — ready for community Pareto & FrameForge-1.5B training."
          : "Kişisel veri içermez — Topluluk Zekası ve FrameForge-1.5B eğitimi için hazır."
      );
    } catch (e) {
      onNotify("error", "Export Hatası", String(e));
    }
  };

  const handleRefreshDiag = async () => {
    setLoadingDiag(true);
    try {
      setLowDiag(await api.getLowLevelDiagnostics());
    } finally {
      setLoadingDiag(false);
    }
  };

  const handleRunSiliconBench = async () => {
    setBenchStage("gpu");
    try {
      const gpuOut = await runWebglGpuBenchmark(2000);
      setGpuBenchFps(gpuOut.measuredFps);
      setBenchStage("cpu");
      const res = await api.runSiliconBenchmark(gpuOut.gpuScore);
      setBenchResult(res);
      api.getMlModel().then(setMlModel).catch(() => {});
      onNotify(
        "success",
        lang === "en"
          ? `Silicon Calibrated (${res.combinedSiliconScore}/100)`
          : `Silikon Kalibre Edildi (${res.combinedSiliconScore}/100)`,
        lang === "en"
          ? "Pareto optimizer now uses your measured GPU & CPU speed."
          : "Pareto motoru artık ölçülen gerçek CPU/GPU hızınla öneri üretiyor."
      );
    } catch (e) {
      onNotify("error", lang === "en" ? "Benchmark Error" : "Benchmark Hatası", String(e));
    } finally {
      setBenchStage("idle");
    }
  };

  const handlePowerPlan = async (plan: "balanced" | "high_performance") => {
    try {
      const msg = await api.setWindowsPowerPlan(plan);
      onNotify("success", lang === "en" ? "Power Plan Updated" : "Güç Planı Güncellendi", msg);
      onRefreshAll();
    } catch (e) {
      onNotify("error", lang === "en" ? "Power Plan Error" : "Güç Planı Değiştirilemedi", String(e));
    }
  };

  const handleScanCaches = async () => {
    setScanningCaches(true);
    try {
      const res = await api.scanShaderCaches();
      setCaches(res);
    } finally {
      setScanningCaches(false);
    }
  };

  const handlePurgeCache = async (id: string) => {
    setPurgingId(id);
    try {
      const res = await api.purgeShaderCache(id);
      onNotify("success", lang === "en" ? "Shader Cache Purged" : "Shader Cache Temizlendi", res.message);
      const refreshed = await api.scanShaderCaches();
      setCaches(refreshed);
    } finally {
      setPurgingId(null);
    }
  };

  const handleScanHogs = async () => {
    setScanningHogs(true);
    try {
      setHogs(await api.scanBackgroundHogs());
    } finally {
      setScanningHogs(false);
    }
  };

  const handleScanDlss = async () => {
    setScanningDlss(true);
    try {
      setDlssEntries(await api.scanDlssDlls());
    } finally {
      setScanningDlss(false);
    }
  };

  const gpu = hw?.primaryGpu;
  const disp = hw?.displays.find((d) => d.isPrimary) ?? hw?.displays[0];
  const issues = audit?.checks.filter((c) => c.status !== "pass") ?? [];
  const passed = audit?.checks.filter((c) => c.status === "pass") ?? [];

  return (
    <div className="space-y-6 pb-8 max-w-[1100px] mx-auto">
      {/* Header + Clean Sub-Tabs */}
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight text-[#f1f3f5]">
            {t(lang, "sysTitle")}
          </h1>
          <p className="text-sm text-zinc-400 mt-1">
            {hw ? `${hw.overallGamingTier} · ${hw.os.powerPlan}` : t(lang, "loadingHw")}
          </p>
        </div>

        <div className="inline-flex flex-wrap p-1 rounded-xl bg-[#181b22] border border-white/[0.06]">
          {[
            { id: "overview", label: t(lang, "tabOverview") },
            { id: "boost", label: lang === "en" ? "Windows Boost & Startup" : "Windows Boost & Başlangıç" },
            { id: "netbios", label: lang === "en" ? "Ping / Net & BIOS" : "Ping / Ağ & BIOS" },
            { id: "silicon", label: t(lang, "tabSilicon") },
            { id: "shader", label: t(lang, "tabShader") },
            { id: "tools", label: t(lang, "tabTools") },
          ].map((tab) => (
            <button
              key={tab.id}
              onClick={() =>
                setSubTab(
                  tab.id as "overview" | "boost" | "netbios" | "silicon" | "shader" | "tools"
                )
              }
              className={`px-3.5 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer ${
                subTab === tab.id
                  ? "bg-[#262b36] text-white"
                  : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
      </div>

      {/* SUBTAB 1: OVERVIEW & HARDWARE */}
      {subTab === "overview" && (
        <div className="space-y-5">
          {hw && (
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5">
              <div className="ff-card p-4 space-y-1.5">
                <div className="flex items-center gap-2 text-xs text-zinc-400">
                  <Gauge className="w-4 h-4 text-sky-400" /> {t(lang, "gpuLabel")}
                </div>
                <p className="text-sm font-semibold text-white truncate">
                  {gpu?.name ?? t(lang, "notDetected")}
                </p>
                <p className="text-xs text-zinc-400 tnum">
                  {gpu ? `${(gpu.vramTotalMb / 1024).toFixed(1)} GB VRAM` : "—"}
                  {gpu?.temperatureC !== null && gpu?.temperatureC !== undefined
                    ? ` · ${gpu.temperatureC}°C`
                    : ""}
                </p>
              </div>

              <div className="ff-card p-4 space-y-1.5">
                <div className="flex items-center gap-2 text-xs text-zinc-400">
                  <Cpu className="w-4 h-4 text-sky-400" /> {t(lang, "cpuLabel")}
                </div>
                <p className="text-sm font-semibold text-white truncate">
                  {hw.cpu.name}
                </p>
                <p className="text-xs text-zinc-400 tnum">
                  {hw.cpu.physicalCores} / {hw.cpu.logicalCores} {t(lang, "coresThreads")}
                </p>
              </div>

              <div className="ff-card p-4 space-y-1.5">
                <div className="flex items-center gap-2 text-xs text-zinc-400">
                  <MemoryStick className="w-4 h-4 text-sky-400" /> {t(lang, "ramLabel")}
                </div>
                <p className="text-sm font-semibold text-white tnum">
                  {hw.ram.totalGb.toFixed(0)} GB{" "}
                  {hw.ram.speedMhz ? `· ${hw.ram.speedMhz} MHz` : ""}
                </p>
                <p className="text-xs text-zinc-400 truncate">
                  {hw.ram.channelMode}
                </p>
              </div>

              <div className="ff-card p-4 space-y-1.5">
                <div className="flex items-center gap-2 text-xs text-zinc-400">
                  <Monitor className="w-4 h-4 text-sky-400" /> {t(lang, "displayLabel")}
                </div>
                <p className="text-sm font-semibold text-white tnum">
                  {disp ? `${disp.width} × ${disp.height}` : "—"}
                </p>
                <p className="text-xs text-zinc-400 tnum">
                  {disp ? `${disp.currentHz} Hz (Max ${disp.maxHz} Hz)` : "—"}
                </p>
              </div>
            </div>
          )}

          {audit && (
            <div className="ff-card p-5 flex flex-wrap items-center justify-between gap-4">
              <div className="flex items-center gap-4">
                <div className="w-14 h-14 rounded-2xl bg-[#12141a] border border-white/[0.08] flex items-center justify-center">
                  <span className="text-xl font-bold tnum text-white">
                    {audit.score}
                  </span>
                </div>
                <div>
                  <h2 className="text-base font-semibold text-white">
                    {issues.length === 0
                      ? t(lang, "sysGreatShape")
                      : `${issues.length} ${t(lang, "sysIssuesFound")}`}
                  </h2>
                  <p className="text-xs text-zinc-400 mt-0.5">
                    {t(lang, "readinessScore")}: {audit.score}/100 · {passed.length}{" "}
                    {t(lang, "checksIdeal")}
                  </p>
                </div>
              </div>

              <div className="flex items-center gap-2">
                <button
                  onClick={() => handlePowerPlan("high_performance")}
                  className="ff-btn-primary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                >
                  <Zap className="w-3.5 h-3.5" />
                  {t(lang, "highPerfPlan")}
                </button>
                <button
                  onClick={() => handlePowerPlan("balanced")}
                  className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs cursor-pointer"
                >
                  {t(lang, "balancedPlan")}
                </button>
              </div>
            </div>
          )}

          {issues.length > 0 && (
            <div className="space-y-2.5">
              <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400 px-1">
                {t(lang, "recommendationsTitle")}
              </h3>
              {issues.map((c) => (
                <div
                  key={c.id}
                  className="ff-card p-4 flex flex-wrap items-start justify-between gap-4 border-amber-500/25"
                >
                  <div className="flex items-start gap-3 flex-1 min-w-[260px]">
                    <AlertTriangle
                      className={`w-5 h-5 mt-0.5 shrink-0 ${
                        c.status === "critical" ? "text-rose-400" : "text-amber-400"
                      }`}
                    />
                    <div className="space-y-1">
                      <p className="text-sm font-medium text-white">{c.title}</p>
                      <p className="text-xs text-zinc-400 leading-relaxed">{c.summary}</p>
                      <p className="text-xs text-sky-300">{c.recommendation}</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-3 shrink-0">
                    <span className="text-xs font-mono text-zinc-300 bg-[#12141a] px-3 py-1.5 rounded-lg">
                      {c.currentValue} → {c.optimalValue}
                    </span>
                    {c.canOpenSettings && (
                      <button
                        onClick={() => api.openWindowsUri(c.canOpenSettings!)}
                        className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs flex items-center gap-1.5 cursor-pointer"
                      >
                        <ExternalLink className="w-3.5 h-3.5" />
                        {t(lang, "openSettingBtn")}
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}

          {passed.length > 0 && (
            <div className="ff-card overflow-hidden">
              <div className="px-5 py-3.5 border-b border-white/[0.06]">
                <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
                  {t(lang, "healthyChecksTitle")} ({passed.length})
                </h3>
              </div>
              <div className="divide-y divide-white/[0.05]">
                {passed.map((c) => (
                  <div
                    key={c.id}
                    className="px-5 py-3 flex items-center justify-between gap-4 text-sm"
                  >
                    <div className="flex items-center gap-3 min-w-0">
                      <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
                      <span className="text-zinc-200 truncate">{c.title}</span>
                    </div>
                    <span className="text-xs text-zinc-400 shrink-0">
                      {c.currentValue}
                    </span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {/* SUBTAB: WINDOWS BOOST & STARTUP */}
      {subTab === "boost" && (
        <WinBoostAndStartupPanel lang={lang} onNotify={onNotify} />
      )}

      {/* SUBTAB: NETWORK PING & BIOS GUIDE */}
      {subTab === "netbios" && (
        <NetworkAndBiosPanel lang={lang} onNotify={onNotify} />
      )}

      {/* SUBTAB 2: v7.0 SILICON BENCHMARK & LOW-LEVEL ZERO-DRIVER DIAGNOSTICS */}
      {subTab === "silicon" && (
        <div className="space-y-5">
          {/* 5-Second Real Silicon Calibration */}
          <div className="ff-card p-6 space-y-5">
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div className="max-w-2xl">
                <h2 className="text-base font-semibold text-white flex items-center gap-2">
                  <Flame className="w-4 h-4 text-sky-400" />
                  {t(lang, "siliconTitle")}
                </h2>
                <p className="text-xs text-zinc-400 mt-1 leading-relaxed">
                  {t(lang, "siliconSubtitle")}
                </p>
              </div>
              <button
                onClick={handleRunSiliconBench}
                disabled={benchStage !== "idle"}
                className="ff-btn-primary px-4 py-2.5 rounded-xl text-xs flex items-center gap-2 cursor-pointer disabled:opacity-50"
              >
                <Play className="w-3.5 h-3.5" />
                {benchStage === "idle"
                  ? t(lang, "runBenchBtn")
                  : benchStage === "gpu"
                  ? "GPU Shader..."
                  : "Rust CPU IPC..."}
              </button>
            </div>

            {benchStage !== "idle" && (
              <div className="p-4 rounded-xl bg-[#14171f] border border-sky-400/25 flex items-center gap-3 text-xs text-sky-300">
                <RefreshCw className="w-4 h-4 animate-spin shrink-0" />
                <span>
                  {benchStage === "gpu"
                    ? t(lang, "benchPhaseGpu")
                    : t(lang, "benchPhaseCpu")}
                </span>
              </div>
            )}

            {benchResult ? (
              <div className="space-y-4">
                <div className="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
                  <div className="ff-card-subtle p-4">
                    <p className="text-xs text-zinc-400">{t(lang, "singleCoreScore")}</p>
                    <p className="text-2xl font-semibold font-mono tnum text-white mt-1">
                      {benchResult.singleCoreScore}
                      <span className="text-xs font-normal text-zinc-500 ml-1">/100</span>
                    </p>
                    <p className="text-xs text-zinc-500 mt-1 font-mono tnum">
                      {benchResult.singleCoreMops.toFixed(1)} MOPS
                    </p>
                  </div>

                  <div className="ff-card-subtle p-4">
                    <p className="text-xs text-zinc-400">{t(lang, "multiCoreScore")}</p>
                    <p className="text-2xl font-semibold font-mono tnum text-white mt-1">
                      {benchResult.multiCoreScore}
                      <span className="text-xs font-normal text-zinc-500 ml-1">/100</span>
                    </p>
                    <p className="text-xs text-zinc-500 mt-1 font-mono tnum">
                      {benchResult.multiCoreMops.toFixed(1)} MOPS · {benchResult.threadsUsed}T
                    </p>
                  </div>

                  <div className="ff-card-subtle p-4">
                    <p className="text-xs text-zinc-400">{t(lang, "gpuShaderScore")}</p>
                    <p className="text-2xl font-semibold font-mono tnum text-sky-400 mt-1">
                      {benchResult.gpuShaderScore}
                      <span className="text-xs font-normal text-zinc-500 ml-1">/100</span>
                    </p>
                    <p className="text-xs text-zinc-500 mt-1 font-mono tnum">
                      {gpuBenchFps ? `${gpuBenchFps} FPS (WebGL2)` : "WebGL2 Raymarch"}
                    </p>
                  </div>

                  <div className="ff-card-subtle p-4 border-sky-400/25">
                    <p className="text-xs text-zinc-400">{t(lang, "combinedSilicon")}</p>
                    <p className="text-2xl font-semibold font-mono tnum text-emerald-400 mt-1">
                      {benchResult.combinedSiliconScore}
                      <span className="text-xs font-normal text-zinc-500 ml-1">/100</span>
                    </p>
                    <p className="text-xs text-zinc-500 mt-1 truncate">
                      {new Date(benchResult.measuredAt).toLocaleDateString()}
                    </p>
                  </div>
                </div>

                <div className="p-3.5 rounded-xl bg-emerald-500/10 border border-emerald-400/25 flex flex-wrap items-center justify-between gap-3">
                  <div className="flex items-center gap-2 text-xs text-emerald-300 font-medium">
                    <ShieldCheck className="w-4 h-4 shrink-0" />
                    <span>{t(lang, "calibratedBadge")}</span>
                  </div>
                  <span className="text-xs text-zinc-300">{benchResult.verdict}</span>
                </div>
              </div>
            ) : (
              <div className="py-10 px-6 text-center text-sm text-zinc-400 border border-dashed border-white/[0.08] rounded-xl">
                {t(lang, "noBenchYet")}
              </div>
            )}
          </div>

          {/* v10.0 Self-Learning Closed-Loop Personal ML Engine */}
          {mlModel && (
            <div className="ff-card p-6 space-y-5 border-sky-400/20">
              <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="max-w-2xl">
                  <h2 className="text-base font-semibold text-white flex items-center gap-2">
                    <Brain className="w-4 h-4 text-sky-400" />
                    {lang === "en"
                      ? "Self-Learning Closed-Loop ML Engine (v10.0)"
                      : "Kendi Kendini Eğiten Kapalı-Döngü ML Motoru (v10.0)"}
                  </h2>
                  <p className="text-xs text-zinc-400 mt-1 leading-relaxed">
                    {lang === "en"
                      ? "Automatically adapts GPU, CPU, VRAM & thermal Pareto weights from every recorded session & Silicon Benchmark on your PC (100% local online gradient learning)."
                      : "Her oyun oturumu ve Silikon testinden sonra bilgisayarının gerçek tepkisine göre GPU, CPU, VRAM ve termal Pareto ağırlıklarını kendi kendine öğrenir (%100 yerel makine öğrenmesi)."}
                  </p>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                  <button
                    onClick={handleRetrainMl}
                    disabled={mlBusy}
                    className="ff-btn-secondary px-3 py-1.5 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
                  >
                    <RefreshCw className={`w-3.5 h-3.5 text-sky-400 ${mlBusy ? "animate-spin" : ""}`} />
                    {lang === "en" ? "Retrain" : "Yeniden Eğit"}
                  </button>
                  <button
                    onClick={handleExportCommunityBundle}
                    className="ff-btn-secondary px-3 py-1.5 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                  >
                    <Download className="w-3.5 h-3.5 text-emerald-400" />
                    {lang === "en" ? "Export Anon ML Bundle" : "Anonim Veri Dışa Aktar"}
                  </button>
                  <button
                    onClick={handleResetMl}
                    disabled={mlBusy}
                    className="ff-btn-secondary p-1.5 rounded-xl text-xs text-zinc-400 hover:text-white cursor-pointer"
                    title={lang === "en" ? "Reset ML weights to 1.00x" : "Ağırlıkları 1.00× sıfırla"}
                  >
                    <RotateCcw className="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
                {[
                  {
                    label: lang === "en" ? "GPU Shader Weight" : "GPU Shader Ağırlığı",
                    val: mlModel.gpuShaderWeight,
                  },
                  {
                    label: lang === "en" ? "CPU Draw-Call Weight" : "CPU Çekirdek Ağırlığı",
                    val: mlModel.cpuDrawcallWeight,
                  },
                  {
                    label: lang === "en" ? "VRAM Sensitivity" : "VRAM Baskı Çarpanı",
                    val: mlModel.vramSensitivity,
                  },
                  {
                    label: lang === "en" ? "Thermal Sensitivity" : "Termal Duyarlılık",
                    val: mlModel.thermalSensitivity,
                  },
                ].map((item) => {
                  const pct = Math.min(100, Math.max(10, ((item.val - 0.65) / 0.85) * 100));
                  return (
                    <div key={item.label} className="ff-card-subtle p-3.5 space-y-2">
                      <div className="flex items-center justify-between text-xs">
                        <span className="text-zinc-400 truncate">{item.label}</span>
                        <span className="font-mono tnum font-semibold text-white">
                          {item.val.toFixed(2)}×
                        </span>
                      </div>
                      <div className="h-1.5 w-full rounded-full bg-white/[0.06] overflow-hidden">
                        <div
                          className="h-full rounded-full bg-sky-400 transition-all"
                          style={{ width: `${pct}%` }}
                        />
                      </div>
                    </div>
                  );
                })}
              </div>

              <div className="p-3.5 rounded-xl bg-[#13161e] border border-white/[0.06] flex flex-wrap items-center justify-between gap-3 text-xs">
                <span className="text-zinc-200">{mlModel.insightSummary}</span>
                <div className="flex items-center gap-3 font-mono tnum text-zinc-400 shrink-0">
                  <span>
                    {lang === "en" ? "Sessions" : "Oturum"}: {mlModel.sessionsTrained}
                  </span>
                  <span>
                    {lang === "en" ? "Confidence" : "Güven"}: {mlModel.confidencePct}%
                  </span>
                  <span className="text-emerald-300">
                    {lang === "en" ? "LoRA Samples" : "Damıtılan Örnek"}: {mlModel.distilledExamplesCount}
                  </span>
                </div>
              </div>
            </div>
          )}

          {/* Low-Level Kernel-Free Windows Diagnostics */}
          <div className="ff-card p-6 space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <h2 className="text-base font-semibold text-white flex items-center gap-2">
                  <Clock className="w-4 h-4 text-sky-400" />
                  {t(lang, "lowLevelTitle")}
                </h2>
                <p className="text-xs text-zinc-400 mt-1">
                  {t(lang, "lowLevelSubtitle")}
                </p>
              </div>
              <button
                onClick={handleRefreshDiag}
                disabled={loadingDiag}
                className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
              >
                <RefreshCw className={`w-3.5 h-3.5 ${loadingDiag ? "animate-spin" : ""}`} />
                {t(lang, "refreshDiag")}
              </button>
            </div>

            {lowDiag && (
              <div className="grid grid-cols-1 md:grid-cols-3 gap-3.5">
                <div className="ff-card-subtle p-4 space-y-1">
                  <p className="text-xs text-zinc-400">{t(lang, "timerResLabel")}</p>
                  <p className="text-lg font-semibold font-mono tnum text-white">
                    {lowDiag.timerCurrentMs !== null
                      ? `${lowDiag.timerCurrentMs.toFixed(3)} ms`
                      : "—"}
                  </p>
                  <p className="text-xs text-zinc-400">
                    {lowDiag.timerBestMs !== null
                      ? `${t(lang, "timerBestLabel")}: ${lowDiag.timerBestMs.toFixed(3)} ms`
                      : lowDiag.timerStatus}
                  </p>
                </div>

                <div className="ff-card-subtle p-4 space-y-1">
                  <p className="text-xs text-zinc-400">{t(lang, "mpoLabel")}</p>
                  <p className="text-sm font-semibold text-white mt-1">
                    {lowDiag.mpoDisabled
                      ? t(lang, "mpoDisabledText")
                      : t(lang, "mpoActiveText")}
                  </p>
                  <p className="text-xs text-zinc-500">HKLM\\SOFTWARE\\Microsoft\\Windows\\Dwm</p>
                </div>

                <div className="ff-card-subtle p-4 space-y-1">
                  <p className="text-xs text-zinc-400">{t(lang, "cpuArchLabel")}</p>
                  <p className="text-xs text-zinc-200 leading-relaxed mt-1">
                    {lowDiag.cpuTopologyHint}
                  </p>
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      {/* SUBTAB 3: SHADER CACHE CLEANER */}
      {subTab === "shader" && (
        <div className="ff-card p-6 space-y-5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="text-base font-semibold text-white flex items-center gap-2">
                <HardDrive className="w-4 h-4 text-sky-400" />
                {t(lang, "shaderTitle")}
              </h2>
              <p className="text-xs text-zinc-400 mt-1">
                {t(lang, "shaderSubtitle")}
              </p>
            </div>
            <div className="flex items-center gap-2">
              <button
                onClick={handleScanCaches}
                disabled={scanningCaches}
                className="ff-btn-secondary px-4 py-2 rounded-xl text-xs flex items-center gap-2 cursor-pointer"
              >
                <RefreshCw
                  className={`w-3.5 h-3.5 ${scanningCaches ? "animate-spin" : ""}`}
                />
                {t(lang, "scanCachesBtn")}
              </button>
              {caches && caches.length > 0 && (
                <button
                  onClick={() => handlePurgeCache("all")}
                  disabled={purgingId !== null}
                  className="px-4 py-2 rounded-xl bg-rose-500/15 hover:bg-rose-500/25 text-rose-300 border border-rose-500/30 text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  {t(lang, "purgeAllBtn")}
                </button>
              )}
            </div>
          </div>

          {caches === null ? (
            <div className="py-10 text-center text-sm text-zinc-500 border border-dashed border-white/[0.08] rounded-xl">
              {t(lang, "shaderEmptyHint")}
            </div>
          ) : caches.length === 0 ? (
            <div className="py-8 text-center text-sm text-emerald-400">
              {t(lang, "shaderCleanMsg")}
            </div>
          ) : (
            <div className="divide-y divide-white/[0.06] border border-white/[0.06] rounded-xl overflow-hidden">
              {caches.map((c) => (
                <div
                  key={c.id}
                  className="p-4 bg-[#161920] flex items-center justify-between gap-4"
                >
                  <div>
                    <p className="text-sm font-medium text-white">{c.label}</p>
                    <p className="text-xs text-zinc-400 mt-0.5 tnum">
                      {c.sizeMb.toFixed(1)} MB · {c.fileCount} {t(lang, "filesUnit")}
                    </p>
                  </div>
                  <button
                    onClick={() => handlePurgeCache(c.id)}
                    disabled={purgingId !== null || c.fileCount === 0}
                    className="ff-btn-secondary px-3.5 py-1.5 rounded-lg text-xs cursor-pointer disabled:opacity-40"
                  >
                    {t(lang, "cleanBtn")}
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* SUBTAB 4: BACKGROUND HOGS & DLSS */}
      {subTab === "tools" && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="ff-card p-5 space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <h3 className="text-sm font-semibold text-white">
                  {t(lang, "bgHogsTitle")}
                </h3>
                <p className="text-xs text-zinc-400 mt-0.5">
                  {t(lang, "bgHogsSub")}
                </p>
              </div>
              <button
                onClick={handleScanHogs}
                disabled={scanningHogs}
                className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs cursor-pointer"
              >
                {scanningHogs ? t(lang, "scanning") : t(lang, "scanBtn")}
              </button>
            </div>

            {hogs === null ? (
              <p className="text-xs text-zinc-500 py-8 text-center">
                {t(lang, "bgHogsHint")}
              </p>
            ) : hogs.length === 0 ? (
              <p className="text-xs text-emerald-400 py-8 text-center">
                {t(lang, "bgHogsClean")}
              </p>
            ) : (
              <div className="space-y-2">
                {hogs.map((h) => (
                  <div
                    key={h.pid}
                    className="p-3 rounded-xl bg-[#14171f] border border-white/[0.05] flex items-center justify-between gap-3"
                  >
                    <div className="min-w-0">
                      <p className="text-sm font-medium text-white truncate">{h.name}</p>
                      <p className="text-xs text-zinc-400 truncate">{h.category}</p>
                    </div>
                    <span className="text-xs font-mono tnum text-zinc-300 shrink-0">
                      {h.ramMb} MB · {h.cpuPct}%
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="ff-card p-5 space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <h3 className="text-sm font-semibold text-white">
                  {t(lang, "dlssTitle")}
                </h3>
                <p className="text-xs text-zinc-400 mt-0.5">
                  {t(lang, "dlssSub")}
                </p>
              </div>
              <button
                onClick={handleScanDlss}
                disabled={scanningDlss}
                className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs cursor-pointer"
              >
                {scanningDlss ? t(lang, "scanning") : t(lang, "rescan")}
              </button>
            </div>

            {dlssEntries === null ? (
              <p className="text-xs text-zinc-500 py-8 text-center">
                {t(lang, "dlssHint")}
              </p>
            ) : dlssEntries.length === 0 ? (
              <p className="text-xs text-zinc-400 py-8 text-center">
                {t(lang, "dlssEmpty")}
              </p>
            ) : (
              <div className="space-y-2 max-h-[300px] overflow-y-auto">
                {dlssEntries.map((d, idx) => (
                  <div
                    key={idx}
                    className="p-3 rounded-xl bg-[#14171f] border border-white/[0.05] flex items-center justify-between gap-3"
                  >
                    <div className="min-w-0">
                      <p className="text-sm font-medium text-white truncate">{d.gameName}</p>
                      <p className="text-xs text-zinc-400 font-mono truncate">{d.dllName}</p>
                    </div>
                    <span
                      className={`text-xs font-mono tnum shrink-0 ${
                        d.isOutdated ? "text-amber-300" : "text-emerald-400"
                      }`}
                    >
                      v{d.version}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
