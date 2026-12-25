import React, { useEffect, useState } from "react";
import {
  Archive,
  RotateCcw,
  Bot,
  Download,
  Save,
  Sparkles,
  ExternalLink,
  Layers,
  RefreshCw,
  FolderPlus,
  Trash2,
} from "lucide-react";
import type {
  AiProviderConfig,
  AppPreferences,
  SnapshotRecord,
  UpdateCheckResult,
} from "../types";
import { api } from "../lib/api";
import { t, type Lang } from "../lib/i18n";

interface VaultAndSettingsProps {
  snapshots: SnapshotRecord[];
  prefs: AppPreferences;
  lang: Lang;
  onPrefsUpdated: (prefs: AppPreferences) => void;
  onRefreshSnapshots: () => void;
  onRescanGames: () => void;
  updateInfo: UpdateCheckResult | null;
  onUpdateChecked: (res: UpdateCheckResult) => void;
  onNotify: (kind: "success" | "error" | "info", title: string, detail?: string) => void;
}

export const VaultAndSettings: React.FC<VaultAndSettingsProps> = ({
  snapshots,
  prefs,
  lang,
  onPrefsUpdated,
  onRefreshSnapshots,
  onRescanGames,
  updateInfo,
  onUpdateChecked,
  onNotify,
}) => {
  const [aiCfg, setAiCfg] = useState<AiProviderConfig>({
    provider: "offline",
    apiKey: "",
    model: "gemini-2.5-flash",
    endpoint: "http://localhost:11434",
  });
  const [newDir, setNewDir] = useState("");
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [downloadingUpdate, setDownloadingUpdate] = useState(false);
  const [ollamaModels, setOllamaModels] = useState<string[]>([]);
  const [testingAi, setTestingAi] = useState(false);

  useEffect(() => {
    api.getAiConfig().then(setAiCfg).catch(() => {});
  }, []);

  const savePrefs = async (next: AppPreferences) => {
    onPrefsUpdated(next);
    await api.updateAppPreferences(next);
  };

  const handleAddScanDir = async (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = newDir.trim();
    if (!cleaned) return;
    const nextDirs = Array.from(new Set([...(prefs.customScanDirs || []), cleaned]));
    await savePrefs({ ...prefs, customScanDirs: nextDirs });
    setNewDir("");
    onRescanGames();
    onNotify(
      "success",
      lang === "en" ? "Scan Folder Added" : "Tarama Klasörü Eklendi",
      cleaned
    );
  };

  const handleRemoveScanDir = async (dir: string) => {
    const nextDirs = (prefs.customScanDirs || []).filter((d) => d !== dir);
    await savePrefs({ ...prefs, customScanDirs: nextDirs });
    onRescanGames();
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    try {
      const effectiveRepo = prefs.githubRepo?.trim() || "MeTheHan/FrameForge";
      const nextPrefs = { ...prefs, githubRepo: effectiveRepo };
      onPrefsUpdated(nextPrefs);
      await api.updateAppPreferences(nextPrefs);
      const res = await api.checkForUpdates(effectiveRepo);
      onUpdateChecked(res);
      onNotify(
        res.updateAvailable ? "success" : "info",
        res.updateAvailable
          ? `${lang === "en" ? "New Version" : "Yeni Sürüm"}: ${res.latestVersion}`
          : lang === "en"
          ? "Update Check"
          : "Güncelleme Kontrolü",
        res.statusMessage
      );
    } catch (e) {
      onNotify("error", lang === "en" ? "Update Error" : "Güncelleme Hatası", String(e));
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleInstallUpdate = async (url: string) => {
    setDownloadingUpdate(true);
    onNotify(
      "info",
      lang === "en" ? "Downloading Update..." : "Güncelleme İndiriliyor...",
      lang === "en"
        ? "Downloading installer from GitHub Releases and launching setup..."
        : "GitHub Releases üzerinden yeni kurulum indiriliyor ve başlatılacak..."
    );
    try {
      const msg = await api.downloadAndInstallUpdate(url);
      onNotify("success", lang === "en" ? "Update Ready" : "Güncelleme Başlatıldı", msg);
    } catch (e) {
      onNotify("error", lang === "en" ? "Download Error" : "İndirme Hatası", String(e));
    } finally {
      setDownloadingUpdate(false);
    }
  };

  const handleSaveAi = async () => {
    await api.updateAiConfig(aiCfg);
    onNotify("success", lang === "en" ? "AI Settings Saved" : "AI Ayarları Kaydedildi");
  };

  const handleDetectOllama = async () => {
    try {
      const models = await api.listOllamaModels(aiCfg.endpoint || "http://localhost:11434");
      setOllamaModels(models);
      if (models.length > 0) {
        setAiCfg((prev) => ({ ...prev, model: models[0] }));
        onNotify(
          "success",
          lang === "en" ? `Found ${models.length} Local Model(s)` : `${models.length} Lokal Model Bulundu`,
          models.join(", ")
        );
      } else {
        onNotify(
          "info",
          lang === "en" ? "Ollama Running (No Models)" : "Ollama Açık Ama Model Yok",
          "ollama pull llama3.1"
        );
      }
    } catch (e) {
      onNotify("error", "Ollama", String(e));
    }
  };

  const handleTestAi = async () => {
    setTestingAi(true);
    try {
      await api.updateAiConfig(aiCfg);
      const res = await api.askAi(
        lang === "en" ? "Audit my PC briefly" : "PC'mi kısaca analiz et",
        null,
        null,
        null,
        [],
        lang
      );
      onNotify("success", res.providerUsed, res.headline);
    } catch (e) {
      onNotify("error", lang === "en" ? "AI Test Failed" : "AI Test Hatası", String(e));
    } finally {
      setTestingAi(false);
    }
  };

  const handleRollback = async (id: string) => {
    try {
      const msg = await api.rollbackSnapshot(id);
      onNotify(
        "success",
        lang === "en" ? "Original Config Restored" : "Orijinal Ayarlar Geri Yüklendi",
        msg
      );
      onRefreshSnapshots();
    } catch (e) {
      onNotify("error", lang === "en" ? "Restore Failed" : "Geri Alma Hatası", String(e));
    }
  };

  return (
    <div className="space-y-6 pb-8 max-w-[980px] mx-auto">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#f1f3f5]">
          {t(lang, "settingsTitle")}
        </h1>
        <p className="text-sm text-zinc-400 mt-1">
          {t(lang, "settingsSubtitle")}
        </p>
      </div>

      {/* 1. Custom Game Scan Folders */}
      <div className="ff-card p-5 space-y-4">
        <div>
          <h2 className="text-sm font-semibold text-white flex items-center gap-2">
            <FolderPlus className="w-4 h-4 text-sky-400" />
            {t(lang, "customDirsTitle")}
          </h2>
          <p className="text-xs text-zinc-400 mt-0.5">
            {t(lang, "customDirsSub")}
          </p>
        </div>

        <form onSubmit={handleAddScanDir} className="flex gap-2">
          <input
            type="text"
            value={newDir}
            onChange={(e) => setNewDir(e.target.value)}
            placeholder={t(lang, "customDirPlaceholder")}
            className="flex-1 px-3.5 py-2 text-sm rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
          />
          <button
            type="submit"
            className="ff-btn-primary px-4 py-2 rounded-xl text-xs cursor-pointer"
          >
            {t(lang, "addFolder")}
          </button>
        </form>

        {(prefs.customScanDirs || []).length > 0 && (
          <div className="space-y-1.5">
            {prefs.customScanDirs.map((dir) => (
              <div
                key={dir}
                className="px-3.5 py-2 rounded-xl bg-[#14171f] border border-white/[0.06] flex items-center justify-between text-xs font-mono text-zinc-300"
              >
                <span className="truncate">{dir}</span>
                <button
                  onClick={() => handleRemoveScanDir(dir)}
                  className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* 2. SHA-256 Rollback Vault */}
      <div className="ff-card p-5 space-y-4">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-sm font-semibold text-white flex items-center gap-2">
              <Archive className="w-4 h-4 text-sky-400" />
              {t(lang, "vaultTitle")} ({snapshots.length})
            </h2>
            <p className="text-xs text-zinc-400 mt-0.5">
              {t(lang, "vaultSub")}
            </p>
          </div>
        </div>

        {snapshots.length === 0 ? (
          <p className="text-xs text-zinc-500 py-5 text-center border border-dashed border-white/[0.08] rounded-xl">
            {t(lang, "vaultEmpty")}
          </p>
        ) : (
          <div className="space-y-2">
            {snapshots.map((snap) => (
              <div
                key={snap.id}
                className="p-3.5 rounded-xl bg-[#14171f] border border-white/[0.06] flex flex-wrap items-center justify-between gap-3"
              >
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="text-sm font-medium text-white">
                      {snap.gameName}
                    </p>
                    {snap.isOriginalBaseline && (
                      <span className="text-[10px] font-semibold px-2 py-0.5 rounded-md bg-amber-500/15 text-amber-300 border border-amber-400/25">
                        {t(lang, "originalBaselineTag")}
                      </span>
                    )}
                    <span className="text-xs text-zinc-400">
                      · {snap.changesCount} {t(lang, "settingsUnit").toLowerCase()}
                    </span>
                  </div>
                  <p className="text-xs text-zinc-500 mt-0.5">
                    {new Date(snap.createdAt).toLocaleString(
                      lang === "en" ? "en-US" : "tr-TR"
                    )}
                  </p>
                </div>
                <button
                  onClick={() => handleRollback(snap.id)}
                  className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
                >
                  <RotateCcw className="w-3.5 h-3.5" />
                  {t(lang, "restoreBtn")}
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* 3. GitHub Updates + Micro-HUD */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="ff-card p-5 space-y-3.5">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-white flex items-center gap-2">
              <Sparkles className="w-4 h-4 text-sky-400" />
              {t(lang, "githubUpdaterTitle")}
            </h2>
            <span className="text-xs font-mono text-zinc-400">
              v{updateInfo?.currentVersion || "11.2.0"}
            </span>
          </div>
          <div className="flex gap-2">
            <input
              type="text"
              value={prefs.githubRepo || "MeTheHan/FrameForge"}
              onChange={(e) => onPrefsUpdated({ ...prefs, githubRepo: e.target.value })}
              onBlur={() =>
                savePrefs({
                  ...prefs,
                  githubRepo: prefs.githubRepo?.trim() || "MeTheHan/FrameForge",
                })
              }
              placeholder="https://github.com/MeTheHan/FrameForge"
              className="flex-1 px-3 py-2 text-xs font-mono rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
            />
            <button
              onClick={handleCheckUpdates}
              disabled={checkingUpdate}
              className="ff-btn-secondary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
            >
              <RefreshCw
                className={`w-3.5 h-3.5 ${checkingUpdate ? "animate-spin" : ""}`}
              />
              {t(lang, "checkBtn")}
            </button>
          </div>
          <label className="flex items-center justify-between text-xs text-zinc-300 cursor-pointer">
            <span>{t(lang, "autoCheckLabel")}</span>
            <input
              type="checkbox"
              checked={prefs.autoCheckUpdates}
              onChange={() =>
                savePrefs({ ...prefs, autoCheckUpdates: !prefs.autoCheckUpdates })
              }
              className="w-4 h-4 accent-sky-400"
            />
          </label>
          {updateInfo && (
            <div className="p-3 rounded-xl bg-[#14171f] border border-white/[0.06] text-xs text-zinc-300 space-y-2">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span>{updateInfo.statusMessage}</span>
                <div className="flex items-center gap-1.5 shrink-0">
                  {updateInfo.updateAvailable && updateInfo.downloadUrl && (
                    <button
                      disabled={downloadingUpdate}
                      onClick={() => handleInstallUpdate(updateInfo.downloadUrl!)}
                      className="ff-btn-primary px-3 py-1 rounded-lg text-xs flex items-center gap-1 cursor-pointer disabled:opacity-50"
                    >
                      {downloadingUpdate ? (
                        <RefreshCw className="w-3 h-3 animate-spin" />
                      ) : (
                        <Download className="w-3 h-3" />
                      )}
                      {downloadingUpdate
                        ? lang === "en"
                          ? "Downloading..."
                          : "İniyor..."
                        : lang === "en"
                        ? "1-Click Download & Install"
                        : "Tek Tıkla İndir & Kur"}
                    </button>
                  )}
                  {updateInfo.releasePageUrl && (
                    <button
                      onClick={() => api.openReleaseUrl(updateInfo.releasePageUrl!)}
                      className="ff-btn-secondary px-2.5 py-1 rounded-lg text-xs flex items-center gap-1 cursor-pointer"
                    >
                      <ExternalLink className="w-3 h-3 text-sky-400" />
                      Releases
                    </button>
                  )}
                </div>
              </div>
              {updateInfo.releaseTitle && (
                <p className="text-[11px] text-zinc-400">
                  {updateInfo.latestVersion}: {updateInfo.releaseTitle}
                </p>
              )}
            </div>
          )}
        </div>

        <div className="ff-card p-5 space-y-3.5">
          <h2 className="text-sm font-semibold text-white flex items-center gap-2">
            <Layers className="w-4 h-4 text-sky-400" />
            {t(lang, "hudSleepTitle")}
          </h2>
          <div className="grid grid-cols-2 gap-2">
            {[
              { id: "top-left", label: t(lang, "posTopLeft") },
              { id: "top-right", label: t(lang, "posTopRight") },
              { id: "bottom-left", label: t(lang, "posBottomLeft") },
              { id: "bottom-right", label: t(lang, "posBottomRight") },
            ].map((c) => (
              <button
                key={c.id}
                onClick={() => savePrefs({ ...prefs, hudPosition: c.id })}
                className={`py-2 rounded-xl border text-xs font-medium cursor-pointer transition ${
                  prefs.hudPosition === c.id
                    ? "bg-[#232834] border-sky-400/40 text-white"
                    : "bg-[#14171f] border-white/[0.06] text-zinc-400 hover:text-white"
                }`}
              >
                {c.label}
              </button>
            ))}
          </div>
          <div className="space-y-1">
            <div className="flex justify-between text-xs text-zinc-400">
              <span>{t(lang, "hudOpacityLabel")}</span>
              <span className="font-mono tnum">{prefs.hudOpacity}%</span>
            </div>
            <input
              type="range"
              min={60}
              max={100}
              value={prefs.hudOpacity}
              onChange={(e) =>
                savePrefs({ ...prefs, hudOpacity: Number(e.target.value) })
              }
              className="w-full accent-sky-400 cursor-pointer"
            />
          </div>
          <label className="flex items-center justify-between text-xs text-zinc-300 cursor-pointer">
            <span>{t(lang, "minimizeTrayLabel")}</span>
            <input
              type="checkbox"
              checked={prefs.minimizeToTray}
              onChange={() =>
                savePrefs({ ...prefs, minimizeToTray: !prefs.minimizeToTray })
              }
              className="w-4 h-4 accent-sky-400"
            />
          </label>
        </div>
      </div>

      {/* 4. Hybrid AI Provider (v8.0 — Gemini / OpenAI / Groq / DeepSeek / Local Ollama / Offline Core) */}
      <div className="ff-card p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-sm font-semibold text-white flex items-center gap-2">
              <Bot className="w-4 h-4 text-sky-400" />
              {t(lang, "aiEngineTitle")}
            </h2>
            <p className="text-xs text-zinc-400 mt-0.5">
              {lang === "en"
                ? "Offline Core works free with zero key. Connect Gemini, OpenAI/Groq/DeepSeek, or Local Ollama for LLM reasoning + tool actions."
                : "Offline Uzman Motoru anahtarsız ücretsiz çalışır. İstersen Gemini, OpenAI/Groq/DeepSeek veya Lokal Ollama bağlayarak LLM gücü ekleyebilirsin."}
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={handleTestAi}
              disabled={testingAi}
              className="ff-btn-secondary px-3 py-1.5 rounded-xl text-xs cursor-pointer disabled:opacity-50"
            >
              {testingAi
                ? "..."
                : lang === "en"
                ? "Test AI"
                : "Test Et"}
            </button>
            <button
              onClick={handleSaveAi}
              className="ff-btn-primary px-3.5 py-1.5 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
            >
              <Save className="w-3.5 h-3.5" />
              {t(lang, "saveBtn")}
            </button>
          </div>
        </div>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
          {[
            { id: "offline", label: t(lang, "aiOffline") },
            { id: "gemini", label: "Google Gemini" },
            { id: "openai", label: "OpenAI / Groq / DeepSeek" },
            { id: "ollama", label: t(lang, "aiOllama") },
          ].map((p) => (
            <button
              key={p.id}
              onClick={() => {
                const defaultModel =
                  p.id === "gemini"
                    ? "gemini-2.5-flash"
                    : p.id === "openai"
                    ? "gpt-4o-mini"
                    : p.id === "ollama"
                    ? "llama3.1"
                    : aiCfg.model;
                const defaultEndpoint =
                  p.id === "openai"
                    ? "https://api.openai.com/v1/chat/completions"
                    : p.id === "ollama"
                    ? "http://localhost:11434"
                    : aiCfg.endpoint;
                setAiCfg({
                  ...aiCfg,
                  provider: p.id,
                  model: defaultModel,
                  endpoint: defaultEndpoint,
                });
              }}
              className={`py-2.5 px-3 rounded-xl border text-xs font-medium cursor-pointer transition ${
                aiCfg.provider === p.id
                  ? "bg-[#232834] border-sky-400/40 text-white"
                  : "bg-[#14171f] border-white/[0.06] text-zinc-400 hover:text-white"
              }`}
            >
              {p.label}
            </button>
          ))}
        </div>

        {aiCfg.provider !== "offline" && (
          <div className="space-y-3">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              {aiCfg.provider !== "ollama" && (
                <input
                  type="password"
                  value={aiCfg.apiKey}
                  onChange={(e) => setAiCfg({ ...aiCfg, apiKey: e.target.value })}
                  placeholder={t(lang, "apiKeyPlaceholder")}
                  className="px-3.5 py-2 text-xs rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
                />
              )}
              <input
                type="text"
                value={aiCfg.model}
                onChange={(e) => setAiCfg({ ...aiCfg, model: e.target.value })}
                placeholder={t(lang, "modelNamePlaceholder")}
                className="px-3.5 py-2 text-xs rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
              />
            </div>

            {(aiCfg.provider === "openai" || aiCfg.provider === "ollama") && (
              <div className="flex flex-wrap items-center gap-2">
                <input
                  type="text"
                  value={aiCfg.endpoint}
                  onChange={(e) => setAiCfg({ ...aiCfg, endpoint: e.target.value })}
                  placeholder={
                    aiCfg.provider === "ollama"
                      ? "http://localhost:11434"
                      : "https://api.openai.com/v1/chat/completions (veya Groq/DeepSeek URL)"
                  }
                  className="flex-1 min-w-[240px] px-3.5 py-2 text-xs font-mono rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
                />
                {aiCfg.provider === "ollama" && (
                  <button
                    type="button"
                    onClick={handleDetectOllama}
                    className="ff-btn-secondary px-3 py-2 rounded-xl text-xs cursor-pointer"
                  >
                    {lang === "en" ? "Detect Models" : "Modelleri Algıla"}
                  </button>
                )}
              </div>
            )}

            {aiCfg.provider === "ollama" && ollamaModels.length > 0 && (
              <div className="flex flex-wrap gap-1.5">
                {ollamaModels.map((m) => (
                  <button
                    key={m}
                    type="button"
                    onClick={() => setAiCfg({ ...aiCfg, model: m })}
                    className={`px-2.5 py-1 rounded-lg text-xs font-mono cursor-pointer border ${
                      aiCfg.model === m
                        ? "bg-sky-400/15 border-sky-400/35 text-sky-300"
                        : "bg-[#14171f] border-white/10 text-zinc-400"
                    }`}
                  >
                    {m}
                  </button>
                ))}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
