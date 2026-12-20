import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Download,
  Gauge,
  ImageDown,
  Layers,
  Play,
  Save,
  Sparkles,
  Square,
  Timer,
  TrendingUp,
} from "lucide-react";
import {
  ResponsiveContainer,
  AreaChart,
  Area,
  XAxis,
  YAxis,
  Tooltip,
  CartesianGrid,
} from "recharts";
import type {
  BottleneckAnalysis,
  HardwareProfile,
  LiveTelemetryPoint,
  PresentMonStatus,
  TelemetrySession,
} from "../types";
import { api } from "../lib/api";
import { downloadPerformanceCardPng } from "../lib/exportCard";
import {
  evaluateImpactReport,
  evaluateLiveCoach,
  findBestBeforeAfterPair,
  type CoachActionKind,
  type LiveIncidentItem,
} from "../lib/liveCoach";
import { t, type Lang } from "../lib/i18n";

interface TelemetryLabProps {
  hw: HardwareProfile | null;
  lang: Lang;
  samples: LiveTelemetryPoint[];
  isPolling: boolean;
  hudOpen: boolean;
  onToggleHud: () => void;
  onTogglePolling: () => void;
  onStartPolling: () => void;
  onClearSamples: () => void;
  bottleneck: BottleneckAnalysis | null;
  sessions: TelemetrySession[];
  onSessionsUpdated: (sessions: TelemetrySession[]) => void;
  presentMon: PresentMonStatus | null;
  onPresentMonChanged: (st: PresentMonStatus) => void;
  onCoachAction: (action: CoachActionKind, activeGameName: string | null) => void;
  onNotify: (kind: "success" | "error" | "info", title: string, detail?: string) => void;
}

