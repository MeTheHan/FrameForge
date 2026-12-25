import React, { useCallback, useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { listen } from "@tauri-apps/api/event";
import { Sparkles, ExternalLink, X } from "lucide-react";
import { TitleBar } from "./components/TitleBar";
import { Sidebar } from "./components/Sidebar";
import { CommandPalette } from "./components/CommandPalette";
import { OptimizerView } from "./components/OptimizerView";
import { AiCopilotView } from "./components/AiCopilotView";
import { TelemetryLab } from "./components/TelemetryLab";
import { SystemHealthView } from "./components/SystemHealthView";
import { VaultAndSettings } from "./components/VaultAndSettings";
import { QuickStartWizard } from "./components/QuickStartWizard";
import { ToastStack, type ToastItem } from "./components/BrandPrimitives";
import { api } from "./lib/api";
import { t, type Lang } from "./lib/i18n";
import type { CoachActionKind } from "./lib/liveCoach";
import type {
  ActiveTab,
  AiProposedAction,
  AppPreferences,
  BottleneckAnalysis,
  DetectedGame,
  HardwareProfile,
  LiveTelemetryPoint,
  PresentMonStatus,
  SnapshotRecord,
  SystemAuditReport,
  TelemetrySession,
  UpdateCheckResult,
} from "./types";

export default function App() {
  // Default landing page = Visual Cover-Art "Oyunlarım" Home!
  const [activeTab, setActiveTab] = useState<ActiveTab>("games");
  const [forcedGame, setForcedGame] = useState<DetectedGame | null>(null);
  const [forcedSystemSubTab, setForcedSystemSubTab] = useState<
    "overview" | "silicon" | "shader" | "tools" | null
  >(null);
  const [cmdOpen, setCmdOpen] = useState<boolean>(false);

  const [hw, setHw] = useState<HardwareProfile | null>(null);
  const [audit, setAudit] = useState<SystemAuditReport | null>(null);
  const [games, setGames] = useState<DetectedGame[]>([]);
  const [snapshots, setSnapshots] = useState<SnapshotRecord[]>([]);
  const [sessions, setSessions] = useState<TelemetrySession[]>([]);
  const [presentMon, setPresentMon] = useState<PresentMonStatus | null>(null);
  const [prefs, setPrefs] = useState<AppPreferences>({
    gameSleepMode: true,
    minimizeToTray: true,
    language: "tr",
    hudPosition: "top-left",
    hudOpacity: 90,
    githubRepo: "MeTheHan/FrameForge",
    autoCheckUpdates: true,
    customScanDirs: [],
    simpleMode: true,
    onboardingCompleted: true,
    autoGameBoost: true,
  });
  const [autoBoostedGame, setAutoBoostedGame] = useState<string | null>(null);
  const autoBoostedRef = useRef<string | null>(null);
  const [hudOpen, setHudOpen] = useState<boolean>(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [dismissedUpdateBanner, setDismissedUpdateBanner] = useState<boolean>(false);
  const [isScanning, setIsScanning] = useState<boolean>(true);
  const [toasts, setToasts] = useState<ToastItem[]>([]);

  const [isPolling, setIsPolling] = useState<boolean>(false);
  const [samples, setSamples] = useState<LiveTelemetryPoint[]>([]);
  const [bottleneck, setBottleneck] = useState<BottleneckAnalysis | null>(null);
  const pollRef = useRef<number | null>(null);
  const activeGameRef = useRef<string | null>(null);
  const samplesRef = useRef<LiveTelemetryPoint[]>([]);

  const notify = useCallback(
    (kind: "success" | "error" | "info", title: string, detail?: string) => {
      const id = `${Date.now()}_${Math.random().toString(36).slice(2, 7)}`;
      setToasts((prev) => [...prev.slice(-3), { id, kind, title, detail }]);
      window.setTimeout(() => {
        setToasts((prev) => prev.filter((t) => t.id !== id));
      }, 4200);
    },
    []
  );

  const dismissToast = useCallback((id: string) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const scanEverything = useCallback(async () => {
    setIsScanning(true);
    try {
      const [profile, gamesRes, snapsRes, sessRes, pmRes, prefsRes, hudRes] =
        await Promise.all([
          api.scanHardware(),
          api.scanGames(),
          api.listSnapshots(),
          api.listTelemetrySessions(),
          api.getPresentMonStatus(),
          api.getAppPreferences(),
          api.isMicroHudOpen(),
        ]);
      setHw(profile);
      setGames(gamesRes);
      setSnapshots(snapsRes);
      setSessions(sessRes);
      setPresentMon(pmRes);
      setPrefs(prefsRes);
      setHudOpen(hudRes);

      const auditRes = await api.getSystemAudit();
      setAudit(auditRes);

      if (prefsRes.autoCheckUpdates) {
        api
          .checkForUpdates(prefsRes.githubRepo?.trim() || "MeTheHan/FrameForge")
          .then((upd) => setUpdateInfo(upd))
          .catch(() => {});
      }
    } catch (err) {
      notify("error", "Tarama Hatası", String(err));
    } finally {
      setIsScanning(false);
    }
  }, [notify]);

  useEffect(() => {
    scanEverything();
  }, [scanEverything]);

  // Keep Micro-HUD button state synced when closed via HUD's own X button or System Tray!
  useEffect(() => {
    let unlisten: (() => void) | null = null;
    listen<boolean>("micro-hud-changed", (ev) => {
      setHudOpen(Boolean(ev.payload));
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      unlisten?.();
    };
  }, []);

  // Silent Auto Game-Boost: switches Windows Power Plan to High Performance when any installed game starts,
  // and restores Balanced automatically when the game exits!
  useEffect(() => {
    if (prefs.autoGameBoost === false || games.length === 0) return;

    const check = async () => {
      try {
        const running = await api.detectRunningGame();
        if (running && !autoBoostedRef.current) {
          autoBoostedRef.current = running;
          setAutoBoostedGame(running);
          api.setWindowsPowerPlan("high_performance").catch(() => {});
          notify(
            "info",
            `Auto-Boost Aktif: ${running}`,
            prefs.language === "en"
              ? "Switched Windows to High Performance automatically."
              : "Windows otomatik Yüksek Performans moduna alındı."
          );
        } else if (!running && autoBoostedRef.current) {
          const prev = autoBoostedRef.current;
          autoBoostedRef.current = null;
          setAutoBoostedGame(null);
          api.setWindowsPowerPlan("balanced").catch(() => {});
          notify(
            "info",
            `Auto-Boost Tamamlandı (${prev})`,
            prefs.language === "en"
              ? "Game exited — returned to Balanced power plan."
              : "Oyun kapandı — Dengeli güç planına geri dönüldü."
          );
        }
      } catch {
        // silent background check
      }
    };

    const id = window.setInterval(check, 6000);
    return () => window.clearInterval(id);
  }, [prefs.autoGameBoost, prefs.language, games.length, notify]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCmdOpen((o) => !o);
      } else if (e.altKey && !e.ctrlKey) {
        if (e.key === "1") setActiveTab("games");
        else if (e.key === "2") setActiveTab("ai");
        else if (e.key === "3") setActiveTab("performance");
        else if (e.key === "4") setActiveTab("system");
        else if (e.key === "5") setActiveTab("settings");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    if (!isPolling) {
      if (pollRef.current !== null) {
        window.clearInterval(pollRef.current);
        pollRef.current = null;
      }
      return;
    }

    let inFlight = false;
    const tick = async () => {
      if (inFlight) return;
      inFlight = true;
      try {
        const pt = await api.pollLiveTelemetry();

        if (pt.activeGame && !activeGameRef.current) {
          activeGameRef.current = pt.activeGame;
          if (prefs.gameSleepMode) {
            api.hideToTray().catch(() => {});
          }
        } else if (!pt.activeGame && activeGameRef.current) {
          const finishedGame = activeGameRef.current;
          activeGameRef.current = null;
          const recorded = samplesRef.current;
          if (recorded.length >= 5) {
            api
              .saveTelemetrySession(
                finishedGame,
                "Oyun Oturumu",
                recorded.length,
                recorded
              )
              .then((updated) => {
                setSessions(updated);
                setActiveTab("performance");
                api.showMainWindow().catch(() => {});
                notify("success", `${finishedGame} Oturumu Kaydedildi`);
              })
              .catch(() => {});
          }
        }

        setSamples((prev) => {
          const next = [...prev.slice(-119), pt];
          samplesRef.current = next;
          if (next.length >= 3 && next.length % 3 === 0) {
            api
              .analyzeTelemetrySamples(next)
              .then(setBottleneck)
              .catch(() => {});
          }
          return next;
        });
      } catch {
      } finally {
        inFlight = false;
      }
    };

    tick();
    pollRef.current = window.setInterval(tick, 1100);
    return () => {
      if (pollRef.current !== null) {
        window.clearInterval(pollRef.current);
        pollRef.current = null;
      }
    };
  }, [isPolling, prefs.gameSleepMode, notify]);

  const refreshSnapshots = useCallback(() => {
    api.listSnapshots().then(setSnapshots).catch(() => {});
  }, []);

  const refreshGames = useCallback(() => {
    api.scanGames().then(setGames).catch(() => {});
  }, []);

  const handleToggleHud = async () => {
    try {
      const opened = await api.toggleMicroHud();
      setHudOpen(opened);
      notify(
        "info",
        opened ? "Mikro-HUD Açıldı" : "Mikro-HUD Kapatıldı"
      );
    } catch (e) {
      notify("error", "Mikro-HUD Hatası", String(e));
    }
  };

  const handleToggleLang = async () => {
    const nextLang: Lang = prefs.language === "en" ? "tr" : "en";
    const nextPrefs = { ...prefs, language: nextLang };
    setPrefs(nextPrefs);
    await api.updateAppPreferences(nextPrefs).catch(() => {});
  };

  const handleToggleSimpleMode = async () => {
    const nextSimple = !(prefs.simpleMode ?? true);
    const nextPrefs = { ...prefs, simpleMode: nextSimple };
    setPrefs(nextPrefs);
    if (nextSimple && activeTab === "performance") {
      setActiveTab("games");
    }
    await api.updateAppPreferences(nextPrefs).catch(() => {});
  };

  const handleCompleteOnboarding = async (
    mode: "competitive" | "balanced" | "silent",
    runOptimization: boolean
  ) => {
    if (runOptimization) {
      try {
        await api.applyAllSafeBoosts().catch(() => {});
        const res = await api.optimizeAllGames(mode, bottleneck);
        notify(
          "success",
          prefs.language === "en" ? "Quick Setup Complete!" : "Hızlı Kurulum Tamamlandı!",
          res.message
        );
        refreshSnapshots();
        refreshGames();
      } catch (e) {
        notify("error", "Optimizasyon Hatası", String(e));
      }
    }
    const nextPrefs = { ...prefs, onboardingCompleted: true };
    setPrefs(nextPrefs);
    await api.updateAppPreferences(nextPrefs).catch(() => {});
  };

  const handleSkipOnboarding = async () => {
    const nextPrefs = { ...prefs, onboardingCompleted: true };
    setPrefs(nextPrefs);
    await api.updateAppPreferences(nextPrefs).catch(() => {});
  };

  const handleQuickHighPerf = async () => {
    try {
      const msg = await api.setWindowsPowerPlan("high_performance");
      notify("success", "Güç Planı Güncellendi", msg);
      scanEverything();
    } catch (e) {
      notify("error", "Güç Planı Hatası", String(e));
    }
  };

  const handleCoachAction = (action: CoachActionKind, activeGameName: string | null) => {
    if (action === "power_high_perf") {
      handleQuickHighPerf();
      return;
    }
    if (action === "open_shader") {
      setForcedSystemSubTab("shader");
      setActiveTab("system");
      return;
    }
    if (action === "open_hogs") {
      setForcedSystemSubTab("tools");
      setActiveTab("system");
      return;
    }
    if (action === "optimize_game") {
      if (activeGameName) {
        const lower = activeGameName.toLowerCase();
        const matched = games.find(
          (g) =>
            g.name.toLowerCase().includes(lower) ||
            (g.executableName && g.executableName.toLowerCase().includes(lower))
        );
        if (matched) setForcedGame(matched);
      }
      setActiveTab("games");
    }
  };

  const handleExecuteAiAction = async (action: AiProposedAction): Promise<boolean> => {
    try {
      switch (action.actionType) {
        case "apply_game_mode": {
          if (!action.gameId) return false;
          const res = await api.applyAiGameMode(
            action.gameId,
            action.targetMode || "balanced",
            bottleneck
          );
          if (res.success) {
            notify("success", action.label, res.message);
            refreshSnapshots();
            refreshGames();
            return true;
          }
          notify("error", "Uygulanamadı", res.message);
          return false;
        }
        case "apply_custom_config_patch": {
          if (!action.gameId || !action.customSettings?.length) return false;
          const res = await api.applyAiCustomPatch(
            action.gameId,
            action.customSettings
          );
          if (res.success) {
            notify("success", action.label, res.message);
            refreshSnapshots();
            refreshGames();
            return true;
          }
          notify("error", "Yama Uygulanamadı", res.message);
          return false;
        }
        case "open_game": {
          const found = games.find((g) => g.id === action.gameId);
          if (found) setForcedGame(found);
          setActiveTab("games");
          return true;
        }
        case "restore_original": {
          if (!action.gameId) return false;
          const msg = await api.restoreGameOriginal(action.gameId);
          notify("success", "Orijinale Dönüldü", msg);
          refreshSnapshots();
          refreshGames();
          return true;
        }
        case "set_power_plan": {
          const plan =
            action.targetMode === "balanced" ? "balanced" : "high_performance";
          const msg = await api.setWindowsPowerPlan(plan);
          notify("success", "Güç Planı Güncellendi", msg);
          scanEverything();
          return true;
        }
        case "run_silicon_bench": {
          setForcedSystemSubTab("silicon");
          setActiveTab("system");
          return true;
        }
        case "open_shader_cleaner": {
          setForcedSystemSubTab("shader");
          setActiveTab("system");
          return true;
        }
        case "open_hogs": {
          setForcedSystemSubTab("tools");
          setActiveTab("system");
          return true;
        }
        case "start_live_monitor": {
          setIsPolling(true);
          setActiveTab("performance");
          return true;
        }
        default:
          return false;
      }
    } catch (e) {
      notify("error", "AI Aksiyon Hatası", String(e));
      return false;
    }
  };

  const lang: Lang = prefs.language === "en" ? "en" : "tr";
  const latestTelemetry = samples[samples.length - 1] ?? null;
  const auditIssueCount =
    (audit?.criticalCount ?? 0) + (audit?.warnCount ?? 0);

  return (
    <div className="flex flex-col h-screen w-screen ff-canvas-bg text-[#eceef2] overflow-hidden border border-white/[0.06]">
      <TitleBar
        hw={hw}
        latestTelemetry={latestTelemetry}
        isPolling={isPolling}
        hudOpen={hudOpen}
        lang={lang}
        onToggleHud={handleToggleHud}
        onToggleLang={handleToggleLang}
        onOpenCommandPalette={() => setCmdOpen(true)}
      />

      {/* Optional Update Banner */}
      <AnimatePresence>
        {updateInfo?.updateAvailable && !dismissedUpdateBanner && (
          <motion.div
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            className="shrink-0 bg-[#1a2433] border-b border-sky-400/25 px-5 py-2.5 flex items-center justify-between gap-3 text-xs"
          >
            <div className="flex items-center gap-2.5 min-w-0">
              <Sparkles className="w-4 h-4 text-sky-400 shrink-0" />
              <span className="font-semibold text-white">
                FrameForge {updateInfo.latestVersion} {t(lang, "updateReady")}
              </span>
              <span className="text-zinc-300 truncate">
                {updateInfo.releaseTitle || updateInfo.statusMessage}
              </span>
            </div>
            <div className="flex items-center gap-2 shrink-0">
              {updateInfo.downloadUrl && (
                <button
                  onClick={async () => {
                    notify("info", "Güncelleme İndiriliyor...", "Kurulum dosyası GitHub'dan indirilip başlatılacak.");
                    try {
                      const msg = await api.downloadAndInstallUpdate(updateInfo.downloadUrl!);
                      notify("success", "Güncelleme Başlatıldı", msg);
                    } catch (e) {
                      notify("error", "İndirme Hatası", String(e));
                    }
                  }}
                  className="ff-btn-primary px-3 py-1 rounded-lg text-xs flex items-center gap-1 cursor-pointer"
                >
                  <ExternalLink className="w-3 h-3" /> {t(lang, "download")}
                </button>
              )}
              <button
                onClick={() => setDismissedUpdateBanner(true)}
                className="text-zinc-400 hover:text-white p-1 cursor-pointer"
              >
                <X className="w-3.5 h-3.5" />
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      <div className="flex flex-1 min-h-0 overflow-hidden">
        <Sidebar
          activeTab={activeTab}
          lang={lang}
          simpleMode={prefs.simpleMode ?? true}
          autoGameBoost={prefs.autoGameBoost ?? true}
          autoBoostedGame={autoBoostedGame}
          onToggleSimpleMode={handleToggleSimpleMode}
          onSelectTab={setActiveTab}
          auditIssueCount={auditIssueCount}
          gamesCount={games.length}
          isPollingTelemetry={isPolling}
          onRescanAll={scanEverything}
          isScanning={isScanning}
        />

        <main className="flex-1 h-full overflow-y-auto px-7 py-6">
          <AnimatePresence mode="wait">
            <motion.div
              key={activeTab}
              initial={{ opacity: 0, y: 5 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.14 }}
            >
              {activeTab === "games" && (
                <OptimizerView
                  games={games}
                  snapshots={snapshots}
                  prefs={prefs}
                  lang={lang}
                  forcedGame={forcedGame}
                  onClearForcedGame={() => setForcedGame(null)}
                  onGamesUpdated={setGames}
                  onPrefsUpdated={setPrefs}
                  latestBottleneck={bottleneck}
                  onSnapshotCreated={refreshSnapshots}
                  onNotify={notify}
                />
              )}
              {activeTab === "ai" && (
                <AiCopilotView
                  hw={hw}
                  audit={audit}
                  games={games}
                  bottleneck={bottleneck}
                  lang={lang}
                  onExecuteAction={handleExecuteAiAction}
                  onOpenAiSettings={() => setActiveTab("settings")}
                />
              )}
              {activeTab === "performance" && (
                <TelemetryLab
                  hw={hw}
                  lang={lang}
                  samples={samples}
                  isPolling={isPolling}
                  hudOpen={hudOpen}
                  onToggleHud={handleToggleHud}
                  onTogglePolling={() => setIsPolling((v) => !v)}
                  onStartPolling={() => setIsPolling(true)}
                  onClearSamples={() => {
                    setSamples([]);
                    samplesRef.current = [];
                    setBottleneck(null);
                  }}
                  bottleneck={bottleneck}
                  sessions={sessions}
                  onSessionsUpdated={setSessions}
                  presentMon={presentMon}
                  onPresentMonChanged={setPresentMon}
                  onCoachAction={handleCoachAction}
                  onNotify={notify}
                />
              )}
              {activeTab === "system" && (
                <SystemHealthView
                  hw={hw}
                  audit={audit}
                  lang={lang}
                  forcedSubTab={forcedSystemSubTab}
                  onClearForcedSubTab={() => setForcedSystemSubTab(null)}
                  onRefreshAll={scanEverything}
                  onNotify={notify}
                />
              )}
              {activeTab === "settings" && (
                <VaultAndSettings
                  snapshots={snapshots}
                  prefs={prefs}
                  lang={lang}
                  onPrefsUpdated={setPrefs}
                  onRefreshSnapshots={refreshSnapshots}
                  onRescanGames={refreshGames}
                  updateInfo={updateInfo}
                  onUpdateChecked={(res) => {
                    setUpdateInfo(res);
                    setDismissedUpdateBanner(false);
                  }}
                  onNotify={notify}
                />
              )}
            </motion.div>
          </AnimatePresence>
        </main>
      </div>

      <CommandPalette
        open={cmdOpen}
        lang={lang}
        onClose={() => setCmdOpen(false)}
        games={games}
        onSelectTab={setActiveTab}
        onJumpToGame={(g) => {
          setForcedGame(g);
          setActiveTab("games");
        }}
        onRescanAll={scanEverything}
        onToggleTelemetry={() => setIsPolling((v) => !v)}
        onHighPerfPower={handleQuickHighPerf}
        onToggleHud={handleToggleHud}
      />

      <QuickStartWizard
        open={!isScanning && prefs.onboardingCompleted === false}
        lang={lang}
        hw={hw}
        games={games}
        onComplete={handleCompleteOnboarding}
        onSkip={handleSkipOnboarding}
      />

      <ToastStack toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
