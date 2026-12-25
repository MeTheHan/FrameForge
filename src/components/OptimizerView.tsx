import React, { useEffect, useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import {
  ArrowLeft,
  Bot,
  Check,
  ChevronDown,
  Database,
  Download,
  Eye,
  FolderPlus,
  Gamepad2,
  Lock,
  Plus,
  RotateCcw,
  Search,
  Send,
  Share2,
  Sparkles,
  Unlock,
  Wrench,
  X,
  Zap,
} from "lucide-react";
import type {
  AiAdviceResponse,
  AppPreferences,
  BottleneckAnalysis,
  ConfigDiffPreview,
  DetectedGame,
  LudusaviSyncStatus,
  OptimizationPlan,
  SettingChange,
  SnapshotRecord,
  UeTunerPlan,
} from "../types";
import { api } from "../lib/api";
import { t, type Lang } from "../lib/i18n";

interface OptimizerViewProps {
  games: DetectedGame[];
  snapshots: SnapshotRecord[];
  prefs: AppPreferences;
  lang: Lang;
  forcedGame: DetectedGame | null;
  onClearForcedGame: () => void;
  onGamesUpdated: (games: DetectedGame[]) => void;
  onPrefsUpdated: (prefs: AppPreferences) => void;
  latestBottleneck: BottleneckAnalysis | null;
  onSnapshotCreated: () => void;
  onNotify: (kind: "success" | "error" | "info", title: string, detail?: string) => void;
}

const CATALOG_PRESETS: DetectedGame[] = [
  {
    id: "preset_cp2077",
    name: "Cyberpunk 2077",
    store: "Katalog",
    installDir: "",
    executableName: "Cyberpunk2077.exe",
    engine: "REDengine",
    configFile: null,
    isCompetitive: false,
    antiCheat: null,
    isRunning: false,
    profileKey: "cyberpunk2077",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1091500/header.jpg",
  },
  {
    id: "preset_cs2",
    name: "Counter-Strike 2",
    store: "Katalog",
    installDir: "",
    executableName: "cs2.exe",
    engine: "Source 2",
    configFile: null,
    isCompetitive: true,
    antiCheat: "VAC",
    isRunning: false,
    profileKey: "cs2",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/730/header.jpg",
  },
  {
    id: "preset_rdr2",
    name: "Red Dead Redemption 2",
    store: "Katalog",
    installDir: "",
    executableName: "RDR2.exe",
    engine: "RAGE Engine",
    configFile: null,
    isCompetitive: false,
    antiCheat: null,
    isRunning: false,
    profileKey: "rdr2",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1174180/header.jpg",
  },
  {
    id: "preset_gtav",
    name: "Grand Theft Auto V",
    store: "Katalog",
    installDir: "",
    executableName: "GTA5.exe",
    engine: "RAGE Engine",
    configFile: null,
    isCompetitive: false,
    antiCheat: "BattlEye",
    isRunning: false,
    profileKey: "gtav",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/271590/header.jpg",
  },
  {
    id: "preset_witcher3",
    name: "The Witcher 3: Wild Hunt",
    store: "Katalog",
    installDir: "",
    executableName: "witcher3.exe",
    engine: "REDengine",
    configFile: null,
    isCompetitive: false,
    antiCheat: null,
    isRunning: false,
    profileKey: "witcher3",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/292030/header.jpg",
  },
  {
    id: "preset_elden",
    name: "Elden Ring",
    store: "Katalog",
    installDir: "",
    executableName: "eldenring.exe",
    engine: "FromSoftware Engine",
    configFile: null,
    isCompetitive: false,
    antiCheat: "EAC",
    isRunning: false,
    profileKey: "elden_ring",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1245620/header.jpg",
  },
  {
    id: "preset_valorant",
    name: "VALORANT",
    store: "Katalog",
    installDir: "",
    executableName: "VALORANT-Win64-Shipping.exe",
    engine: "Unreal Engine 4",
    configFile: null,
    isCompetitive: true,
    antiCheat: "Riot Vanguard",
    isRunning: false,
    profileKey: "valorant",
    coverUrl: null,
  },
  {
    id: "preset_cod",
    name: "Call of Duty / Warzone",
    store: "Katalog",
    installDir: "",
    executableName: "cod.exe",
    engine: "IW 9.0 Engine",
    configFile: null,
    isCompetitive: true,
    antiCheat: "RICOCHET",
    isRunning: false,
    profileKey: "cod",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1938090/header.jpg",
  },
  {
    id: "preset_apex",
    name: "Apex Legends",
    store: "Katalog",
    installDir: "",
    executableName: "r5apex.exe",
    engine: "Source (Modified)",
    configFile: null,
    isCompetitive: true,
    antiCheat: "EAC",
    isRunning: false,
    profileKey: "apex",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1172470/header.jpg",
  },
  {
    id: "preset_rust",
    name: "Rust",
    store: "Katalog",
    installDir: "",
    executableName: "RustClient.exe",
    engine: "Unity",
    configFile: null,
    isCompetitive: true,
    antiCheat: "EAC",
    isRunning: false,
    profileKey: "rust",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/252490/header.jpg",
  },
  {
    id: "preset_dota2",
    name: "Dota 2",
    store: "Katalog",
    installDir: "",
    executableName: "dota2.exe",
    engine: "Source 2",
    configFile: null,
    isCompetitive: true,
    antiCheat: "VAC",
    isRunning: false,
    profileKey: "dota2",
    coverUrl: "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/570/header.jpg",
  },
  {
    id: "preset_ue5",
    name: "Unreal Engine 5 (Genel)",
    store: "Katalog",
    installDir: "",
    executableName: null,
    engine: "Unreal Engine 5",
    configFile: null,
    isCompetitive: false,
    antiCheat: null,
    isRunning: false,
    profileKey: "unreal_aaa",
    coverUrl: null,
  },
];

const GameCoverImage: React.FC<{ game: DetectedGame; className?: string }> = ({
  game,
  className = "",
}) => {
  const [failed, setFailed] = useState(false);

  if (game.coverUrl && !failed) {
    return (
      <img
        src={game.coverUrl}
        alt={game.name}
        onError={() => setFailed(true)}
        loading="lazy"
        className={`w-full h-full object-cover ${className}`}
      />
    );
  }

  const initials = game.name
    .split(/\s+/)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() ?? "")
    .join("");

  return (
    <div
      className={`w-full h-full bg-gradient-to-br from-[#232836] to-[#171a23] flex flex-col items-center justify-center gap-1 select-none ${className}`}
    >
      <span className="text-2xl font-bold tracking-tight text-zinc-400">
        {initials || "PC"}
      </span>
      <span className="text-[11px] text-zinc-500">{game.engine}</span>
    </div>
  );
};