export const TelemetryLab: React.FC<TelemetryLabProps> = ({
  hw,
  lang,
  samples,
  isPolling,
  hudOpen,
  onToggleHud,
  onTogglePolling,
  onStartPolling,
  onClearSamples,
  bottleneck,
  sessions,
  onSessionsUpdated,
  presentMon,
  onPresentMonChanged,
  onCoachAction,
  onNotify,
}) => {
  const [sessionLabel, setSessionLabel] = useState<string>("before");
  const [saving, setSaving] = useState(false);
  const [pmBusy, setPmBusy] = useState(false);
  const [compareA, setCompareA] = useState<string>("");
  const [compareB, setCompareB] = useState<string>("");

  // Guided 15-second auto-capture for effortless Before/After proof!
  const [quickCapture, setQuickCapture] = useState<{
    mode: "before" | "after";
    remaining: number;
    startCount: number;
  } | null>(null);
  const samplesRef = useRef<LiveTelemetryPoint[]>(samples);
  samplesRef.current = samples;

  // Live timestamped incident log (deduplicated per 15s per incident type)
  const [incidents, setIncidents] = useState<LiveIncidentItem[]>([]);
  const lastIncidentTsRef = useRef<Record<string, number>>({});

  // Auto-select the smartest Before vs After pair whenever sessions update
  useEffect(() => {
    if (sessions.length >= 2) {
      const pair = findBestBeforeAfterPair(sessions);
      if (pair) {
        if (!compareA || !sessions.some((s) => s.id === compareA)) {
          setCompareA(pair.before.id);
        }
        if (!compareB || !sessions.some((s) => s.id === compareB)) {
          setCompareB(pair.after.id);
        }
      }
    }
  }, [sessions, compareA, compareB]);

  const latest = samples[samples.length - 1] ?? null;

  // Record concrete timestamped incidents as live telemetry arrives
  useEffect(() => {
    if (!latest || !isPolling) return;
    const now = Date.now();
    const timeStr = new Date(now).toLocaleTimeString(
      lang === "en" ? "en-US" : "tr-TR",
      { hour: "2-digit", minute: "2-digit", second: "2-digit" }
    );

    const pushIncident = (
      key: string,
      severity: "critical" | "warn" | "info",
      message: string
    ) => {
      const prev = lastIncidentTsRef.current[key] ?? 0;
      if (now - prev < 15000) return;
      lastIncidentTsRef.current[key] = now;
      setIncidents((list) => [
        { id: `${key}_${now}`, time: timeStr, severity, message },
        ...list.slice(0, 7),
      ]);
    };

    if (latest.vramPressurePct >= 86) {
      pushIncident(
        "vram",
        "critical",
        lang === "en"
          ? `VRAM hit ${latest.vramPressurePct.toFixed(0)}% (${latest.vramUsedMb}/${latest.vramBudgetMb} MB) → Lower Textures to stop stutter.`
          : `VRAM %${latest.vramPressurePct.toFixed(0)} doluluğa çıktı (${latest.vramUsedMb}/${latest.vramBudgetMb} MB) → Takılmayı durdurmak için Doku kalitesini kıs.`
      );
    }
    if ((latest.gpuTempC ?? 0) >= 82) {
      pushIncident(
        "temp",
        "warn",
        lang === "en"
          ? `GPU reached ${latest.gpuTempC}°C → Thermal throttling risk; use Cool/Silent mode or FPS cap.`
          : `GPU ${latest.gpuTempC}°C'ye yükseldi → Hız kısma (throttling) riski; Sessiz mod veya FPS kilidi önerilir.`
      );
    }
    if (latest.peakCorePct >= 85 && (latest.gpuUsagePct ?? 100) < 82) {
      pushIncident(
        "cpu",
        "warn",
        lang === "en"
          ? `Single CPU core hit ${latest.peakCorePct.toFixed(0)}% while GPU sat at ${(latest.gpuUsagePct ?? 0).toFixed(0)}% → CPU bottleneck detected.`
          : `Tek CPU çekirdeği %${latest.peakCorePct.toFixed(0)}'de tıkandı, GPU %${(latest.gpuUsagePct ?? 0).toFixed(0)} → CPU darboğazı tespit edildi.`
      );
    }
    if ((latest.stutterScorePct ?? 0) >= 3.0) {
      pushIncident(
        "stutter",
        "warn",
        lang === "en"
          ? `Micro-stutter spike: ${latest.stutterScorePct?.toFixed(1)}% choppy frames (Grade ${latest.framePacingGrade ?? "C"}).`
          : `Mikro-takılma sıçraması: Karelerin %${latest.stutterScorePct?.toFixed(1)}'i takıldı (Akıcılık: ${latest.framePacingGrade ?? "C"}).`
      );
    }
  }, [latest, isPolling, lang]);

  // Countdown handler for 15-second guided Before / After capture
  useEffect(() => {
    if (!quickCapture) return;
    if (quickCapture.remaining <= 0) {
      const mode = quickCapture.mode;
      const sliced = samplesRef.current.slice(quickCapture.startCount);
      const toSave = sliced.length >= 3 ? sliced : samplesRef.current.slice(-15);
      setQuickCapture(null);

      if (toSave.length >= 2) {
        const gameName =
          toSave.find((s) => s.activeGame)?.activeGame ??
          (lang === "en" ? "System / Active Game" : "Sistem / Aktif Oyun");
        const label =
          mode === "before" ? t(lang, "beforeOpt") : t(lang, "afterOpt");
        api
          .saveTelemetrySession(gameName, label, toSave.length, toSave)
          .then((updated) => {
            onSessionsUpdated(updated);
            // Automatically point compareA / compareB to the freshly captured pair
            const pair = findBestBeforeAfterPair(updated);
            if (pair) {
              setCompareA(pair.before.id);
              setCompareB(pair.after.id);
            }
            onNotify(
              "success",
              lang === "en"
                ? `${label} Recorded!`
                : `${label} Kaydedildi!`,
              mode === "before"
                ? lang === "en"
                  ? "Now optimize your game and run the 15s After test to see your exact gain."
                  : "Şimdi oyunu optimize et ve 15 sn Sonrası testini alıp aradaki farkı gör."
                : lang === "en"
                ? "Before vs After Impact Report is ready above!"
                : "Önce / Sonra Başarı Karnesi yukarıda hazır!"
            );
          })
          .catch((e) => onNotify("error", "Kayıt Hatası", String(e)));
      }
      return;
    }

    const timer = window.setTimeout(() => {
      setQuickCapture((prev) =>
        prev ? { ...prev, remaining: prev.remaining - 1 } : null
      );
    }, 1000);
    return () => window.clearTimeout(timer);
  }, [quickCapture, lang, onSessionsUpdated, onNotify]);

  const startQuickCapture = (mode: "before" | "after") => {
    if (!isPolling) onStartPolling();
    setQuickCapture({
      mode,
      remaining: 15,
      startCount: samplesRef.current.length,
    });
    onNotify(
      "info",
      mode === "before"
        ? lang === "en"
          ? "Recording 15s Baseline..."
          : "15 Saniyelik Öncesi Testi Başladı"
        : lang === "en"
        ? "Recording 15s Post-Optimization..."
        : "15 Saniyelik Sonrası Testi Başladı",
      lang === "en"
        ? "Keep your game active for 15 seconds — results will save automatically."
        : "15 saniye boyunca oyunda kal, sonuç otomatik kaydedilip karşılaştırılacak."
    );
  };

  const chartData = samples.slice(-45).map((s, idx) => ({
    t: `${idx}s`,
    peakCore: s.peakCorePct,
    gpu: s.gpuUsagePct ?? 0,
    vram: s.vramPressurePct,
  }));

  const coachCards = useMemo(
    () => evaluateLiveCoach(samples, latest, bottleneck, lang),
    [samples, latest, bottleneck, lang]
  );

  const sessA = sessions.find((s) => s.id === compareA) ?? null;
  const sessB = sessions.find((s) => s.id === compareB) ?? null;

  const impactVerdict = useMemo(() => {
    if (!sessA || !sessB || sessA.id === sessB.id) return null;
    return evaluateImpactReport(sessA, sessB, lang);
  }, [sessA, sessB, lang]);

  const handleDownloadPresentMon = async () => {
    setPmBusy(true);
    try {
      const st = await api.downloadPresentMon();
      onPresentMonChanged(st);
      onNotify(
        "success",
        lang === "en" ? "PresentMon ETW Installed" : "PresentMon ETW Kuruldu",
        lang === "en"
          ? "Live FPS, 1% Low, 0.1% Low, and stutter grading are ready."
          : "Canlı FPS, %1 Low, %0.1 Low ve akıcılık notu artık hazır."
      );
    } catch (e) {
      onNotify("error", lang === "en" ? "Download Failed" : "İndirme Hatası", String(e));
    } finally {
      setPmBusy(false);
    }
  };

  const handleTogglePresentMon = async () => {
    setPmBusy(true);
    try {
      if (presentMon?.running) {
        onPresentMonChanged(await api.stopPresentMon());
      } else {
        const st = await api.startPresentMon(null);
        onPresentMonChanged(st);
        if (!isPolling) onStartPolling();
      }
    } catch (e) {
      onNotify("error", lang === "en" ? "PresentMon Error" : "PresentMon Hatası", String(e));
    } finally {
      setPmBusy(false);
    }
  };

  const handleSaveSession = async () => {
    if (samples.length < 3) return;
    setSaving(true);
    try {
      const gameName =
        samples.find((s) => s.activeGame)?.activeGame ??
        (lang === "en" ? "System Test" : "Sistem Testi");
      const labelText =
        sessionLabel === "before" ? t(lang, "beforeOpt") : t(lang, "afterOpt");
      const updated = await api.saveTelemetrySession(
        gameName,
        labelText,
        samples.length,
        samples
      );
      onSessionsUpdated(updated);
      const pair = findBestBeforeAfterPair(updated);
      if (pair) {
        setCompareA(pair.before.id);
        setCompareB(pair.after.id);
      }
      onNotify(
        "success",
        lang === "en" ? "Session Saved" : "Oturum Kaydedildi",
        `${gameName} — ${labelText}`
      );
    } finally {
      setSaving(false);
    }
  };

  const gradeColor = (grade: string | null | undefined) => {
    if (grade === "S" || grade === "A")
      return "bg-emerald-500/15 text-emerald-300 border-emerald-400/30";
    if (grade === "B")
      return "bg-sky-500/15 text-sky-300 border-sky-400/30";
    return "bg-amber-500/15 text-amber-300 border-amber-400/30";
  };

  return (
    <div className="space-y-6 pb-8 max-w-[1100px] mx-auto">
      {/* Clean Header */}
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight text-[#f1f3f5]">
            {t(lang, "perfTitle")}
          </h1>
          <p className="text-sm text-zinc-400 mt-1">
            {lang === "en"
              ? "Active AI coach that diagnoses bottlenecks in real time and proves your Before vs After gains."
              : "Sadece grafik çizmez: ne olduğunu, neden olduğunu, ne yapman gerektiğini ve optimizasyon sonrası kazancını gösterir."}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={onToggleHud}
            className={`px-3.5 py-2.5 rounded-xl text-xs flex items-center gap-2 cursor-pointer transition ${
              hudOpen
                ? "bg-sky-400/15 border border-sky-400/35 text-sky-200 hover:bg-sky-400/25"
                : "ff-btn-secondary"
            }`}
          >
            <Layers className="w-4 h-4 text-sky-400" />
            {hudOpen ? t(lang, "closeHud") : t(lang, "openHud")}
          </button>

          <button
            onClick={onTogglePolling}
            className={`px-4 py-2.5 rounded-xl text-xs font-semibold flex items-center gap-2 cursor-pointer transition ${
              isPolling
                ? "bg-rose-500/15 hover:bg-rose-500/25 border border-rose-500/35 text-rose-200"
                : "ff-btn-primary"
            }`}
          >
            {isPolling ? (
              <>
                <Square className="w-3.5 h-3.5" /> {t(lang, "stopPolling")} ({samples.length}s)
              </>
            ) : (
              <>
                <Play className="w-3.5 h-3.5" /> {t(lang, "startPolling")}
              </>
            )}
          </button>
        </div>
      </div>

      {/* ===================================================================== */}
      {/* 1. BEFORE vs AFTER IMPACT PROOF VERDICT (Did our optimizations work?) */}
      {/* ===================================================================== */}
      {impactVerdict && sessA && sessB ? (
        <div
          className={`ff-card p-5 space-y-4 ${
            impactVerdict.verdictType === "improved"
              ? "border-emerald-400/30 bg-gradient-to-br from-[#16221e] to-[#1a1d24]"
              : impactVerdict.verdictType === "regressed"
              ? "border-amber-400/30 bg-gradient-to-br from-[#231d16] to-[#1a1d24]"
              : "border-white/[0.08]"
          }`}
        >
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div className="flex items-start gap-3 max-w-2xl">
              <div
                className={`w-10 h-10 rounded-xl flex items-center justify-center shrink-0 mt-0.5 ${
                  impactVerdict.verdictType === "improved"
                    ? "bg-emerald-500/15 text-emerald-400 border border-emerald-400/25"
                    : impactVerdict.verdictType === "regressed"
                    ? "bg-amber-500/15 text-amber-400 border border-amber-400/25"
                    : "bg-sky-500/15 text-sky-400 border border-sky-400/25"
                }`}
              >
                <TrendingUp className="w-5 h-5" />
              </div>
              <div className="space-y-1">
                <p className="text-xs font-medium uppercase tracking-wider text-zinc-400">
                  {lang === "en"
                    ? "Before vs After Performance Proof"
                    : "Önce / Sonra Başarı Karnesi"}
                </p>
                <h2 className="text-base font-semibold text-white">
                  {impactVerdict.headline}
                </h2>
                <p className="text-sm text-zinc-300 leading-relaxed">
                  {impactVerdict.story}
                </p>
              </div>
            </div>

            <button
              onClick={() => {
                downloadPerformanceCardPng(sessA, sessB, hw);
                onNotify(
                  "success",
                  lang === "en" ? "PNG Card Downloaded" : "PNG Kart İndirildi",
                  "1200×630 A/B benchmark card ready."
                );
              }}
              className="ff-btn-primary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer shrink-0"
            >
              <ImageDown className="w-3.5 h-3.5" />
              {t(lang, "downloadPngCard")}
            </button>
          </div>

          {/* Side-by-Side Real Metric Deltas */}
          <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-2.5">
            {impactVerdict.metrics.map((m) => (
              <div
                key={m.label}
                className="p-3 rounded-xl bg-[#12151c]/90 border border-white/[0.06] space-y-1"
              >
                <p className="text-[11px] text-zinc-400 truncate">{m.label}</p>
                <div className="flex items-center gap-1.5 text-xs font-mono tnum">
                  <span className="text-zinc-500">{m.before}</span>
                  <span className="text-zinc-600">→</span>
                  <span className="text-white font-semibold">{m.after}</span>
                </div>
                <p
                  className={`text-xs font-semibold font-mono tnum ${
                    m.improved
                      ? "text-emerald-400"
                      : m.neutral
                      ? "text-zinc-400"
                      : "text-amber-300"
                  }`}
                >
                  {m.deltaLabel}
                </p>
              </div>
            ))}
          </div>

          {/* Pair Switcher + Quick Re-Test */}
          <div className="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-white/[0.06]">
            <div className="flex flex-wrap items-center gap-2 text-xs">
              <span className="text-zinc-400">
                {lang === "en" ? "Compare:" : "Karşılaştır:"}
              </span>
              <select
                value={compareA}
                onChange={(e) => setCompareA(e.target.value)}
                className="px-2.5 py-1.5 text-xs rounded-lg bg-[#12141a] border border-white/10 text-zinc-200"
              >
                {sessions.map((s) => (
                  <option key={s.id} value={s.id}>
                    {lang === "en" ? "Before" : "Önce"}: {s.gameName} ({s.label})
                  </option>
                ))}
              </select>
              <span className="text-zinc-500">vs</span>
              <select
                value={compareB}
                onChange={(e) => setCompareB(e.target.value)}
                className="px-2.5 py-1.5 text-xs rounded-lg bg-[#12141a] border border-white/10 text-zinc-200"
              >
                {sessions.map((s) => (
                  <option key={s.id} value={s.id}>
                    {lang === "en" ? "After" : "Sonra"}: {s.gameName} ({s.label})
                  </option>
                ))}
              </select>
            </div>

            <button
              onClick={() => startQuickCapture("after")}
              disabled={quickCapture !== null}
              className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
            >
              <Timer className="w-3.5 h-3.5 text-sky-400" />
              {quickCapture
                ? `${quickCapture.remaining}s...`
                : lang === "en"
                ? "Record New 15s After Test"
                : "Yeni 15sn Sonrası Testi Al"}
            </button>
          </div>
        </div>
      ) : (
        /* Guided 3-Step Before/After Proof Wizard when < 2 sessions exist */
        <div className="ff-card p-5 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="text-base font-semibold text-white flex items-center gap-2">
                <TrendingUp className="w-4 h-4 text-sky-400" />
                {lang === "en"
                  ? "Prove Your Optimization Gains (Before vs After)"
                  : "Optimizasyon Farkını Kanıtla (Önce vs Sonra)"}
              </h2>
              <p className="text-xs text-zinc-400 mt-0.5">
                {lang === "en"
                  ? "Record 15s before optimizing, apply FrameForge, then record 15s after — I'll calculate and verify your exact FPS, VRAM & temperature gains."
                  : "Optimizasyon öncesi 15 saniye ölç, ayarları uygula, sonra tekrar 15 saniye ölç — sana net FPS, VRAM ve sıcaklık kazancını raporlayayım."}
              </p>
            </div>
            {quickCapture && (
              <span className="px-3 py-1.5 rounded-xl bg-sky-400/15 border border-sky-400/30 text-sky-300 text-xs font-mono tnum font-semibold">
                {quickCapture.mode === "before"
                  ? lang === "en"
                    ? "Recording Before"
                    : "Öncesi Kaydediliyor"
                  : lang === "en"
                  ? "Recording After"
                  : "Sonrası Kaydediliyor"}
                : {quickCapture.remaining}s
              </span>
            )}
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <button
              onClick={() => startQuickCapture("before")}
              disabled={quickCapture !== null}
              className="p-3.5 rounded-xl bg-[#14171f] hover:bg-[#191d27] border border-white/[0.07] text-left transition cursor-pointer disabled:opacity-50"
            >
              <p className="text-xs font-semibold text-sky-400">
                1. {lang === "en" ? "Baseline (15s)" : "Öncesi Ölçüm (15 sn)"}
              </p>
              <p className="text-xs text-zinc-400 mt-1">
                {sessions.length >= 1
                  ? lang === "en"
                    ? "Baseline saved! Click to re-record."
                    : "İlk ölçüm alındı! Yenilemek için tıkla."
                  : lang === "en"
                  ? "Click while in-game to save your Before baseline."
                  : "Oyundayken tıkla, optimizasyon öncesi durumunu kaydet."}
              </p>
            </button>

            <button
              onClick={() => onCoachAction("optimize_game", latest?.activeGame ?? null)}
              className="p-3.5 rounded-xl bg-[#14171f] hover:bg-[#191d27] border border-white/[0.07] text-left transition cursor-pointer"
            >
              <p className="text-xs font-semibold text-white flex items-center gap-1">
                2. {lang === "en" ? "Optimize Your Game" : "Oyunu Optimize Et"}{" "}
                <ArrowRight className="w-3.5 h-3.5 text-sky-400" />
              </p>
              <p className="text-xs text-zinc-400 mt-1">
                {lang === "en"
                  ? "Apply FrameForge's Pareto settings to your game."
                  : "Oyunlarım sekmesinden tek tıkla optimizasyonu uygula."}
              </p>
            </button>

            <button
              onClick={() => startQuickCapture("after")}
              disabled={quickCapture !== null}
              className="p-3.5 rounded-xl bg-[#14171f] hover:bg-[#191d27] border border-emerald-400/20 text-left transition cursor-pointer disabled:opacity-50"
            >
              <p className="text-xs font-semibold text-emerald-400">
                3. {lang === "en" ? "After Test & Verdict (15s)" : "Sonrası Ölç & Farkı Gör (15 sn)"}
              </p>
              <p className="text-xs text-zinc-400 mt-1">
                {lang === "en"
                  ? "Auto-generates your Before vs After proof report."
                  : "Önce/Sonra başarı karnesini otomatik oluşturur."}
              </p>
            </button>
          </div>
        </div>
      )}

      {/* ===================================================================== */}
      {/* 2. ACTIVE LIVE AI COACH (What happened -> Why -> What you must do!)   */}
      {/* ===================================================================== */}
      <div className="space-y-3">
        <div className="flex items-center justify-between px-1">
          <h2 className="text-xs font-semibold uppercase tracking-wider text-zinc-400 flex items-center gap-2">
            <Sparkles className="w-3.5 h-3.5 text-sky-400" />
            {lang === "en"
              ? "Active AI Performance Coach — Live Diagnosis & Actions"
              : "Canlı Yapay Zeka Koçu — Ne Oldu & Şimdi Ne Yapmalısın?"}
          </h2>
          {isPolling && (
            <span className="text-xs text-emerald-400 flex items-center gap-1.5">
              <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
              {lang === "en" ? "Analyzing live" : "Canlı analiz ediliyor"}
            </span>
          )}
        </div>

        <div className="space-y-3">
          {coachCards.map((card) => {
            const accentClass =
              card.severity === "critical"
                ? "border-rose-500/35 bg-[#1f171c]"
                : card.severity === "warn"
                ? "border-amber-500/30 bg-[#1e1b16]"
                : card.severity === "good"
                ? "border-emerald-500/25 bg-[#151e1b]"
                : "border-white/[0.08]";

            return (
              <div
                key={card.id}
                className={`ff-card p-5 space-y-3 ${accentClass}`}
              >
                <div className="flex flex-wrap items-start justify-between gap-4">
                  <div className="flex items-start gap-3 flex-1 min-w-[260px]">
                    {card.severity === "good" ? (
                      <CheckCircle2 className="w-5 h-5 text-emerald-400 shrink-0 mt-0.5" />
                    ) : card.severity === "info" ? (
                      <Sparkles className="w-5 h-5 text-sky-400 shrink-0 mt-0.5" />
                    ) : (
                      <AlertTriangle
                        className={`w-5 h-5 shrink-0 mt-0.5 ${
                          card.severity === "critical"
                            ? "text-rose-400"
                            : "text-amber-400"
                        }`}
                      />
                    )}
                    <div className="space-y-1.5">
                      <h3 className="text-sm font-semibold text-white">
                        {card.title}
                      </h3>
                      <p className="text-xs text-zinc-200 leading-relaxed">
                        <strong className="text-zinc-400">
                          {lang === "en" ? "What happened: " : "Ne oldu: "}
                        </strong>
                        {card.whatHappened}
                      </p>
                      <p className="text-xs text-zinc-400 leading-relaxed">
                        <strong className="text-zinc-300">
                          {lang === "en" ? "Why: " : "Neden: "}
                        </strong>
                        {card.whyItMatters}
                      </p>
                      <p className="text-xs text-sky-300 leading-relaxed">
                        <strong>
                          {lang === "en" ? "Recommended action: " : "Yapman gereken: "}
                        </strong>
                        {card.actionText}
                      </p>
                    </div>
                  </div>

                  {card.actionKind !== "none" && card.actionLabel && (
                    <button
                      onClick={() =>
                        onCoachAction(card.actionKind, latest?.activeGame ?? null)
                      }
                      className="ff-btn-primary px-4 py-2 rounded-xl text-xs shrink-0 cursor-pointer"
                    >
                      {card.actionLabel}
                    </button>
                  )}
                </div>
              </div>
            );
          })}
        </div>

        {/* Live Timestamped Incident Feed */}
        {incidents.length > 0 && (
          <div className="ff-card p-4 space-y-2">
            <div className="flex items-center justify-between">
              <p className="text-xs font-semibold text-zinc-400">
                {lang === "en"
                  ? "Live Incident Timeline"
                  : "Canlı Tespit Günlüğü"}
              </p>
              <button
                onClick={() => setIncidents([])}
                className="text-xs text-zinc-500 hover:text-zinc-300 cursor-pointer"
              >
                {t(lang, "clearBtn")}
              </button>
            </div>
            <div className="space-y-1.5">
              {incidents.map((inc) => (
                <div
                  key={inc.id}
                  className="text-xs flex items-start gap-2.5 text-zinc-300"
                >
                  <span className="font-mono tnum text-zinc-500 shrink-0">
                    {inc.time}
                  </span>
                  <span
                    className={
                      inc.severity === "critical"
                        ? "text-rose-300"
                        : inc.severity === "warn"
                        ? "text-amber-300"
                        : "text-zinc-300"
                    }
                  >
                    {inc.message}
                  </span>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* 3. Four Live Metric Cards */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
        <div className="ff-card p-4">
          <div className="flex items-center justify-between gap-2">
            <p className="text-xs text-zinc-400">{t(lang, "liveFpsCard")}</p>
            {latest?.framePacingGrade && (
              <span
                className={`text-[11px] font-bold px-2 py-0.5 rounded-md border ${gradeColor(
                  latest.framePacingGrade
                )}`}
              >
                {t(lang, "pacingGradeLabel")} {latest.framePacingGrade}
              </span>
            )}
          </div>
          <p className="text-2xl font-semibold font-mono tnum text-white mt-1.5">
            {latest?.fps ? latest.fps.toFixed(0) : "—"}
            {latest?.onePctLowFps && (
              <span className="text-sm text-zinc-400 font-normal ml-1.5">
                / {latest.onePctLowFps.toFixed(0)}
              </span>
            )}
          </p>
          <p className="text-xs text-zinc-500 mt-1 tnum truncate">
            {latest?.zeroOnePctLowFps
              ? `0.1% Low: ${latest.zeroOnePctLowFps.toFixed(0)}${
                  latest.stutterScorePct !== null
                    ? ` · ${t(lang, "stutterLabel")} ${latest.stutterScorePct.toFixed(1)}%`
                    : ""
                }`
              : latest?.activeGame ?? t(lang, "waitingGame")}
          </p>
        </div>

        <div className="ff-card p-4">
          <p className="text-xs text-zinc-400">{t(lang, "gpuUsageTemp")}</p>
          <p className="text-2xl font-semibold font-mono tnum text-sky-400 mt-1.5">
            {latest?.gpuUsagePct !== null && latest?.gpuUsagePct !== undefined
              ? `${latest.gpuUsagePct.toFixed(0)}%`
              : "—"}
            {latest?.gpuTempC !== null && latest?.gpuTempC !== undefined && (
              <span className="text-sm text-zinc-300 font-normal ml-2">
                {latest.gpuTempC}°C
              </span>
            )}
          </p>
          <p className="text-xs text-zinc-500 mt-1">
            {latest?.gpuClockMhz ? `${latest.gpuClockMhz} MHz` : "NVML + Win32 PDH"}
          </p>
        </div>

        <div className="ff-card p-4">
          <p className="text-xs text-zinc-400">{t(lang, "peakCpuCore")}</p>
          <p className="text-2xl font-semibold font-mono tnum text-white mt-1.5">
            {(latest?.peakCorePct ?? 0).toFixed(0)}%
          </p>
          <p className="text-xs text-zinc-500 mt-1">
            {t(lang, "overallCpu")}: {(latest?.cpuUsagePct ?? 0).toFixed(0)}%
          </p>
        </div>

        <div className="ff-card p-4">
          <p className="text-xs text-zinc-400">{t(lang, "vramUsage")}</p>
          <p className="text-2xl font-semibold font-mono tnum text-white mt-1.5">
            {(latest?.vramPressurePct ?? 0).toFixed(0)}%
          </p>
          <p className="text-xs text-zinc-500 mt-1 tnum">
            {latest ? `${latest.vramUsedMb} / ${latest.vramBudgetMb} MB` : t(lang, "dxgiBudget")}
          </p>
        </div>
      </div>

      {/* PresentMon ETW Compact Strip */}
      <div className="ff-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <Gauge className="w-5 h-5 text-sky-400 shrink-0" />
          <div>
            <p className="text-sm font-medium text-white">
              {t(lang, "presentMonTitle")}
            </p>
            <p className="text-xs text-zinc-400">
              {presentMon?.statusMessage ?? t(lang, "checkingStatus")}
            </p>
          </div>
        </div>
        {!presentMon?.available ? (
          <button
            onClick={handleDownloadPresentMon}
            disabled={pmBusy}
            className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
          >
            <Download className="w-3.5 h-3.5" />
            {pmBusy ? t(lang, "downloading") : t(lang, "installPresentMon")}
          </button>
        ) : (
          <button
            onClick={handleTogglePresentMon}
            disabled={pmBusy}
            className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs cursor-pointer"
          >
            {presentMon.running ? t(lang, "stopPresentMon") : t(lang, "startPresentMon")}
          </button>
        )}
      </div>

      {/* Calm Real-Time Chart */}
      <div className="ff-card p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-4 text-xs text-zinc-400">
            <span className="text-sky-400">● GPU %</span>
            <span className="text-zinc-200">● {t(lang, "peakCpuCore")} %</span>
            <span className="text-amber-400">● VRAM %</span>
          </div>
          {samples.length >= 3 && (
            <div className="flex items-center gap-2">
              <select
                value={sessionLabel}
                onChange={(e) => setSessionLabel(e.target.value)}
                className="px-2.5 py-1.5 text-xs rounded-lg bg-[#12141a] border border-white/10 text-zinc-200"
              >
                <option value="before">{t(lang, "beforeOpt")}</option>
                <option value="after">{t(lang, "afterOpt")}</option>
              </select>
              <button
                onClick={handleSaveSession}
                disabled={saving}
                className="ff-btn-primary px-3 py-1.5 rounded-lg text-xs flex items-center gap-1.5 cursor-pointer"
              >
                <Save className="w-3.5 h-3.5" />
                {t(lang, "saveBtn")}
              </button>
              <button
                onClick={onClearSamples}
                className="text-xs text-zinc-400 hover:text-white px-2 cursor-pointer"
              >
                {t(lang, "clearBtn")}
              </button>
            </div>
          )}
        </div>

        <div className="h-[220px] w-full">
          {chartData.length > 1 ? (
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={chartData}>
                <defs>
                  <linearGradient id="calmGpu" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#38bdf8" stopOpacity={0.22} />
                    <stop offset="95%" stopColor="#38bdf8" stopOpacity={0} />
                  </linearGradient>
                </defs>
                <CartesianGrid strokeDasharray="3 3" stroke="rgba(255,255,255,0.05)" />
                <XAxis dataKey="t" stroke="#6b7280" fontSize={11} />
                <YAxis domain={[0, 100]} stroke="#6b7280" fontSize={11} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "#161920",
                    borderColor: "rgba(255,255,255,0.1)",
                    borderRadius: "10px",
                    fontSize: "12px",
                  }}
                />
                <Area
                  type="monotone"
                  dataKey="gpu"
                  name="GPU %"
                  stroke="#38bdf8"
                  fill="url(#calmGpu)"
                  strokeWidth={2}
                  isAnimationActive={false}
                />
                <Area
                  type="monotone"
                  dataKey="peakCore"
                  name={`${t(lang, "peakCpuCore")} %`}
                  stroke="#e5e7eb"
                  fill="transparent"
                  strokeWidth={1.8}
                  isAnimationActive={false}
                />
                <Area
                  type="monotone"
                  dataKey="vram"
                  name="VRAM %"
                  stroke="#fbbf24"
                  fill="transparent"
                  strokeWidth={1.6}
                  strokeDasharray="4 4"
                  isAnimationActive={false}
                />
              </AreaChart>
            </ResponsiveContainer>
          ) : (
            <div className="h-full flex flex-col items-center justify-center gap-2 text-xs text-zinc-500 border border-dashed border-white/[0.08] rounded-xl">
              <Activity className="w-5 h-5 text-zinc-600" />
              <span>{t(lang, "startChartHint")}</span>
            </div>
          )}
        </div>
      </div>

      {/* Saved Sessions History */}
      {sessions.length > 0 && (
        <div className="ff-card p-5 space-y-3">
          <h3 className="text-sm font-semibold text-white">
            {t(lang, "savedSessionsTitle")} ({sessions.length})
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {sessions.map((s) => (
              <div
                key={s.id}
                className="p-3.5 rounded-xl bg-[#14171f] border border-white/[0.06] flex items-center justify-between gap-3"
              >
                <div>
                  <p className="text-sm font-medium text-white">{s.gameName}</p>
                  <p className="text-xs text-zinc-400 mt-0.5">
                    {s.label} · {s.analysis.primaryBottleneck}
                  </p>
                </div>
                <div className="text-right text-xs font-mono tnum text-zinc-300">
                  {s.analysis.avgFps ? `${s.analysis.avgFps} FPS` : `CPU ${s.analysis.avgPeakCorePct}%`}
                  <div className="text-zinc-500">VRAM {s.analysis.maxVramPressurePct}%</div>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
