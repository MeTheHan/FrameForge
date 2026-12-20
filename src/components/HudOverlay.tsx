import React, { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { X } from "lucide-react";
import { api } from "../lib/api";
import type { LiveTelemetryPoint } from "../types";

/**
 * Zero-Injection Anti-Cheat Safe Micro-HUD Overlay (v8.1)
 * - Prominent RED Close (×) button pinned on the FAR LEFT (never clipped on any DPI!)
 * - Dedicated drag area separated from the Close button so clicks are never swallowed
 * - ESC key also closes immediately
 */
export const HudOverlay: React.FC = () => {
  const [pt, setPt] = useState<LiveTelemetryPoint | null>(null);
  const [history, setHistory] = useState<number[]>([]);
  const [opacity, setOpacity] = useState<number>(0.94);

  const handleClose = useCallback(() => {
    const win = getCurrentWindow();
    win.setAlwaysOnTop(false).catch(() => {});
    win.hide().catch(() => {});
    api.closeMicroHud().catch(() => {});
    win.destroy().catch(() => {});
  }, []);

  useEffect(() => {
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";

    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") handleClose();
    };
    window.addEventListener("keydown", onKey);

    api
      .getAppPreferences()
      .then((p) => setOpacity(Math.max(0.65, Math.min(1, (p.hudOpacity || 90) / 100))))
      .catch(() => {});

    let alive = true;
    const poll = async () => {
      try {
        const sample = await api.pollLiveTelemetry();
        if (alive) {
          setPt(sample);
          const metric = sample.frametimeMs
            ? Math.min(sample.frametimeMs * 2.5, 100)
            : sample.gpuUsagePct ?? sample.peakCorePct;
          setHistory((prev) => [...prev.slice(-18), metric]);
        }
      } catch {}
    };
    poll();
    const timer = window.setInterval(poll, 1000);
    return () => {
      alive = false;
      window.clearInterval(timer);
      window.removeEventListener("keydown", onKey);
    };
  }, [handleClose]);

  const isThermal = (pt?.gpuTempC ?? 0) >= 84;
  const isVramHigh = (pt?.vramPressurePct ?? 0) >= 88;
  const isCpuBound =
    (pt?.peakCorePct ?? 0) >= 86 && (pt?.gpuUsagePct ?? 100) < 82;

  const statusColor =
    isThermal || isVramHigh
      ? "bg-rose-400"
      : isCpuBound
      ? "bg-amber-400"
      : "bg-emerald-400";

  const sparkStroke =
    isThermal || isVramHigh ? "#fb7185" : isCpuBound ? "#fbbf24" : "#38bdf8";

  const sparkPoints = history
    .map((v, i) => {
      const x = history.length > 1 ? (i / (history.length - 1)) * 38 : 19;
      const y = 15 - (Math.max(0, Math.min(100, v)) / 100) * 13;
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");

  return (
    <div
      className="w-screen h-screen flex items-center justify-start p-1 select-none bg-transparent overflow-hidden"
      style={{ opacity }}
    >
      <div className="flex items-center gap-2 px-2 py-1.5 rounded-xl bg-[#11141b]/95 backdrop-blur-md border border-white/[0.16] shadow-[0_8px_24px_rgba(0,0,0,0.7)] font-mono text-[11px] tnum text-zinc-100 whitespace-nowrap">
        {/* ALWAYS-VISIBLE CLOSE BUTTON ON FAR LEFT — Outside drag-region so clicks always register! */}
        <button
          type="button"
          onMouseDown={(e) => e.stopPropagation()}
          onClick={handleClose}
          title="Mikro-HUD Kapat (ESC)"
          className="w-6 h-6 rounded-lg bg-rose-500/20 hover:bg-rose-500 text-rose-300 hover:text-white border border-rose-500/35 flex items-center justify-center transition cursor-pointer shrink-0"
        >
          <X className="w-3.5 h-3.5" />
        </button>

        {/* Dedicated Draggable Metrics Body */}
        <div
          data-tauri-drag-region
          title="Sürükleyerek taşıyabilirsin"
          className="flex items-center gap-2 pr-1.5 cursor-grab active:cursor-grabbing"
        >
          <span className={`w-2 h-2 rounded-full shrink-0 ${statusColor}`} />

          <svg
            width="38"
            height="16"
            className="shrink-0 overflow-visible pointer-events-none"
          >
            {history.length > 1 && (
              <polyline
                fill="none"
                stroke={sparkStroke}
                strokeWidth="1.5"
                strokeLinecap="round"
                strokeLinejoin="round"
                points={sparkPoints}
              />
            )}
          </svg>

          {pt?.fps ? (
            <div data-tauri-drag-region className="flex items-baseline gap-1">
              <span className="text-emerald-300 font-bold text-xs">
                {pt.fps.toFixed(0)}
              </span>
              <span className="text-[9px] text-zinc-400">FPS</span>
              {pt.onePctLowFps && (
                <span className="text-[10px] text-zinc-400">
                  1%:{pt.onePctLowFps.toFixed(0)}
                </span>
              )}
              {pt.framePacingGrade && (
                <span className="text-[9px] font-bold px-1 rounded bg-white/10 text-sky-300">
                  {pt.framePacingGrade}
                </span>
              )}
            </div>
          ) : (
            <span
              data-tauri-drag-region
              className="text-[10px] text-sky-300 font-semibold"
            >
              {pt?.activeGame ? pt.activeGame.slice(0, 10) : "IDLE"}
            </span>
          )}

          <span className="text-white/15">|</span>

          <div data-tauri-drag-region className="flex items-center gap-1">
            <span className="text-zinc-500 text-[9px]">GPU</span>
            <span className="text-sky-300 font-semibold">
              {pt?.gpuUsagePct !== null && pt?.gpuUsagePct !== undefined
                ? `${pt.gpuUsagePct.toFixed(0)}%`
                : "—"}
            </span>
            {pt?.gpuTempC !== null && pt?.gpuTempC !== undefined && (
              <span
                className={
                  pt.gpuTempC >= 84 ? "text-rose-400 font-bold" : "text-amber-300"
                }
              >
                {pt.gpuTempC}°
              </span>
            )}
          </div>

          <span className="text-white/15">|</span>

          <div data-tauri-drag-region className="flex items-center gap-1">
            <span className="text-zinc-500 text-[9px]">CPU</span>
            <span
              className={
                (pt?.peakCorePct ?? 0) >= 86
                  ? "text-amber-300 font-bold"
                  : "text-zinc-200 font-semibold"
              }
            >
              {(pt?.peakCorePct ?? 0).toFixed(0)}%
            </span>
          </div>

          <span className="text-white/15">|</span>

          <div data-tauri-drag-region className="flex items-center gap-1">
            <span className="text-zinc-500 text-[9px]">VRAM</span>
            <span
              className={
                isVramHigh
                  ? "text-rose-400 font-bold"
                  : "text-zinc-200 font-semibold"
              }
            >
              {(pt?.vramPressurePct ?? 0).toFixed(0)}%
            </span>
          </div>
        </div>
      </div>
    </div>
  );
};
