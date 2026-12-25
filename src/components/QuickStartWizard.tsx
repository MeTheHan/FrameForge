import React, { useState } from "react";
import { motion } from "framer-motion";
import {
  CheckCircle2,
  Cpu,
  Flame,
  Gamepad2,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Wind,
  X,
  Zap,
} from "lucide-react";
import type { DetectedGame, HardwareProfile } from "../types";
import type { Lang } from "../lib/i18n";

interface QuickStartWizardProps {
  open: boolean;
  lang: Lang;
  hw: HardwareProfile | null;
  games: DetectedGame[];
  onComplete: (mode: "competitive" | "balanced" | "silent", runOptimization: boolean) => Promise<void>;
  onSkip: () => void;
}

export const QuickStartWizard: React.FC<QuickStartWizardProps> = ({
  open,
  lang,
  hw,
  games,
  onComplete,
  onSkip,
}) => {
  const [selectedMode, setSelectedMode] = useState<"competitive" | "balanced" | "silent">("balanced");
  const [running, setRunning] = useState(false);

  if (!open) return null;

  const eligibleGames = games.filter((g) => g.configFile?.exists).length;

  const modes = [
    {
      id: "competitive" as const,
      icon: <Flame className="w-5 h-5 text-amber-400" />,
      titleTr: "Maksimum FPS",
      titleEn: "Max FPS (Competitive)",
      descTr: "En düşük gecikme ve en yüksek kare hızı. Rekabetçi oyunlar için.",
      descEn: "Lowest latency and maximum frame rate for competitive play.",
    },
    {
      id: "balanced" as const,
      icon: <Sparkles className="w-5 h-5 text-sky-400" />,
      titleTr: "Dengeli (Önerilen)",
      titleEn: "Balanced (Recommended)",
      descTr: "Görüntü kalitesinin %90'ını korurken gereksiz FPS katillerini kapatır.",
      descEn: "Keeps ~90% visual quality while removing heavy FPS killers.",
    },
    {
      id: "silent" as const,
      icon: <Wind className="w-5 h-5 text-emerald-400" />,
      titleTr: "Sessiz & Serin",
      titleEn: "Quiet & Cool",
      descTr: "Laptop ve sıcak çalışan sistemler için akıcı, serin ve sessiz profil.",
      descEn: "Smooth, cooler, quieter profile ideal for laptops.",
    },
  ];

  const handleApplyAll = async () => {
    setRunning(true);
    try {
      await onComplete(selectedMode, true);
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 backdrop-blur-sm p-4">
      <motion.div
        initial={{ opacity: 0, scale: 0.96, y: 8 }}
        animate={{ opacity: 1, scale: 1, y: 0 }}
        className="w-full max-w-2xl rounded-2xl bg-[#13161e] border border-white/10 shadow-2xl overflow-hidden"
      >
        {/* Header */}
        <div className="px-6 py-5 border-b border-white/[0.07] flex items-start justify-between gap-4">
          <div>
            <div className="inline-flex items-center gap-1.5 text-[11px] font-medium px-2.5 py-0.5 rounded-full bg-sky-500/15 text-sky-300 border border-sky-400/25 mb-2">
              <Zap className="w-3 h-3" />
              {lang === "en" ? "30-Second Quick Setup" : "30 Saniyelik Hızlı Başlangıç"}
            </div>
            <h2 className="text-xl font-semibold text-white">
              {lang === "en"
                ? "Welcome to FrameForge — Ready in 1 Click"
                : "FrameForge'a Hoş Geldin — Tek Tıkla Hazırla"}
            </h2>
            <p className="text-xs text-zinc-400 mt-1">
              {lang === "en"
                ? "We automatically scanned your PC and installed games. Pick your goal and let FrameForge optimize everything safely with SHA-256 backups."
                : "Bilgisayarın ve kurulu oyunların otomatik tarandı. Hedefini seç; FrameForge Windows + oyunlarını orijinal SHA-256 yedeğiyle güvenle optimize etsin."}
            </p>
          </div>
          <button
            type="button"
            onClick={onSkip}
            className="p-1.5 text-zinc-400 hover:text-white cursor-pointer"
            title={lang === "en" ? "Skip" : "Atla"}
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Body */}
        <div className="p-6 space-y-5">
          {/* Hardware + Games Summary */}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div className="p-3.5 rounded-xl bg-[#0f1219] border border-white/[0.06] flex items-center gap-3">
              <div className="w-9 h-9 rounded-lg bg-sky-500/15 border border-sky-400/25 flex items-center justify-center shrink-0">
                <Cpu className="w-4 h-4 text-sky-400" />
              </div>
              <div className="min-w-0">
                <p className="text-[11px] text-zinc-400">
                  {lang === "en" ? "Detected PC" : "Tespit Edilen Sistem"}
                </p>
                <p className="text-xs font-semibold text-white truncate">
                  {hw?.primaryGpu?.name || hw?.cpu?.name || "Windows Gaming PC"}
                </p>
              </div>
            </div>

            <div className="p-3.5 rounded-xl bg-[#0f1219] border border-white/[0.06] flex items-center gap-3">
              <div className="w-9 h-9 rounded-lg bg-emerald-500/15 border border-emerald-400/25 flex items-center justify-center shrink-0">
                <Gamepad2 className="w-4 h-4 text-emerald-400" />
              </div>
              <div className="min-w-0">
                <p className="text-[11px] text-zinc-400">
                  {lang === "en" ? "Installed Games" : "Bulunan Oyunlar"}
                </p>
                <p className="text-xs font-semibold text-white">
                  {lang === "en"
                    ? `${games.length} detected (${eligibleGames} auto-optimizable)`
                    : `${games.length} oyun (${eligibleGames} tanesi tek tık optimize edilir)`}
                </p>
              </div>
            </div>
          </div>

          {/* Goal Picker */}
          <div className="space-y-2">
            <p className="text-xs font-medium text-zinc-300">
              {lang === "en" ? "Choose your optimization style:" : "Nasıl bir deneyim istiyorsun?"}
            </p>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
              {modes.map((m) => {
                const active = selectedMode === m.id;
                return (
                  <button
                    key={m.id}
                    type="button"
                    onClick={() => setSelectedMode(m.id)}
                    className={`p-3.5 rounded-xl border text-left transition cursor-pointer space-y-1.5 ${
                      active
                        ? "bg-[#1a2232] border-sky-400/60"
                        : "bg-[#10131a] border-white/[0.06] hover:border-white/15"
                    }`}
                  >
                    <div className="flex items-center justify-between">
                      {m.icon}
                      {active && <CheckCircle2 className="w-4 h-4 text-sky-400" />}
                    </div>
                    <p className="text-xs font-semibold text-white">
                      {lang === "en" ? m.titleEn : m.titleTr}
                    </p>
                    <p className="text-[11px] text-zinc-400 leading-relaxed">
                      {lang === "en" ? m.descEn : m.descTr}
                    </p>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Safety note */}
          <div className="flex items-center gap-2 text-[11px] text-emerald-300 bg-emerald-500/10 border border-emerald-400/20 rounded-xl px-3.5 py-2.5">
            <ShieldCheck className="w-4 h-4 shrink-0" />
            <span>
              {lang === "en"
                ? "100% Anti-Cheat Safe: Zero DLL injection, zero kernel drivers. Every file gets a SHA-256 backup you can restore in 1 click."
                : "%100 Anti-Cheat Güvenli: Sıfır DLL enjeksiyonu, sıfır kernel sürücü. Her ayar SHA-256 yedeklenir, tek tıkla geri alınır."}
            </span>
          </div>
        </div>

        {/* Footer */}
        <div className="px-6 py-4 bg-[#0f1219] border-t border-white/[0.07] flex flex-wrap items-center justify-between gap-3">
          <button
            type="button"
            disabled={running}
            onClick={onSkip}
            className="text-xs text-zinc-400 hover:text-white cursor-pointer disabled:opacity-50"
          >
            {lang === "en" ? "Skip for now (I'll explore manually)" : "Şimdi atla (kendim inceleyeceğim)"}
          </button>

          <button
            type="button"
            disabled={running}
            onClick={handleApplyAll}
            className="ff-btn-primary px-5 py-2.5 rounded-xl text-xs font-semibold inline-flex items-center gap-2 cursor-pointer disabled:opacity-50"
          >
            {running ? (
              <RefreshCw className="w-4 h-4 animate-spin" />
            ) : (
              <Zap className="w-4 h-4" />
            )}
            {running
              ? lang === "en"
                ? "Optimizing Safely..."
                : "Güvenle Optimize Ediliyor..."
              : lang === "en"
              ? "Optimize Windows + All Games Now"
              : "Her Şeyi Şimdi Güvenle Optimize Et"}
          </button>
        </div>
      </motion.div>
    </div>
  );
};
