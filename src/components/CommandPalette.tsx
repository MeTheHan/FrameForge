import React, { useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Activity,
  Bot,
  Gamepad2,
  Layers,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  Zap,
  CornerDownLeft,
} from "lucide-react";
import type { ActiveTab, DetectedGame } from "../types";
import { t, type Lang } from "../lib/i18n";

interface CommandAction {
  id: string;
  group: string;
  title: string;
  subtitle: string;
  icon: React.ReactNode;
  run: () => void;
}

interface CommandPaletteProps {
  open: boolean;
  lang: Lang;
  onClose: () => void;
  games: DetectedGame[];
  onSelectTab: (tab: ActiveTab) => void;
  onJumpToGame: (game: DetectedGame) => void;
  onRescanAll: () => void;
  onToggleTelemetry: () => void;
  onHighPerfPower: () => void;
  onToggleHud: () => void;
}

export const CommandPalette: React.FC<CommandPaletteProps> = ({
  open,
  lang,
  onClose,
  games,
  onSelectTab,
  onJumpToGame,
  onRescanAll,
  onToggleTelemetry,
  onHighPerfPower,
  onToggleHud,
}) => {
  const [query, setQuery] = useState("");
  const [selectedIndex, setSelectedIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  const actions = useMemo<CommandAction[]>(() => {
    const base: CommandAction[] = [
      {
        id: "nav_games",
        group: t(lang, "cmdPages"),
        title: t(lang, "navGames"),
        subtitle: t(lang, "cmdGamesSub"),
        icon: <Gamepad2 className="w-4 h-4 text-sky-400" />,
        run: () => onSelectTab("games"),
      },
      {
        id: "nav_ai",
        group: t(lang, "cmdPages"),
        title: t(lang, "navAi"),
        subtitle:
          lang === "en"
            ? "Agentic AI engineer with 1-click optimizations & live PC awareness"
            : "Tek tıkla aksiyon uygulayan canlı PC farkındalıklı AI Mühendis",
        icon: <Bot className="w-4 h-4 text-sky-400" />,
        run: () => onSelectTab("ai"),
      },
      {
        id: "nav_perf",
        group: t(lang, "cmdPages"),
        title: t(lang, "perfTitle"),
        subtitle: t(lang, "cmdPerfSub"),
        icon: <Activity className="w-4 h-4 text-sky-400" />,
        run: () => onSelectTab("performance"),
      },
      {
        id: "nav_sys",
        group: t(lang, "cmdPages"),
        title: t(lang, "sysTitle"),
        subtitle: t(lang, "cmdSysSub"),
        icon: <ShieldCheck className="w-4 h-4 text-sky-400" />,
        run: () => onSelectTab("system"),
      },
      {
        id: "nav_set",
        group: t(lang, "cmdPages"),
        title: t(lang, "settingsTitle"),
        subtitle: t(lang, "cmdSetSub"),
        icon: <Settings className="w-4 h-4 text-zinc-400" />,
        run: () => onSelectTab("settings"),
      },
      {
        id: "act_hud",
        group: t(lang, "cmdActions"),
        title: t(lang, "cmdToggleHud"),
        subtitle: t(lang, "cmdToggleHudSub"),
        icon: <Layers className="w-4 h-4 text-emerald-400" />,
        run: onToggleHud,
      },
      {
        id: "act_scan",
        group: t(lang, "cmdActions"),
        title: t(lang, "cmdRescan"),
        subtitle: t(lang, "cmdRescanSub"),
        icon: <RefreshCw className="w-4 h-4 text-sky-400" />,
        run: onRescanAll,
      },
      {
        id: "act_tel",
        group: t(lang, "cmdActions"),
        title: t(lang, "cmdToggleTel"),
        subtitle: t(lang, "cmdToggleTelSub"),
        icon: <Activity className="w-4 h-4 text-emerald-400" />,
        run: onToggleTelemetry,
      },
      {
        id: "act_pwr",
        group: t(lang, "cmdActions"),
        title: t(lang, "cmdHighPerf"),
        subtitle: t(lang, "cmdHighPerfSub"),
        icon: <Zap className="w-4 h-4 text-amber-400" />,
        run: onHighPerfPower,
      },
    ];

    const gameItems: CommandAction[] = games.map((g) => ({
      id: `game_${g.id}`,
      group: t(lang, "navGames"),
      title: g.name,
      subtitle: `${g.store} · ${g.engine}`,
      icon: <Gamepad2 className="w-4 h-4 text-sky-400" />,
      run: () => onJumpToGame(g),
    }));

    return [...gameItems, ...base];
  }, [
    games,
    lang,
    onSelectTab,
    onJumpToGame,
    onRescanAll,
    onToggleTelemetry,
    onHighPerfPower,
    onToggleHud,
  ]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return actions.slice(0, 10);
    return actions
      .filter(
        (a) =>
          a.title.toLowerCase().includes(q) ||
          a.subtitle.toLowerCase().includes(q)
      )
      .slice(0, 10);
  }, [actions, query]);

  useEffect(() => {
    if (open) {
      setQuery("");
      setSelectedIndex(0);
      setTimeout(() => inputRef.current?.focus(), 20);
    }
  }, [open]);

  useEffect(() => {
    setSelectedIndex(0);
  }, [query]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
      else if (e.key === "ArrowDown") {
        e.preventDefault();
        setSelectedIndex((i) => Math.min(i + 1, Math.max(filtered.length - 1, 0)));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSelectedIndex((i) => Math.max(i - 1, 0));
      } else if (e.key === "Enter" && filtered[selectedIndex]) {
        e.preventDefault();
        filtered[selectedIndex].run();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, filtered, selectedIndex, onClose]);

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.14 }}
          onClick={onClose}
          className="fixed inset-0 z-50 bg-black/55 backdrop-blur-sm flex items-start justify-center pt-[14vh] px-4"
        >
          <motion.div
            initial={{ opacity: 0, scale: 0.97, y: -8 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.97, y: -6 }}
            transition={{ duration: 0.15 }}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-[540px] rounded-2xl bg-[#181b22] border border-white/10 shadow-2xl overflow-hidden"
          >
            <div className="flex items-center gap-3 px-4 py-3.5 border-b border-white/[0.07]">
              <Search className="w-4 h-4 text-zinc-400" />
              <input
                ref={inputRef}
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={t(lang, "searchCmd")}
                className="flex-1 bg-transparent text-sm text-white placeholder-zinc-500 focus:outline-none"
              />
              <kbd className="ff-kbd">ESC</kbd>
            </div>

            <div className="max-h-[340px] overflow-y-auto p-2 space-y-0.5">
              {filtered.map((item, idx) => {
                const active = idx === selectedIndex;
                return (
                  <button
                    key={item.id}
                    onMouseEnter={() => setSelectedIndex(idx)}
                    onClick={() => {
                      item.run();
                      onClose();
                    }}
                    className={`w-full text-left px-3 py-2.5 rounded-xl flex items-center gap-3 transition cursor-pointer ${
                      active ? "bg-white/[0.08] text-white" : "text-zinc-300"
                    }`}
                  >
                    {item.icon}
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium truncate">{item.title}</p>
                      <p className="text-xs text-zinc-500 truncate">{item.subtitle}</p>
                    </div>
                    {active && <CornerDownLeft className="w-3.5 h-3.5 text-sky-400" />}
                  </button>
                );
              })}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
};
