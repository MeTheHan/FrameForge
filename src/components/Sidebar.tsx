import React from "react";
import { motion } from "framer-motion";
import {
  Activity,
  Bot,
  Gamepad2,
  ShieldCheck,
  Settings,
  RefreshCw,
  Sliders,
  Sparkles,
  Zap,
} from "lucide-react";
import type { ActiveTab } from "../types";
import { t, type Lang } from "../lib/i18n";

interface SidebarProps {
  activeTab: ActiveTab;
  lang: Lang;
  simpleMode: boolean;
  autoGameBoost: boolean;
  autoBoostedGame: string | null;
  onToggleSimpleMode: () => void;
  onSelectTab: (tab: ActiveTab) => void;
  auditIssueCount: number;
  gamesCount: number;
  isPollingTelemetry: boolean;
  onRescanAll: () => void;
  isScanning: boolean;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeTab,
  lang,
  simpleMode,
  autoGameBoost,
  autoBoostedGame,
  onToggleSimpleMode,
  onSelectTab,
  auditIssueCount,
  gamesCount,
  isPollingTelemetry,
  onRescanAll,
  isScanning,
}) => {
  const allNavItems: {
    id: ActiveTab;
    label: string;
    icon: React.ReactNode;
    badge?: string | number;
    badgeStyle?: string;
    proOnly?: boolean;
  }[] = [
    {
      id: "games",
      label: t(lang, "navGames"),
      icon: <Gamepad2 className="w-[18px] h-[18px]" />,
      badge: gamesCount > 0 ? gamesCount : undefined,
      badgeStyle: "bg-white/[0.07] text-zinc-300",
    },
    {
      id: "ai",
      label: t(lang, "navAi"),
      icon: <Bot className="w-[18px] h-[18px]" />,
      badge: "AI",
      badgeStyle: "bg-sky-500/15 text-sky-300",
    },
    {
      id: "performance",
      label: t(lang, "navPerformance"),
      icon: <Activity className="w-[18px] h-[18px]" />,
      badge: isPollingTelemetry ? "●" : undefined,
      badgeStyle: "bg-emerald-500/15 text-emerald-400",
      proOnly: true,
    },
    {
      id: "system",
      label: simpleMode
        ? lang === "en"
          ? "Quick Boost"
          : "Hızlı Boost"
        : t(lang, "navSystem"),
      icon: <ShieldCheck className="w-[18px] h-[18px]" />,
      badge: auditIssueCount > 0 ? auditIssueCount : undefined,
      badgeStyle: "bg-amber-500/15 text-amber-300",
    },
    {
      id: "settings",
      label: t(lang, "navSettings"),
      icon: <Settings className="w-[18px] h-[18px]" />,
    },
  ];

  const navItems = simpleMode
    ? allNavItems.filter((item) => !item.proOnly)
    : allNavItems;

  return (
    <aside className="w-[228px] shrink-0 h-full flex flex-col border-r border-white/[0.06] bg-[#0f1116] select-none">
      {/* Simple vs Pro Mode Toggle */}
      <div className="px-3 pt-3 pb-1">
        <div className="grid grid-cols-2 p-0.5 rounded-xl bg-[#151821] border border-white/[0.07] text-[11px]">
          <button
            type="button"
            onClick={() => simpleMode || onToggleSimpleMode()}
            className={`py-1.5 px-2 rounded-lg font-medium flex items-center justify-center gap-1 transition cursor-pointer ${
              simpleMode
                ? "bg-[#232938] text-white shadow-sm"
                : "text-zinc-400 hover:text-zinc-200"
            }`}
          >
            <Sparkles className="w-3 h-3 text-sky-400" />
            {lang === "en" ? "Simple" : "Basit"}
          </button>
          <button
            type="button"
            onClick={() => !simpleMode || onToggleSimpleMode()}
            className={`py-1.5 px-2 rounded-lg font-medium flex items-center justify-center gap-1 transition cursor-pointer ${
              !simpleMode
                ? "bg-[#232938] text-white shadow-sm"
                : "text-zinc-400 hover:text-zinc-200"
            }`}
          >
            <Sliders className="w-3 h-3 text-amber-300" />
            {lang === "en" ? "Pro" : "Uzman"}
          </button>
        </div>
      </div>

      <nav className="flex-1 p-3 space-y-1.5">
        {navItems.map((item) => {
          const active = activeTab === item.id;
          return (
            <button
              key={item.id}
              onClick={() => onSelectTab(item.id)}
              className={`relative w-full text-left px-3.5 py-3 rounded-xl flex items-center justify-between transition-colors cursor-pointer ${
                active
                  ? "text-white font-medium"
                  : "text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.03]"
              }`}
            >
              {active && (
                <motion.div
                  layoutId="calm-sidebar-pill"
                  transition={{ type: "spring", stiffness: 420, damping: 34 }}
                  className="absolute inset-0 rounded-xl bg-[#1c202a] border border-white/[0.08]"
                />
              )}
              <span className="relative z-10 flex items-center gap-3">
                <span className={active ? "text-sky-400" : "text-zinc-500"}>
                  {item.icon}
                </span>
                <span className="text-[13.5px]">{item.label}</span>
              </span>
              {item.badge !== undefined && (
                <span
                  className={`relative z-10 text-[11px] font-medium tnum px-2 py-0.5 rounded-md ${item.badgeStyle}`}
                >
                  {item.badge}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="p-3.5 border-t border-white/[0.06] space-y-2.5">
        {autoGameBoost && (
          <div
            className={`px-2.5 py-1.5 rounded-lg border text-[11px] flex items-center gap-2 ${
              autoBoostedGame
                ? "bg-amber-500/15 border-amber-400/30 text-amber-200"
                : "bg-white/[0.03] border-white/[0.06] text-zinc-400"
            }`}
          >
            <Zap
              className={`w-3.5 h-3.5 shrink-0 ${
                autoBoostedGame ? "text-amber-300" : "text-emerald-400"
              }`}
            />
            <span className="truncate">
              {autoBoostedGame
                ? `Auto-Boost: ${autoBoostedGame}`
                : lang === "en"
                ? "Auto Game-Boost Ready"
                : "Auto-Boost Hazır"}
            </span>
          </div>
        )}

        <button
          onClick={onRescanAll}
          disabled={isScanning}
          className="ff-btn-secondary w-full py-2.5 px-3 rounded-xl text-xs flex items-center justify-center gap-2 cursor-pointer disabled:opacity-50"
        >
          <RefreshCw
            className={`w-3.5 h-3.5 text-sky-400 ${
              isScanning ? "animate-spin" : ""
            }`}
          />
          {isScanning ? t(lang, "scanning") : t(lang, "rescan")}
        </button>

        <div className="flex items-center gap-2 px-2 text-xs text-zinc-500">
          <span className="w-2 h-2 rounded-full bg-emerald-400/80 shrink-0" />
          <span>{t(lang, "antiCheatSafe")}</span>
        </div>
      </div>
    </aside>
  );
};