export const OptimizerView: React.FC<OptimizerViewProps> = ({
  games,
  snapshots,
  prefs,
  lang,
  forcedGame,
  onClearForcedGame,
  onGamesUpdated,
  onPrefsUpdated,
  latestBottleneck,
  onSnapshotCreated,
  onNotify,
}) => {
  const TARGET_MODES = [
    { id: "competitive", label: t(lang, "modeCompLabel"), desc: t(lang, "modeCompDesc") },
    { id: "balanced", label: t(lang, "modeBalLabel"), desc: t(lang, "modeBalDesc") },
    { id: "visual", label: t(lang, "modeVisLabel"), desc: t(lang, "modeVisDesc") },
    { id: "silent", label: t(lang, "modeSilLabel"), desc: t(lang, "modeSilDesc") },
  ] as const;

  const [catalogMode, setCatalogMode] = useState<"installed" | "catalog">(
    games.length > 0 ? "installed" : "catalog"
  );
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedGame, setSelectedGame] = useState<DetectedGame | null>(null);
  const [targetMode, setTargetMode] = useState<string>("balanced");
  const [plan, setPlan] = useState<OptimizationPlan | null>(null);
  const [editedChanges, setEditedChanges] = useState<SettingChange[]>([]);
  const [loadingPlan, setLoadingPlan] = useState(false);
  const [applying, setApplying] = useState(false);
  const [restoringOriginal, setRestoringOriginal] = useState(false);
  const [bulkMode, setBulkMode] = useState<"balanced" | "competitive" | "silent">("balanced");
  const [bulkBusy, setBulkBusy] = useState<"optimize" | "restore" | null>(null);

  // Add folder / manual game drawers
  const [addMode, setAddMode] = useState<"none" | "folder" | "custom">("none");
  const [newFolderPath, setNewFolderPath] = useState("");
  const [customName, setCustomName] = useState("");
  const [customPath, setCustomPath] = useState("");

  // Collapsible Advanced Tools inside Game Detail
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [diffPreview, setDiffPreview] = useState<ConfigDiffPreview | null>(null);
  const [loadingDiff, setLoadingDiff] = useState(false);
  const [uePlan, setUePlan] = useState<UeTunerPlan | null>(null);
  const [applyingUe, setApplyingUe] = useState(false);
  const [togglingLock, setTogglingLock] = useState(false);
  const [importCodeText, setImportCodeText] = useState("");
  const [aiQuestion, setAiQuestion] = useState("");
  const [aiLoading, setAiLoading] = useState(false);
  const [aiAdvice, setAiAdvice] = useState<AiAdviceResponse | null>(null);
  const [ludusaviStatus, setLudusaviStatus] = useState<LudusaviSyncStatus | null>(null);
  const [syncingLudusavi, setSyncingLudusavi] = useState(false);

  useEffect(() => {
    api.getLudusaviStatus().then(setLudusaviStatus).catch(() => {});
  }, []);

  useEffect(() => {
    if (games.length > 0 && catalogMode === "catalog" && !selectedGame) {
      setCatalogMode("installed");
    }
  }, [games.length]);

  useEffect(() => {
    if (forcedGame) {
      setSelectedGame(forcedGame);
      onClearForcedGame();
    }
  }, [forcedGame, onClearForcedGame]);

  useEffect(() => {
    if (!selectedGame) return;
    let cancelled = false;
    setLoadingPlan(true);
    setDiffPreview(null);
    setAiAdvice(null);
    api
      .buildOptimizationPlan(selectedGame, targetMode, latestBottleneck)
      .then((res) => {
        if (!cancelled) {
          setPlan(res);
          setEditedChanges(res.changes);
        }
      })
      .finally(() => {
        if (!cancelled) setLoadingPlan(false);
      });

    api
      .getUeTunerPlan(selectedGame)
      .then((ue) => {
        if (!cancelled) setUePlan(ue);
      })
      .catch(() => {
        if (!cancelled) setUePlan(null);
      });

    return () => {
      cancelled = true;
    };
  }, [selectedGame, targetMode, latestBottleneck]);

  const handleAddScanFolder = async (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = newFolderPath.trim();
    if (!cleaned) return;
    const nextDirs = Array.from(new Set([...(prefs.customScanDirs || []), cleaned]));
    const nextPrefs = { ...prefs, customScanDirs: nextDirs };
    await api.updateAppPreferences(nextPrefs);
    onPrefsUpdated(nextPrefs);
    const refreshed = await api.scanGames();
    onGamesUpdated(refreshed);
    setNewFolderPath("");
    setAddMode("none");
    setCatalogMode("installed");
    onNotify("success", "Oyun Klasörü Eklendi", `${cleaned} tarandı (${refreshed.length} oyun bulundu).`);
  };

  const handleRegisterCustom = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!customName.trim() || !customPath.trim()) {
      onNotify("error", "Eksik Bilgi", "Oyun adı ve config yolunu gir.");
      return;
    }
    try {
      const added = await api.registerCustomGame(customName.trim(), customPath.trim());
      onGamesUpdated([added, ...games]);
      setSelectedGame(added);
      setCustomName("");
      setCustomPath("");
      setAddMode("none");
      onNotify("success", "Oyun Eklendi", `${added.name} optimizasyona hazır.`);
    } catch (err) {
      onNotify("error", "Eklenemedi", String(err));
    }
  };

  const handleSyncLudusavi = async () => {
    setSyncingLudusavi(true);
    try {
      const st = await api.syncLudusaviManifest();
      setLudusaviStatus(st);
      const refreshed = await api.scanGames();
      onGamesUpdated(refreshed);
      onNotify("success", "Config Haritası Güncellendi", st.message);
    } catch (e) {
      onNotify("error", "Senkronizasyon Hatası", String(e));
    } finally {
      setSyncingLudusavi(false);
    }
  };

  const handleOverrideSetting = async (key: string, newVal: string) => {
    const nextChanges = editedChanges.map((ch) => {
      if (ch.key !== key) return ch;
      const opt = ch.availableLevels.find((l) => l.value === newVal);
      return {
        ...ch,
        recommendedValue: newVal,
        recommendedLabel: opt ? opt.label : newVal,
      };
    });
    setEditedChanges(nextChanges);
    if (plan) {
      try {
        const recalc = await api.recalculateOptimizationPlan(plan, nextChanges);
        setPlan(recalc);
        setEditedChanges(recalc.changes);
      } catch {}
    }
  };

  const handleApply = async () => {
    if (!selectedGame || !plan) return;
    setApplying(true);
    try {
      const res = await api.applyOptimizationPlan(
        selectedGame,
        plan.targetMode,
        editedChanges
      );
      if (res.success) {
        onNotify("success", `${selectedGame.name} Optimize Edildi`, res.message);
        setDiffPreview(null);
        onSnapshotCreated();
        const refreshed = await api.scanGames();
        onGamesUpdated(refreshed);
        const found = refreshed.find((g) => g.id === selectedGame.id);
        if (found) setSelectedGame(found);
      } else {
        onNotify("error", "Uygulanamadı", res.message);
      }
    } catch (e) {
      onNotify("error", "Hata", String(e));
    } finally {
      setApplying(false);
    }
  };

  const handleRestoreOriginal = async () => {
    if (!selectedGame) return;
    setRestoringOriginal(true);
    try {
      const msg = await api.restoreGameOriginal(selectedGame.id);
      onNotify(
        "success",
        lang === "en" ? "Restored Unoptimized Original" : "Optimize Edilmemiş Hâline Dönüldü",
        msg
      );
      const refreshed = await api.scanGames();
      onGamesUpdated(refreshed);
      const found = refreshed.find((g) => g.id === selectedGame.id);
      if (found) setSelectedGame(found);
      onSnapshotCreated();
    } catch (e) {
      onNotify("error", lang === "en" ? "Restore Failed" : "Geri Alma Hatası", String(e));
    } finally {
      setRestoringOriginal(false);
    }
  };

  const handlePreviewDiff = async () => {
    if (!selectedGame || !plan) return;
    setLoadingDiff(true);
    try {
      const diff = await api.previewConfigDiff(selectedGame, editedChanges);
      setDiffPreview(diff);
    } catch (e) {
      onNotify("error", "Diff Hatası", String(e));
    } finally {
      setLoadingDiff(false);
    }
  };

  const handleToggleCloudLock = async () => {
    const cfg = selectedGame?.configFile;
    if (!selectedGame || !cfg) return;
    setTogglingLock(true);
    try {
      const nextLocked = !cfg.readOnlyLocked;
      await api.setConfigLock(cfg.path, nextLocked);
      const refreshed = await api.scanGames();
      onGamesUpdated(refreshed);
      const updated = refreshed.find((g) => g.id === selectedGame.id);
      if (updated) setSelectedGame(updated);
      onNotify(
        "success",
        nextLocked ? "Steam Cloud Kalkanı Açıldı" : "Kilit Kaldırıldı"
      );
    } catch (e) {
      onNotify("error", "Kilit Hatası", String(e));
    } finally {
      setTogglingLock(false);
    }
  };

  const handleApplyUeTweaks = async () => {
    if (!selectedGame || !uePlan?.engineIniPath) return;
    setApplyingUe(true);
    try {
      const res = await api.applyUeTuner(selectedGame, uePlan.engineIniPath, uePlan.tweaks);
      if (res.success) {
        onNotify("success", "Engine.ini Uygulandı", res.message);
        onSnapshotCreated();
        const refreshedUe = await api.getUeTunerPlan(selectedGame);
        setUePlan(refreshedUe);
      } else {
        onNotify("error", "Engine.ini Hatası", res.message);
      }
    } finally {
      setApplyingUe(false);
    }
  };

  const handleExportShareCode = async () => {
    if (!selectedGame || !plan) return;
    try {
      const code = await api.exportShareCode(
        selectedGame.name,
        selectedGame.profileKey,
        plan.targetMode,
        editedChanges
      );
      await navigator.clipboard.writeText(code);
      onNotify("success", "Paylaşım Kodu Kopyalandı", "FF5 kodunu arkadaşlarına yapıştırabilirsin.");
    } catch (e) {
      onNotify("error", "Kod Hatası", String(e));
    }
  };

  const handleImportShareCode = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!importCodeText.trim() || !plan) return;
    try {
      const imported = await api.importShareCode(importCodeText.trim());
      const nextChanges = editedChanges.map((ch) => {
        const val = imported.settings[ch.key];
        if (val === undefined) return ch;
        const opt = ch.availableLevels.find((l) => l.value === val);
        return { ...ch, recommendedValue: val, recommendedLabel: opt ? opt.label : val };
      });
      const recalc = await api.recalculateOptimizationPlan(plan, nextChanges);
      setPlan(recalc);
      setEditedChanges(recalc.changes);
      setImportCodeText("");
      onNotify("success", `Profil Yüklendi (${imported.gameName})`, `Kaynak: ${imported.gpuHint}`);
    } catch (err) {
      onNotify("error", "Geçersiz Kod", String(err));
    }
  };

  const handleAskAi = async (promptOverride?: string) => {
    const q = (promptOverride ?? aiQuestion).trim();
    if (!q) return;
    setAiLoading(true);
    try {
      const res = await api.askAi(q, selectedGame, plan, latestBottleneck, [], lang);
      setAiAdvice(res);
      if (!promptOverride) setAiQuestion("");
    } finally {
      setAiLoading(false);
    }
  };

  const handleBulkOptimizeAll = async () => {
    setBulkBusy("optimize");
    try {
      const res = await api.optimizeAllGames(bulkMode, latestBottleneck);
      onNotify(
        res.succeeded > 0 ? "success" : "info",
        lang === "en" ? "Bulk Game Optimization" : "Toplu Oyun Optimizasyonu",
        res.message
      );
      const refreshed = await api.scanGames();
      onGamesUpdated(refreshed);
      onSnapshotCreated();
    } catch (e) {
      onNotify("error", lang === "en" ? "Bulk Optimize Failed" : "Toplu Optimize Hatası", String(e));
    } finally {
      setBulkBusy(null);
    }
  };

  const handleBulkRestoreAll = async () => {
    setBulkBusy("restore");
    try {
      const res = await api.restoreAllGamesOriginal();
      onNotify(
        res.succeeded > 0 ? "success" : "info",
        lang === "en" ? "Restored All Originals" : "Tüm Oyunlar Orijinale Döndü",
        res.message
      );
      const refreshed = await api.scanGames();
      onGamesUpdated(refreshed);
      onSnapshotCreated();
    } catch (e) {
      onNotify("error", lang === "en" ? "Bulk Restore Failed" : "Toplu Geri Alma Hatası", String(e));
    } finally {
      setBulkBusy(null);
    }
  };

  // =========================================================================
  // VIEW A: CALM VISUAL COVER-ART GAMES HOME GRID
  // =========================================================================
  if (!selectedGame) {
    const activeList = catalogMode === "installed" ? games : CATALOG_PRESETS;
    const filtered = activeList.filter((g) =>
      g.name.toLowerCase().includes(searchQuery.trim().toLowerCase())
    );
    const autoEligibleCount = games.filter((g) => g.configFile?.exists).length;
    const optimizedGamesCount = new Set(snapshots.map((s) => s.gameId)).size;

    return (
      <div className="space-y-6 pb-8">
        {/* Clean Header */}
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 className="text-2xl font-semibold tracking-tight text-[#f1f3f5]">
              {t(lang, "gamesTitle")}
            </h1>
            <p className="text-sm text-zinc-400 mt-1">
              {t(lang, "gamesSubtitle")}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              onClick={() => setAddMode(addMode === "folder" ? "none" : "folder")}
              className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-2 cursor-pointer"
            >
              <FolderPlus className="w-4 h-4 text-sky-400" />
              {t(lang, "addFolder")}
            </button>
            <button
              onClick={() => setAddMode(addMode === "custom" ? "none" : "custom")}
              className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-2 cursor-pointer"
            >
              <Plus className="w-4 h-4 text-zinc-300" />
              {t(lang, "manualConfig")}
            </button>
            <button
              onClick={handleSyncLudusavi}
              disabled={syncingLudusavi}
              className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-2 cursor-pointer disabled:opacity-50"
            >
              <Database className="w-4 h-4 text-zinc-400" />
              {syncingLudusavi
                ? t(lang, "syncing")
                : ludusaviStatus?.synced
                ? `${ludusaviStatus.gamesIndexed.toLocaleString()} ${t(lang, "gamesMapCount")}`
                : t(lang, "configMapBtn")}
            </button>
          </div>
        </div>

        {/* 1-Click Bulk Optimize All / Restore All Bar */}
        {autoEligibleCount > 0 && (
          <div className="ff-card px-4 py-3 flex flex-wrap items-center justify-between gap-3 border-sky-400/20">
            <div className="flex items-center gap-2.5 text-xs">
              <Zap className="w-4 h-4 text-sky-400 shrink-0" />
              <span className="text-zinc-200 font-medium">
                {lang === "en"
                  ? `1-Click Bulk Action (${autoEligibleCount} auto-optimizable games)`
                  : `Tek Tıkla Toplu İşlem (${autoEligibleCount} oyun otomatik optimize edilebilir)`}
              </span>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <select
                value={bulkMode}
                onChange={(e) =>
                  setBulkMode(e.target.value as "balanced" | "competitive" | "silent")
                }
                className="px-2.5 py-1.5 rounded-lg text-xs bg-[#12141a] border border-white/10 text-zinc-200 focus:outline-none focus:border-sky-400/50 cursor-pointer"
              >
                <option value="balanced">
                  {lang === "en" ? "Balanced (Recommended)" : "Dengeli (Önerilen)"}
                </option>
                <option value="competitive">
                  {lang === "en" ? "Max FPS (Competitive)" : "Maks FPS (Rekabetçi)"}
                </option>
                <option value="silent">
                  {lang === "en" ? "Quiet & Cool" : "Sessiz & Serin"}
                </option>
              </select>

              <button
                type="button"
                disabled={bulkBusy !== null}
                onClick={handleBulkOptimizeAll}
                className="ff-btn-primary px-3.5 py-1.5 rounded-lg text-xs inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
              >
                <Sparkles className="w-3.5 h-3.5" />
                {bulkBusy === "optimize"
                  ? lang === "en"
                    ? "Optimizing..."
                    : "Optimize Ediliyor..."
                  : lang === "en"
                  ? "Optimize All Games"
                  : "Tüm Oyunları Optimize Et"}
              </button>

              {optimizedGamesCount > 0 && (
                <button
                  type="button"
                  disabled={bulkBusy !== null}
                  onClick={handleBulkRestoreAll}
                  className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
                >
                  <RotateCcw className="w-3.5 h-3.5 text-amber-300" />
                  {bulkBusy === "restore"
                    ? lang === "en"
                      ? "Restoring..."
                      : "Geri Alınıyor..."
                    : lang === "en"
                    ? `Restore All (${optimizedGamesCount})`
                    : `Hepsini Geri Al (${optimizedGamesCount})`}
                </button>
              )}
            </div>
          </div>
        )}

        {/* Add Folder / Custom Config Drawer */}
        <AnimatePresence>
          {addMode === "folder" && (
            <motion.form
              initial={{ opacity: 0, y: -6 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -6 }}
              onSubmit={handleAddScanFolder}
              className="ff-card p-4 flex flex-wrap items-center gap-3"
            >
              <input
                type="text"
                value={newFolderPath}
                onChange={(e) => setNewFolderPath(e.target.value)}
                placeholder={t(lang, "folderPlaceholder")}
                className="flex-1 min-w-[260px] px-3.5 py-2.5 text-sm rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/60"
              />
              <button
                type="submit"
                className="ff-btn-primary px-5 py-2.5 rounded-xl text-sm cursor-pointer"
              >
                {t(lang, "scanFolderBtn")}
              </button>
              <button
                type="button"
                onClick={() => setAddMode("none")}
                className="p-2 text-zinc-400 hover:text-white cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </motion.form>
          )}
          {addMode === "custom" && (
            <motion.form
              initial={{ opacity: 0, y: -6 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -6 }}
              onSubmit={handleRegisterCustom}
              className="ff-card p-4 flex flex-wrap items-center gap-3"
            >
              <input
                type="text"
                value={customName}
                onChange={(e) => setCustomName(e.target.value)}
                placeholder={t(lang, "gameNamePlaceholder")}
                className="w-56 px-3.5 py-2.5 text-sm rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/60"
              />
              <input
                type="text"
                value={customPath}
                onChange={(e) => setCustomPath(e.target.value)}
                placeholder={t(lang, "configPathPlaceholder")}
                className="flex-1 min-w-[240px] px-3.5 py-2.5 text-sm rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/60"
              />
              <button
                type="submit"
                className="ff-btn-primary px-5 py-2.5 rounded-xl text-sm cursor-pointer"
              >
                {t(lang, "addBtn")}
              </button>
              <button
                type="button"
                onClick={() => setAddMode("none")}
                className="p-2 text-zinc-400 hover:text-white cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </motion.form>
          )}
        </AnimatePresence>

        {/* Filter & Search Bar */}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="inline-flex p-1 rounded-xl bg-[#181b22] border border-white/[0.06]">
            <button
              onClick={() => setCatalogMode("installed")}
              className={`px-4 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer ${
                catalogMode === "installed"
                  ? "bg-[#262b36] text-white"
                  : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {t(lang, "installedGamesTab")} ({games.length})
            </button>
            <button
              onClick={() => setCatalogMode("catalog")}
              className={`px-4 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer ${
                catalogMode === "catalog"
                  ? "bg-[#262b36] text-white"
                  : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {t(lang, "catalogTab")} ({CATALOG_PRESETS.length})
            </button>
          </div>

          <div className="relative w-full sm:w-72">
            <Search className="w-4 h-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder={t(lang, "searchGamesPlaceholder")}
              className="w-full pl-10 pr-4 py-2 text-sm rounded-xl bg-[#181b22] border border-white/[0.07] text-white placeholder-zinc-500 focus:outline-none focus:border-sky-400/50"
            />
          </div>
        </div>

        {/* Visual Cover-Art Game Grid */}
        {filtered.length === 0 ? (
          <div className="ff-card p-12 text-center space-y-3">
            <Gamepad2 className="w-10 h-10 text-zinc-500 mx-auto" />
            <h3 className="text-base font-medium text-white">
              {t(lang, "noGamesFound")}
            </h3>
            <p className="text-sm text-zinc-400 max-w-md mx-auto">
              {t(lang, "noGamesDesc")}
            </p>
          </div>
        ) : (
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
            {filtered.map((g) => {
              const isOptimized = snapshots.some((s) => s.gameId === g.id);
              const hasConfig = Boolean(g.configFile?.exists);
              return (
                <button
                  key={g.id}
                  onClick={() => setSelectedGame(g)}
                  className="group ff-card ff-card-interactive overflow-hidden text-left cursor-pointer flex flex-col"
                >
                  {/* 16:9 Cover Artwork */}
                  <div className="relative aspect-[16/9] w-full overflow-hidden bg-[#14171f]">
                    <GameCoverImage
                      game={g}
                      className="transition-transform duration-300 group-hover:scale-[1.03]"
                    />
                    <div className="absolute inset-0 bg-gradient-to-t from-[#1a1d24] via-transparent to-transparent opacity-80" />
                    <span className="absolute top-2.5 left-2.5 text-[11px] font-medium px-2.5 py-0.5 rounded-md bg-black/60 backdrop-blur-sm text-zinc-200 border border-white/10">
                      {g.store === "Katalog" ? t(lang, "catalogStoreLabel") : g.store}
                    </span>
                    {isOptimized && (
                      <span className="absolute top-2.5 right-2.5 text-[11px] font-medium px-2 py-0.5 rounded-md bg-emerald-500/20 backdrop-blur-sm text-emerald-300 border border-emerald-400/30 flex items-center gap-1">
                        <Check className="w-3 h-3" /> {t(lang, "optimizedBadge")}
                      </span>
                    )}
                  </div>

                  {/* Clean Card Body */}
                  <div className="p-4 flex-1 flex flex-col justify-between gap-3">
                    <div>
                      <h3 className="text-[15px] font-semibold text-[#f1f3f5] truncate group-hover:text-sky-300 transition-colors">
                        {g.name}
                      </h3>
                      <p className="text-xs text-zinc-400 mt-0.5 truncate">
                        {g.engine}
                      </p>
                    </div>

                    <div className="flex items-center justify-between pt-2 border-t border-white/[0.06] text-xs">
                      <span
                        className={
                          hasConfig ? "text-emerald-400 font-medium" : "text-zinc-400"
                        }
                      >
                        {hasConfig ? t(lang, "autoReady") : t(lang, "guideMode")}
                      </span>
                      <span className="text-sky-400 font-medium group-hover:translate-x-0.5 transition-transform">
                        {t(lang, "inspectAction")}
                      </span>
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        )}
      </div>
    );
  }

  // =========================================================================
  // VIEW B: CALM FOCUSED GAME DETAIL & 1-CLICK OPTIMIZER
  // =========================================================================
  const hasOriginalBackup = snapshots.some((s) => s.gameId === selectedGame.id);
  const modifiedCount = editedChanges.filter(
    (c) => c.currentValue !== c.recommendedValue
  ).length;

  return (
    <div className="space-y-5 pb-10 max-w-[1060px] mx-auto">
      {/* Top Back Button */}
      <button
        onClick={() => {
          setSelectedGame(null);
          setShowAdvanced(false);
        }}
        className="inline-flex items-center gap-2 text-sm text-zinc-400 hover:text-white transition cursor-pointer"
      >
        <ArrowLeft className="w-4 h-4" />
        {t(lang, "backToGames")}
      </button>

      {/* Cinematic Calm Game Hero Card */}
      <div className="ff-card overflow-hidden relative">
        <div className="grid grid-cols-1 md:grid-cols-12">
          {/* Cover Art Preview */}
          <div className="md:col-span-4 aspect-[16/9] md:aspect-auto bg-[#14171f] relative min-h-[170px]">
            <GameCoverImage game={selectedGame} />
          </div>

          {/* Title + 1-Click Primary Action */}
          <div className="md:col-span-8 p-6 flex flex-col justify-between gap-5">
            <div className="space-y-1.5">
              <div className="flex flex-wrap items-center gap-2 text-xs text-zinc-400">
                <span>
                  {selectedGame.store === "Katalog"
                    ? t(lang, "catalogStoreLabel")
                    : selectedGame.store}
                </span>
                <span>·</span>
                <span>{selectedGame.engine}</span>
                {selectedGame.antiCheat && (
                  <>
                    <span>·</span>
                    <span className="text-emerald-400">
                      {selectedGame.antiCheat} {t(lang, "safeLabel")}
                    </span>
                  </>
                )}
              </div>
              <h1 className="text-2xl font-semibold text-white tracking-tight">
                {selectedGame.name}
              </h1>
              {plan && (
                <p className="text-sm text-zinc-400 leading-relaxed">
                  {plan.upscalerRecommendation}
                </p>
              )}
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <button
                onClick={handleApply}
                disabled={!plan?.canAutoApply || applying || loadingPlan}
                className="ff-btn-primary px-6 py-2.5 rounded-xl text-sm flex items-center gap-2 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              >
                <Sparkles className="w-4 h-4" />
                {applying
                  ? t(lang, "applying")
                  : plan?.canAutoApply
                  ? `${t(lang, "optimizeBtn")} (${modifiedCount} ${t(lang, "settingsUnit")})`
                  : t(lang, "noConfigGuide")}
              </button>

              <button
                onClick={handleRestoreOriginal}
                disabled={!hasOriginalBackup || restoringOriginal}
                title={
                  hasOriginalBackup
                    ? t(lang, "restoreOriginalTooltip")
                    : t(lang, "noOriginalBackupYet")
                }
                className={`px-4 py-2.5 rounded-xl text-sm flex items-center gap-2 transition ${
                  hasOriginalBackup
                    ? "ff-btn-secondary border-amber-400/30 hover:border-amber-400/50 text-amber-200 cursor-pointer"
                    : "bg-[#14171f] border border-white/[0.06] text-zinc-500 opacity-55 cursor-not-allowed"
                }`}
              >
                <RotateCcw className={`w-4 h-4 ${restoringOriginal ? "animate-spin" : ""}`} />
                {restoringOriginal
                  ? t(lang, "restoringOriginal")
                  : t(lang, "restoreOriginalBtn")}
              </button>
            </div>
          </div>
        </div>
      </div>

      {plan && (
        <>
          {/* Calm 4-Stop Performance <-> Quality Bar */}
          <div className="ff-card p-5 space-y-5">
            <div className="grid grid-cols-2 sm:grid-cols-4 gap-2 p-1.5 rounded-xl bg-[#12141a]">
              {TARGET_MODES.map((m) => {
                const active = targetMode === m.id;
                return (
                  <button
                    key={m.id}
                    onClick={() => setTargetMode(m.id)}
                    className={`relative py-2.5 px-3 rounded-lg text-left transition cursor-pointer ${
                      active ? "text-white" : "text-zinc-400 hover:text-zinc-200"
                    }`}
                  >
                    {active && (
                      <motion.div
                        layoutId="calm-mode-pill"
                        transition={{ type: "spring", stiffness: 400, damping: 32 }}
                        className="absolute inset-0 rounded-lg bg-[#232834] border border-white/[0.08]"
                      />
                    )}
                    <div className="relative z-10">
                      <p className="text-sm font-medium">{m.label}</p>
                      <p className="text-xs text-zinc-400 mt-0.5">{m.desc}</p>
                    </div>
                  </button>
                );
              })}
            </div>

            {/* 3 Clean Summary Numbers */}
            <div className="grid grid-cols-3 gap-4 pt-1">
              <div className="ff-card-subtle p-4">
                <p className="text-xs text-zinc-400">{t(lang, "estFpsGain")}</p>
                <p className="text-2xl font-semibold tnum text-emerald-400 mt-1">
                  +{plan.estimatedFpsGainPct.toFixed(0)}%
                </p>
              </div>
              <div className="ff-card-subtle p-4">
                <p className="text-xs text-zinc-400">{t(lang, "visualRetention")}</p>
                <p className="text-2xl font-semibold tnum text-[#f1f3f5] mt-1">
                  {plan.estimatedVisualRetentionPct.toFixed(0)}%
                </p>
              </div>
              <div className="ff-card-subtle p-4">
                <p className="text-xs text-zinc-400">{t(lang, "vramSaved")}</p>
                <p className="text-2xl font-semibold tnum text-sky-400 mt-1">
                  {plan.estimatedVramSavedMb} MB
                </p>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-zinc-400 pt-1 border-t border-white/[0.06]">
              <span>
                {t(lang, "recommendedFpsCap")}:{" "}
                <strong className="text-zinc-200">{plan.frameCapRecommendation}</strong>
              </span>
              <span>
                {t(lang, "bottleneckLabel")}:{" "}
                <strong className="text-zinc-200">{plan.predictedBottleneck}</strong>
              </span>
            </div>
          </div>

          {/* Ultra-Clean Readable Settings Table */}
          <div className="ff-card overflow-hidden">
            <div className="px-5 py-4 border-b border-white/[0.06] flex items-center justify-between">
              <h2 className="text-base font-semibold text-white">
                {t(lang, "graphicsComparison")}
              </h2>
              <span className="text-xs text-zinc-400">
                {t(lang, "manualOverrideHint")}
              </span>
            </div>

            <div className="divide-y divide-white/[0.05]">
              {editedChanges.map((ch) => {
                const changed = ch.currentValue !== ch.recommendedValue;
                return (
                  <div
                    key={ch.key}
                    className="px-5 py-3.5 flex flex-wrap items-center justify-between gap-4 hover:bg-white/[0.02] transition-colors"
                  >
                    <div className="flex-1 min-w-[240px]">
                      <p className="text-sm font-medium text-[#f1f3f5]">
                        {ch.displayName}
                      </p>
                      <p className="text-xs text-zinc-400 mt-0.5 leading-relaxed">
                        {ch.reason}
                      </p>
                    </div>

                    <div className="flex items-center gap-3 shrink-0">
                      <span className="text-xs text-zinc-500">
                        {ch.currentLabel}
                      </span>
                      <span className="text-zinc-600">→</span>
                      {ch.availableLevels.length > 0 ? (
                        <select
                          value={ch.recommendedValue}
                          onChange={(e) =>
                            handleOverrideSetting(ch.key, e.target.value)
                          }
                          className={`px-3 py-1.5 rounded-lg text-xs font-medium border cursor-pointer focus:outline-none ${
                            changed
                              ? "bg-[#1c2735] text-sky-300 border-sky-400/35"
                              : "bg-[#151820] text-zinc-200 border-white/10"
                          }`}
                        >
                          {ch.availableLevels.map((lvl) => (
                            <option
                              key={lvl.value}
                              value={lvl.value}
                              className="bg-[#181b22] text-white"
                            >
                              {lvl.label}
                            </option>
                          ))}
                        </select>
                      ) : (
                        <span className="text-xs font-medium text-sky-300">
                          {ch.recommendedLabel}
                        </span>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          {/* Collapsible Advanced Tools (Keeps main UI serene!) */}
          <div className="ff-card overflow-hidden">
            <button
              onClick={() => setShowAdvanced((v) => !v)}
              className="w-full px-5 py-4 flex items-center justify-between text-left hover:bg-white/[0.02] transition cursor-pointer"
            >
              <div>
                <h3 className="text-sm font-semibold text-white">
                  {t(lang, "advancedToolsTitle")}
                </h3>
                <p className="text-xs text-zinc-400 mt-0.5">
                  {t(lang, "advancedToolsSub")}
                </p>
              </div>
              <ChevronDown
                className={`w-5 h-5 text-zinc-400 transition-transform ${
                  showAdvanced ? "rotate-180" : ""
                }`}
              />
            </button>

            <AnimatePresence>
              {showAdvanced && (
                <motion.div
                  initial={{ height: 0, opacity: 0 }}
                  animate={{ height: "auto", opacity: 1 }}
                  exit={{ height: 0, opacity: 0 }}
                  className="overflow-hidden border-t border-white/[0.06]"
                >
                  <div className="p-5 space-y-5">
                    {/* Quick Action Strip */}
                    <div className="flex flex-wrap items-center gap-2.5">
                      {plan.canAutoApply && (
                        <button
                          onClick={handlePreviewDiff}
                          disabled={loadingDiff}
                          className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                        >
                          <Eye className="w-3.5 h-3.5 text-sky-400" />
                          {loadingDiff ? t(lang, "reading") : t(lang, "previewDiff")}
                        </button>
                      )}
                      {selectedGame.configFile && (
                        <button
                          onClick={handleToggleCloudLock}
                          disabled={togglingLock}
                          className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                        >
                          {selectedGame.configFile.readOnlyLocked ? (
                            <>
                              <Lock className="w-3.5 h-3.5 text-amber-400" />{" "}
                              {t(lang, "cloudLockOn")}
                            </>
                          ) : (
                            <>
                              <Unlock className="w-3.5 h-3.5 text-zinc-400" />{" "}
                              {t(lang, "cloudLockOff")}
                            </>
                          )}
                        </button>
                      )}
                      <button
                        onClick={handleExportShareCode}
                        className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                      >
                        <Share2 className="w-3.5 h-3.5 text-sky-400" />
                        {t(lang, "copyShareCode")}
                      </button>
                    </div>

                    {/* Import FF5 Code */}
                    <form onSubmit={handleImportShareCode} className="flex gap-2">
                      <input
                        type="text"
                        value={importCodeText}
                        onChange={(e) => setImportCodeText(e.target.value)}
                        placeholder={t(lang, "importCodePlaceholder")}
                        className="flex-1 px-3.5 py-2 text-xs font-mono rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
                      />
                      <button
                        type="submit"
                        className="ff-btn-secondary px-4 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                      >
                        <Download className="w-3.5 h-3.5" />
                        {t(lang, "loadBtn")}
                      </button>
                    </form>

                    {/* Diff Preview */}
                    {diffPreview && (
                      <div className="rounded-xl border border-white/10 bg-[#101217] p-3.5 font-mono text-xs max-h-[200px] overflow-y-auto space-y-1">
                        {diffPreview.lines.length === 0 ? (
                          <p className="text-zinc-400">{t(lang, "noDiffChanges")}</p>
                        ) : (
                          diffPreview.lines.map((ln, i) => (
                            <div
                              key={i}
                              className={`px-2 py-0.5 rounded ${
                                ln.kind === "removed"
                                  ? "bg-rose-500/15 text-rose-300"
                                  : ln.kind === "added"
                                  ? "bg-emerald-500/15 text-emerald-300"
                                  : "text-zinc-500"
                              }`}
                            >
                              {ln.kind === "removed" ? "- " : ln.kind === "added" ? "+ " : "  "}
                              {ln.text}
                            </div>
                          ))
                        )}
                      </div>
                    )}

                    {/* UE5 Engine.ini Stutter-Killer */}
                    {uePlan?.supported && (
                      <div className="ff-card-subtle p-4 space-y-3">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                          <div>
                            <h4 className="text-sm font-medium text-white flex items-center gap-2">
                              <Wrench className="w-4 h-4 text-sky-400" />
                              {t(lang, "ueStutterKiller")}
                            </h4>
                            <p className="text-xs text-zinc-400 mt-0.5">
                              {t(lang, "vramPoolLabel")}: {uePlan.recommendedPoolMb} MB ({t(lang, "dxgiBudgetLabel")}: {uePlan.vramBudgetMb} MB)
                            </p>
                          </div>
                          <button
                            onClick={handleApplyUeTweaks}
                            disabled={applyingUe}
                            className="ff-btn-primary px-4 py-2 rounded-xl text-xs cursor-pointer"
                          >
                            {applyingUe ? t(lang, "applying") : t(lang, "applyEngineIni")}
                          </button>
                        </div>
                        <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                          {uePlan.tweaks.map((tw) => (
                            <label
                              key={tw.key}
                              className="p-3 rounded-xl bg-[#12141a] border border-white/[0.06] flex items-start gap-2.5 cursor-pointer"
                            >
                              <input
                                type="checkbox"
                                checked={tw.enabled}
                                onChange={() =>
                                  setUePlan((prev) =>
                                    prev
                                      ? {
                                          ...prev,
                                          tweaks: prev.tweaks.map((x) =>
                                            x.key === tw.key ? { ...x, enabled: !x.enabled } : x
                                          ),
                                        }
                                      : prev
                                  )
                                }
                                className="mt-1 accent-sky-400"
                              />
                              <div>
                                <p className="text-xs font-medium text-white">{tw.title}</p>
                                <p className="text-xs text-zinc-400 mt-0.5">{tw.description}</p>
                              </div>
                            </label>
                          ))}
                        </div>
                      </div>
                    )}

                    {/* Hybrid AI Chat */}
                    <div className="ff-card-subtle p-4 space-y-3">
                      <h4 className="text-sm font-medium text-white flex items-center gap-2">
                        <Bot className="w-4 h-4 text-sky-400" />
                        {t(lang, "aiAdvisorTitle")}
                      </h4>
                      <div className="flex gap-2">
                        <input
                          type="text"
                          value={aiQuestion}
                          onChange={(e) => setAiQuestion(e.target.value)}
                          onKeyDown={(e) => e.key === "Enter" && handleAskAi()}
                          placeholder={t(lang, "aiPlaceholder")}
                          className="flex-1 px-3.5 py-2 text-xs rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
                        />
                        <button
                          onClick={() => handleAskAi()}
                          disabled={aiLoading}
                          className="ff-btn-primary px-4 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                        >
                          <Send className="w-3.5 h-3.5" />
                          {aiLoading ? "..." : t(lang, "askBtn")}
                        </button>
                      </div>
                      {aiAdvice && (
                        <div className="p-3.5 rounded-xl bg-[#12141a] border border-white/[0.08] space-y-2 text-xs text-zinc-200">
                          <p className="font-semibold text-white">{aiAdvice.headline}</p>
                          <p className="text-zinc-300 leading-relaxed whitespace-pre-line">
                            {aiAdvice.explanation}
                          </p>
                          {aiAdvice.suggestedTweaks.length > 0 && (
                            <ul className="space-y-1 pt-1 text-sky-300">
                              {aiAdvice.suggestedTweaks.map((twk, idx) => (
                                <li key={idx}>• {twk}</li>
                              ))}
                            </ul>
                          )}
                        </div>
                      )}
                    </div>
                  </div>
                </motion.div>
              )}
            </AnimatePresence>
          </div>
        </>
      )}
    </div>
  );
};
