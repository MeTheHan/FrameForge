import React, { useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Search,
  Minus,
  Square,
  X,
  Copy,
  Layers,
  Globe,
} from "lucide-react";
import { FrameForgeLogo } from "./BrandPrimitives";
import type { HardwareProfile, LiveTelemetryPoint } from "../types";
import { t, type Lang } from "../lib/i18n";

interface TitleBarProps {
  hw: HardwareProfile | null;
  latestTelemetry: LiveTelemetryPoint | null;
  isPolling: boolean;
  hudOpen: boolean;
  lang: Lang;
  onToggleHud: () => void;
  onToggleLang: () => void;
  onOpenCommandPalette: () => void;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  hw,
  latestTelemetry,
  isPolling,
  hudOpen,
  lang,
  onToggleHud,
  onToggleLang,
  onOpenCommandPalette,
}) => {
  const [isMaximized, setIsMaximized] = useState(false);

  const handleMinimize = async () => {
    try {
      await getCurrentWindow().minimize();
    } catch {}
  };

  const handleToggleMaximize = async () => {
    try {
      const win = getCurrentWindow();
      await win.toggleMaximize();
      setIsMaximized(await win.isMaximized());
    } catch {}
  };

  const handleClose = async () => {
    try {
      await getCurrentWindow().close();
    } catch {}
  };

  return (
    <header
      data-tauri-drag-region
      className="h-[48px] w-full shrink-0 bg-[#0f1116] border-b border-white/[0.06] flex items-center justify-between px-4 select-none z-40"
    >
      {/* Left Brand */}
      <div data-tauri-drag-region className="flex items-center gap-2.5">
        <div className="flex items-center gap-2.5 pointer-events-none">
          <FrameForgeLogo size={24} />
          <span className="text-[14px] font-semibold tracking-tight text-[#f1f3f5]">
            FrameForge
          </span>
        </div>
        {hw?.primaryGpu && (
          <span className="hidden lg:inline-block text-xs text-zinc-500 pl-3 border-l border-white/[0.08] pointer-events-none truncate max-w-[220px]">
            {hw.primaryGpu.name
              .replace("NVIDIA GeForce ", "")
              .replace("AMD Radeon ", "")}
          </span>
        )}
      </div>

      {/* Center Calm Command Trigger */}
      <button
        onClick={onOpenCommandPalette}
        className="w-[260px] md:w-[340px] h-[32px] px-3.5 rounded-lg bg-[#181b22] hover:bg-[#1f232c] border border-white/[0.07] flex items-center justify-between text-xs text-zinc-400 hover:text-zinc-200 transition cursor-pointer"
      >
        <span className="flex items-center gap-2 truncate">
          <Search className="w-3.5 h-3.5 text-zinc-500" />
          <span className="truncate">{t(lang, "searchCmd")}</span>
        </span>
        <kbd className="ff-kbd shrink-0">Ctrl K</kbd>
      </button>

      {/* Right Controls */}
      <div className="flex items-center gap-1.5">
        {isPolling && latestTelemetry && (
          <div className="hidden xl:flex items-center gap-2 px-2.5 py-1 rounded-lg bg-white/[0.04] text-xs font-mono tnum text-zinc-300 mr-1">
            <span className="w-1.5 h-1.5 rounded-full bg-emerald-400" />
            {latestTelemetry.fps
              ? `${latestTelemetry.fps.toFixed(0)} FPS`
              : `GPU ${(latestTelemetry.gpuUsagePct ?? 0).toFixed(0)}%`}
          </div>
        )}

        <button
          onClick={onToggleHud}
          className={`h-8 px-3 rounded-lg text-xs font-medium flex items-center gap-1.5 transition cursor-pointer ${
            hudOpen
              ? "bg-sky-400/15 text-sky-300 border border-sky-400/30"
              : "bg-white/[0.04] text-zinc-300 hover:bg-white/[0.08] border border-transparent"
          }`}
        >
          <Layers className="w-3.5 h-3.5" />
          <span className="hidden sm:inline">
            {hudOpen ? t(lang, "hudOn") : t(lang, "hudOff")}
          </span>
        </button>

        <button
          onClick={onToggleLang}
          className="h-8 px-2.5 rounded-lg bg-white/[0.04] hover:bg-white/[0.08] text-xs font-medium text-zinc-300 flex items-center gap-1 transition cursor-pointer"
        >
          <Globe className="w-3.5 h-3.5 text-zinc-400" />
          <span>{lang.toUpperCase()}</span>
        </button>

        <div className="w-px h-4 bg-white/[0.08] mx-1" />

        <button
          onClick={handleMinimize}
          className="w-8 h-8 rounded-lg text-zinc-400 hover:text-white hover:bg-white/[0.06] flex items-center justify-center transition cursor-pointer"
        >
          <Minus className="w-4 h-4" />
        </button>

        <button
          onClick={handleToggleMaximize}
          className="w-8 h-8 rounded-lg text-zinc-400 hover:text-white hover:bg-white/[0.06] flex items-center justify-center transition cursor-pointer"
        >
          {isMaximized ? (
            <Copy className="w-3.5 h-3.5" />
          ) : (
            <Square className="w-3.5 h-3.5" />
          )}
        </button>

        <button
          onClick={handleClose}
          className="w-8 h-8 rounded-lg text-zinc-400 hover:text-white hover:bg-rose-500/80 flex items-center justify-center transition cursor-pointer"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
    </header>
  );
};
