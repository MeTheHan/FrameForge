import React from "react";
import { motion, AnimatePresence } from "framer-motion";
import { CheckCircle2, AlertCircle, Info, X } from "lucide-react";

/**
 * Bespoke machined FrameForge Apex emblem — clean geometric vector precision.
 */
export const FrameForgeLogo: React.FC<{ size?: number; className?: string }> = ({
  size = 28,
  className = "",
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 36 36"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    className={className}
  >
    <defs>
      <linearGradient id="ffShell" x1="2" y1="2" x2="34" y2="34" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stopColor="#161b28" />
        <stop offset="100%" stopColor="#090c13" />
      </linearGradient>
      <linearGradient id="ffGlyph" x1="8" y1="7" x2="28" y2="29" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stopColor="#67e8f9" />
        <stop offset="55%" stopColor="#22d3ee" />
        <stop offset="100%" stopColor="#818cf8" />
      </linearGradient>
      <linearGradient id="ffStroke" x1="0" y1="0" x2="36" y2="36" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stopColor="rgba(103,232,249,0.55)" />
        <stop offset="100%" stopColor="rgba(129,140,248,0.22)" />
      </linearGradient>
    </defs>
    <rect x="1.5" y="1.5" width="33" height="33" rx="9" fill="url(#ffShell)" stroke="url(#ffStroke)" strokeWidth="1.2" />
    {/* Machined precision F-bolt glyph */}
    <path
      d="M10.5 8.5H26.5L24.2 13.3H15.6V16.6H23.2L21.0 21.1H15.6V27.5H10.5V8.5Z"
      fill="url(#ffGlyph)"
    />
    {/* Precision telemetry corner dot */}
    <circle cx="25.5" cy="25.5" r="2.1" fill="#34d399" />
  </svg>
);

/**
 * Silky 120Hz spring-animated circular arc gauge for Hardware & Audit scores.
 */
export const RadialScoreGauge: React.FC<{
  value: number;
  max?: number;
  label: string;
  size?: number;
  accent?: "cyan" | "indigo" | "emerald" | "auto";
}> = ({ value, max = 100, label, size = 86, accent = "auto" }) => {
  const clamped = Math.max(0, Math.min(max, value));
  const pct = clamped / max;
  const strokeWidth = 5.5;
  const radius = (size - strokeWidth * 2) / 2;
  const circumference = 2 * Math.PI * radius;
  const dashOffset = circumference * (1 - pct);

  const color =
    accent === "cyan"
      ? "#22d3ee"
      : accent === "indigo"
      ? "#818cf8"
      : accent === "emerald"
      ? "#34d399"
      : pct >= 0.8
      ? "#34d399"
      : pct >= 0.6
      ? "#22d3ee"
      : pct >= 0.45
      ? "#fbbf24"
      : "#fb7185";

  return (
    <div className="flex flex-col items-center gap-1.5 select-none">
      <div className="relative" style={{ width: size, height: size }}>
        <svg width={size} height={size} className="-rotate-90">
          <circle
            cx={size / 2}
            cy={size / 2}
            r={radius}
            fill="none"
            stroke="rgba(255,255,255,0.065)"
            strokeWidth={strokeWidth}
          />
          <motion.circle
            cx={size / 2}
            cy={size / 2}
            r={radius}
            fill="none"
            stroke={color}
            strokeWidth={strokeWidth}
            strokeLinecap="round"
            strokeDasharray={circumference}
            initial={{ strokeDashoffset: circumference }}
            animate={{ strokeDashoffset: dashOffset }}
            transition={{ type: "spring", stiffness: 120, damping: 20 }}
            style={{ filter: `drop-shadow(0 0 8px ${color}55)` }}
          />
        </svg>
        <div className="absolute inset-0 flex flex-col items-center justify-center">
          <span className="text-lg font-bold tracking-tight text-white tnum leading-none">
            {Math.round(clamped)}
          </span>
          <span className="text-[9px] text-zinc-500 font-mono mt-0.5">/{max}</span>
        </div>
      </div>
      <span className="text-[10px] font-medium uppercase tracking-wider text-zinc-400">
        {label}
      </span>
    </div>
  );
};

export interface ToastItem {
  id: string;
  kind: "success" | "error" | "info";
  title: string;
  detail?: string;
}

export const ToastStack: React.FC<{
  toasts: ToastItem[];
  onDismiss: (id: string) => void;
}> = ({ toasts, onDismiss }) => (
  <div className="fixed bottom-4 right-4 z-50 flex flex-col gap-2 w-[340px] pointer-events-none">
    <AnimatePresence>
      {toasts.map((t) => (
        <motion.div
          key={t.id}
          initial={{ opacity: 0, y: 14, scale: 0.96 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={{ opacity: 0, y: 8, scale: 0.96 }}
          transition={{ type: "spring", stiffness: 420, damping: 32 }}
          className={`pointer-events-auto rounded-xl border px-3.5 py-3 backdrop-blur-xl shadow-2xl flex items-start gap-2.5 ${
            t.kind === "success"
              ? "bg-[#0c1614]/95 border-emerald-500/35 text-emerald-100"
              : t.kind === "error"
              ? "bg-[#1a0d12]/95 border-rose-500/40 text-rose-100"
              : "bg-[#0d121c]/95 border-cyan-500/35 text-cyan-50"
          }`}
        >
          <div className="mt-0.5 shrink-0">
            {t.kind === "success" ? (
              <CheckCircle2 className="w-4 h-4 text-emerald-400" />
            ) : t.kind === "error" ? (
              <AlertCircle className="w-4 h-4 text-rose-400" />
            ) : (
              <Info className="w-4 h-4 text-cyan-400" />
            )}
          </div>
          <div className="flex-1 min-w-0">
            <p className="text-xs font-semibold leading-snug">{t.title}</p>
            {t.detail && (
              <p className="text-[11px] opacity-80 mt-0.5 leading-snug">{t.detail}</p>
            )}
          </div>
          <button
            onClick={() => onDismiss(t.id)}
            className="opacity-60 hover:opacity-100 cursor-pointer transition"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </motion.div>
      ))}
    </AnimatePresence>
  </div>
);
