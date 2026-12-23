import React, { useEffect, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  Cpu,
  HardDrive,
  Power,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Sparkles,
  Trash2,
  Wifi,
  Zap,
} from "lucide-react";
import type {
  BiosGuideReport,
  NetworkDiagReport,
  StartupAppEntry,
  TempCleanupTarget,
  WinBoostOverview,
} from "../types";
import { api } from "../lib/api";
import type { Lang } from "../lib/i18n";

interface PanelProps {
  lang: Lang;
  onNotify: (kind: "success" | "error" | "info", title: string, detail?: string) => void;
}

export const WinBoostAndStartupPanel: React.FC<PanelProps> = ({ lang, onNotify }) => {
  const [boost, setBoost] = useState<WinBoostOverview | null>(null);
  const [expandedWhat, setExpandedWhat] = useState<Record<string, boolean>>({});
  const [busyId, setBusyId] = useState<string | null>(null);

  const [startups, setStartups] = useState<StartupAppEntry[]>([]);
  const [temps, setTemps] = useState<TempCleanupTarget[] | null>(null);
  const [scanningTemp, setScanningTemp] = useState(false);

  const refresh = () => {
    api.getWinBoostOverview().then(setBoost).catch(() => {});
    api.listStartupApps().then(setStartups).catch(() => {});
  };

  useEffect(() => {
    refresh();
  }, []);

  const handleToggleTweak = async (id: string, enable: boolean) => {
    setBusyId(id);
    try {
      const updated = await api.toggleWinBoostTweak(id, enable);
      setBoost(updated);
      onNotify(
        "success",
        enable
          ? lang === "en"
            ? "Tweak Applied"
            : "Ayar Uygulandı"
          : lang === "en"
          ? "Reverted to Default"
          : "Varsayılana Döndürüldü"
      );
    } catch (e) {
      onNotify("error", lang === "en" ? "Tweak Error" : "Ayar Hatası", String(e));
    } finally {
      setBusyId(null);
    }
  };

  const handleApplyAll = async () => {
    setBusyId("all");
    try {
      const updated = await api.applyAllSafeBoosts();
      setBoost(updated);
      onNotify(
        "success",
        lang === "en" ? "All Safe Windows Boosts Applied" : "Tüm Güvenli Windows Ayarları Uygulandı",
        lang === "en"
          ? "Every change is logged on the timeline below for 1-click undo."
          : "Her değişiklik tek tıkla geri alınabilmek üzere zaman çizelgesine kaydedildi."
      );
    } finally {
      setBusyId(null);
    }
  };

  const handleToggleStartup = async (name: string, nextEnabled: boolean) => {
    try {
      const updated = await api.setStartupAppEnabled(name, nextEnabled);
      setStartups(updated);
      onNotify(
        "success",
        nextEnabled
          ? `${name} ${lang === "en" ? "Re-enabled" : "Tekrar Açıldı"}`
          : `${name} ${lang === "en" ? "Disabled on Boot" : "Başlangıçtan Kaldırıldı"}`
      );
    } catch (e) {
      onNotify("error", "Startup Hatası", String(e));
    }
  };

  const handleScanTemps = async () => {
    setScanningTemp(true);
    try {
      setTemps(await api.scanTempCleanup());
    } finally {
      setScanningTemp(false);
    }
  };

  const handlePurgeTemp = async (id: string) => {
    const res = await api.purgeTempCleanup(id);
    onNotify("success", lang === "en" ? "Temp Cleaned" : "Temizlik Tamamlandı", res.message);
    setTemps(await api.scanTempCleanup());
  };

  return (
    <div className="space-y-5">
      {/* Transparent Windows Boost Card */}
      <div className="ff-card p-6 space-y-4">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="max-w-2xl">
            <h2 className="text-base font-semibold text-white flex items-center gap-2">
              <Zap className="w-4 h-4 text-sky-400" />
              {lang === "en"
                ? "Safe Transparent Windows Gaming Boost (100% Free & Reversible)"
                : "Şeffaf & Güvenli Windows Oyun Boost (%100 Ücretsiz & Geri Alınabilir)"}
            </h2>
            <p className="text-xs text-zinc-400 mt-1 leading-relaxed">
              {lang === "en"
                ? 'Inspect exact registry keys via "What changes?" before applying. Every tweak is logged on your timeline for 1-click individual rollback.'
                : 'Her ayarın yanında "Ne değişir?" önizlemesi bulunur. Tüm değişiklikler zaman çizelgesine işlenir ve tek tek orijinal değerine döner.'}
            </p>
          </div>
          <button
            onClick={handleApplyAll}
            disabled={busyId !== null}
            className="ff-btn-primary px-4 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
          >
            <Sparkles className="w-3.5 h-3.5" />
            {lang === "en" ? "Apply All Safe Boosts" : "Tüm Güvenli Ayarları Uygula"}
          </button>
        </div>

        {/* Security Guarantee Strip */}
        <div className="p-3 rounded-xl bg-emerald-500/10 border border-emerald-400/25 flex items-center gap-2.5 text-xs text-emerald-300">
          <ShieldCheck className="w-4 h-4 shrink-0" />
          <span>
            {boost?.securityGuarantee ??
              "FrameForge ASLA Windows Defender, Bellek Bütünlüğü (HVCI) veya Spectre korumalarını kapatmaz."}
          </span>
        </div>

        {/* Tweak List */}
        {boost && (
          <div className="divide-y divide-white/[0.06] border border-white/[0.06] rounded-xl overflow-hidden">
            {boost.tweaks.map((tw) => {
              const isOpen = Boolean(expandedWhat[tw.id]);
              return (
                <div key={tw.id} className="p-4 bg-[#151821] space-y-2.5">
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div className="flex-1 min-w-[250px] space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-sm font-medium text-white">{tw.title}</span>
                        <span className="text-[10px] px-2 py-0.5 rounded-md bg-white/[0.06] text-zinc-400">
                          {tw.category}
                        </span>
                        {tw.isApplied && (
                          <span className="text-[10px] px-2 py-0.5 rounded-md bg-emerald-500/15 text-emerald-300 border border-emerald-400/25">
                            {lang === "en" ? "Optimal" : "Uygulandı"}
                          </span>
                        )}
                      </div>
                      <p className="text-xs text-zinc-400 leading-relaxed">{tw.summary}</p>
                      <button
                        type="button"
                        onClick={() =>
                          setExpandedWhat((prev) => ({ ...prev, [tw.id]: !prev[tw.id] }))
                        }
                        className="text-[11px] text-sky-400 hover:text-sky-300 inline-flex items-center gap-1 cursor-pointer pt-0.5"
                      >
                        <ChevronDown
                          className={`w-3 h-3 transition-transform ${isOpen ? "rotate-180" : ""}`}
                        />
                        {lang === "en" ? "What changes?" : "Ne değişir?"}
                      </button>
                    </div>

                    <div className="flex items-center gap-2.5 shrink-0">
                      <span className="text-xs font-mono text-zinc-400">
                        {tw.currentValue}
                      </span>
                      <button
                        type="button"
                        disabled={busyId !== null}
                        onClick={() => handleToggleTweak(tw.id, !tw.isApplied)}
                        className={`px-3.5 py-1.5 rounded-lg text-xs font-medium cursor-pointer transition disabled:opacity-40 ${
                          tw.isApplied
                            ? "ff-btn-secondary text-zinc-300"
                            : "ff-btn-primary"
                        }`}
                      >
                        {tw.isApplied
                          ? lang === "en"
                            ? "Revert"
                            : "Geri Al"
                          : lang === "en"
                          ? "Apply"
                          : "Uygula"}
                      </button>
                    </div>
                  </div>

                  {isOpen && (
                    <div className="p-2.5 rounded-lg bg-[#0f1219] border border-white/[0.06] text-[11px] font-mono text-zinc-300">
                      {tw.whatChanges}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}

        {/* Per-Setting Rollback Timeline */}
        {boost && boost.timeline.length > 0 && (
          <div className="space-y-2 pt-2">
            <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
              {lang === "en" ? "Change Rollback Timeline" : "Tek Tek Geri Alma Zaman Çizelgesi"}
            </h3>
            <div className="space-y-1.5 max-h-[180px] overflow-y-auto">
              {boost.timeline.slice(0, 8).map((entry) => (
                <div
                  key={entry.id}
                  className="px-3.5 py-2 rounded-xl bg-[#13161e] border border-white/[0.05] flex flex-wrap items-center justify-between gap-2 text-xs"
                >
                  <div>
                    <span className="text-white font-medium">{entry.title}</span>
                    <span className="text-zinc-400 ml-2 font-mono">
                      {entry.previousValue} → {entry.newValue}
                    </span>
                  </div>
                  <div className="flex items-center gap-2.5">
                    <span className="text-[11px] text-zinc-500">
                      {new Date(entry.appliedAt).toLocaleTimeString()}
                    </span>
                    <button
                      type="button"
                      onClick={() => handleToggleTweak(entry.tweakId, false)}
                      className="text-sky-400 hover:text-sky-300 inline-flex items-center gap-1 cursor-pointer"
                    >
                      <RotateCcw className="w-3 h-3" />
                      {lang === "en" ? "Undo" : "Geri Al"}
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* Startup Manager & Safe Temp Cleaner */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {/* Startup Apps */}
        <div className="ff-card p-5 space-y-4">
          <div className="flex items-center justify-between">
            <div>
              <h3 className="text-sm font-semibold text-white flex items-center gap-2">
                <Power className="w-4 h-4 text-sky-400" />
                {lang === "en" ? "Startup Apps Manager" : "Başlangıç Uygulamaları Yöneticisi"}
              </h3>
              <p className="text-xs text-zinc-400 mt-0.5">
                {lang === "en"
                  ? "Disable unnecessary boot bloatware (1-click reversible)."
                  : "Windows açılışında RAM yiyen gereksiz uygulamaları güvenle kapat/aç."}
              </p>
            </div>
            <button
              onClick={refresh}
              className="ff-btn-secondary p-2 rounded-lg text-xs cursor-pointer"
            >
              <RefreshCw className="w-3.5 h-3.5 text-zinc-400" />
            </button>
          </div>

          {startups.length === 0 ? (
            <p className="text-xs text-zinc-500 py-6 text-center">
              {lang === "en" ? "No user startup entries found." : "Kullanıcı başlangıç kaydı bulunamadı."}
            </p>
          ) : (
            <div className="space-y-2 max-h-[300px] overflow-y-auto">
              {startups.map((st) => (
                <div
                  key={st.name}
                  className="p-3 rounded-xl bg-[#14171f] border border-white/[0.05] flex items-center justify-between gap-3"
                >
                  <div className="min-w-0">
                    <p className="text-xs font-medium text-white truncate">{st.name}</p>
                    <p className="text-[11px] text-zinc-500 truncate">{st.impactHint}</p>
                  </div>
                  <button
                    type="button"
                    onClick={() => handleToggleStartup(st.name, !st.enabled)}
                    className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer shrink-0 ${
                      st.enabled
                        ? "bg-emerald-500/15 text-emerald-300 border border-emerald-400/25"
                        : "bg-white/[0.05] text-zinc-400 border border-white/10"
                    }`}
                  >
                    {st.enabled
                      ? lang === "en"
                        ? "Enabled"
                        : "Açık"
                      : lang === "en"
                      ? "Disabled"
                      : "Kapalı"}
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Safe Temp & CrashDump Cleaner */}
        <div className="ff-card p-5 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <div>
              <h3 className="text-sm font-semibold text-white flex items-center gap-2">
                <HardDrive className="w-4 h-4 text-sky-400" />
                {lang === "en" ? "Safe Temp & CrashDump Cleaner" : "Geçici Dosya & Çökme Temizleyici"}
              </h3>
              <p className="text-xs text-zinc-400 mt-0.5">
                {lang === "en"
                  ? "Cleans %TEMP% and CrashDumps only — never touches personal files."
                  : "Yalnızca %TEMP% ve CrashDumps temizler — kişisel dosyalara dokunmaz."}
              </p>
            </div>
            <button
              onClick={handleScanTemps}
              disabled={scanningTemp}
              className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs cursor-pointer"
            >
              {scanningTemp
                ? "..."
                : lang === "en"
                ? "Scan"
                : "Tara"}
            </button>
          </div>

          {temps === null ? (
            <div className="py-10 text-center text-xs text-zinc-500 border border-dashed border-white/[0.08] rounded-xl">
              {lang === "en"
                ? 'Click "Scan" to measure reclaimable temp & crash dump files.'
                : 'Temizlenebilir geçici dosyaları ölçmek için "Tara" butonuna tıkla.'}
            </div>
          ) : (
            <div className="space-y-2.5">
              {temps.map((item) => (
                <div
                  key={item.id}
                  className="p-3.5 rounded-xl bg-[#14171f] border border-white/[0.06] flex items-center justify-between gap-3"
                >
                  <div className="min-w-0">
                    <p className="text-xs font-medium text-white truncate">{item.label}</p>
                    <p className="text-[11px] text-zinc-400 font-mono tnum mt-0.5">
                      {item.sizeMb.toFixed(1)} MB · {item.fileCount} {lang === "en" ? "files" : "dosya"}
                    </p>
                  </div>
                  <button
                    type="button"
                    onClick={() => handlePurgeTemp(item.id)}
                    disabled={item.fileCount === 0}
                    className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs inline-flex items-center gap-1 cursor-pointer disabled:opacity-40"
                  >
                    <Trash2 className="w-3 h-3 text-rose-400" />
                    {lang === "en" ? "Clean" : "Temizle"}
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export const NetworkAndBiosPanel: React.FC<PanelProps> = ({ lang, onNotify }) => {
  const [netReport, setNetReport] = useState<NetworkDiagReport | null>(null);
  const [testingNet, setTestingNet] = useState(false);
  const [bios, setBios] = useState<BiosGuideReport | null>(null);

  useEffect(() => {
    api.getBiosGuide().then(setBios).catch(() => {});
  }, []);

  const handleRunNetDiag = async () => {
    setTestingNet(true);
    try {
      const rep = await api.runNetworkDiagnostics();
      setNetReport(rep);
      onNotify("info", rep.diagnosisTitle);
    } catch (e) {
      onNotify("error", "Ağ Testi Hatası", String(e));
    } finally {
      setTestingNet(false);
    }
  };

  return (
    <div className="space-y-5">
      {/* 1. Gaming Ping, Jitter & Wi-Fi vs ISP Diagnostics */}
      <div className="ff-card p-6 space-y-5">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="max-w-2xl">
            <h2 className="text-base font-semibold text-white flex items-center gap-2">
              <Wifi className="w-4 h-4 text-sky-400" />
              {lang === "en"
                ? "Gaming Ping, Jitter & Wi-Fi vs ISP Root-Cause Lab"
                : "Oyun Ping, Jitter & Ev Ağı / ISS Tanı Laboratuvarı"}
            </h2>
            <p className="text-xs text-zinc-400 mt-1 leading-relaxed">
              {lang === "en"
                ? "Simultaneously tests your local router, ISP gateway, and EU game servers to pinpoint whether lag is your Wi-Fi or your ISP line."
                : "Ev modemini, ISS çıkışını ve Avrupa oyun sunucularını ölçerek lag'ın ev içi Wi-Fi'dan mı yoksa internet sağlayıcından mı kaynaklandığını bulur."}
            </p>
          </div>
          <button
            onClick={handleRunNetDiag}
            disabled={testingNet}
            className="ff-btn-primary px-4 py-2.5 rounded-xl text-xs flex items-center gap-2 cursor-pointer disabled:opacity-50"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${testingNet ? "animate-spin" : ""}`} />
            {testingNet
              ? lang === "en"
                ? "Measuring (~6s)..."
                : "Ölçülüyor (~6 sn)..."
              : lang === "en"
              ? "Run Ping & Jitter Test"
              : "Ping & Ağ Testini Başlat"}
          </button>
        </div>

        {netReport ? (
          <div className="space-y-4">
            <div
              className={`p-4 rounded-xl border space-y-1.5 ${
                netReport.verdict === "excellent"
                  ? "bg-emerald-500/10 border-emerald-400/30"
                  : netReport.verdict === "wifi_issue" || netReport.verdict === "isp_issue"
                  ? "bg-amber-500/10 border-amber-400/30"
                  : "bg-rose-500/10 border-rose-400/30"
              }`}
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-sm font-semibold text-white flex items-center gap-2">
                  {netReport.verdict === "excellent" ? (
                    <CheckCircle2 className="w-4 h-4 text-emerald-400" />
                  ) : (
                    <AlertTriangle className="w-4 h-4 text-amber-400" />
                  )}
                  {netReport.diagnosisTitle}
                </p>
                <span className="text-xs font-mono text-zinc-300 bg-black/25 px-2.5 py-0.5 rounded-md">
                  {netReport.connectionType} · {netReport.adapterName}
                </span>
              </div>
              <p className="text-xs text-zinc-300 leading-relaxed">{netReport.diagnosisDetail}</p>
              <p className="text-xs text-sky-300">{netReport.recommendation}</p>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
              {netReport.targets.map((tg) => (
                <div key={tg.id} className="ff-card-subtle p-4 space-y-1.5">
                  <p className="text-xs text-zinc-400 truncate">{tg.label}</p>
                  <p className="text-xl font-semibold font-mono tnum text-white">
                    {tg.avgMs !== null ? `${tg.avgMs.toFixed(1)} ms` : "Timeout"}
                  </p>
                  <p className="text-[11px] font-mono tnum text-zinc-400">
                    Jitter: {tg.jitterMs !== null ? `${tg.jitterMs.toFixed(1)}ms` : "—"} · Loss:{" "}
                    {tg.packetLossPct}%
                  </p>
                </div>
              ))}
            </div>
          </div>
        ) : (
          <div className="py-8 text-center text-xs text-zinc-500 border border-dashed border-white/[0.08] rounded-xl">
            {lang === "en"
              ? 'Click "Run Ping & Jitter Test" to diagnose your local Wi-Fi vs ISP line latency.'
              : 'Ev içi Wi-Fi mı yoksa ISS hattı mı sorunlu görmek için "Ping & Ağ Testini Başlat" butonuna tıkla.'}
          </div>
        )}
      </div>

      {/* 2. Motherboard-Specific Real BIOS & Age Guide */}
      {bios && (
        <div className="ff-card p-6 space-y-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div>
              <h2 className="text-base font-semibold text-white flex items-center gap-2">
                <Cpu className="w-4 h-4 text-sky-400" />
                {lang === "en"
                  ? `Motherboard-Specific BIOS Guide (${bios.brandFamily})`
                  : `Anakartına Özel BIOS Rehberi (${bios.brandFamily})`}
              </h2>
              <p className="text-xs text-zinc-400 mt-1">
                {bios.boardVendor} {bios.boardModel} · BIOS {bios.biosVersion} ({bios.biosReleaseDate}
                {bios.biosAgeMonths !== null
                  ? ` · ${bios.biosAgeMonths} ${lang === "en" ? "months old" : "aylık"}`
                  : ""}
                )
              </p>
            </div>
            <span className="px-3 py-1.5 rounded-xl bg-[#12151c] border border-white/[0.08] text-xs font-mono text-sky-300">
              {lang === "en" ? "BIOS Key" : "BIOS Tuşu"}: {bios.enterBiosKey}
            </span>
          </div>

          {bios.biosAgeWarning && (
            <div className="p-3.5 rounded-xl bg-amber-500/10 border border-amber-400/30 flex items-start gap-2.5 text-xs text-amber-200">
              <AlertTriangle className="w-4 h-4 text-amber-400 shrink-0 mt-0.5" />
              <span>{bios.biosAgeWarning}</span>
            </div>
          )}

          <div className="space-y-3">
            {bios.steps.map((st) => (
              <div
                key={st.title}
                className="p-4 rounded-xl bg-[#14171f] border border-white/[0.06] space-y-1.5"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <p className="text-sm font-medium text-white">{st.title}</p>
                  <span className="text-[11px] font-mono px-2.5 py-0.5 rounded-md bg-emerald-500/15 text-emerald-300 border border-emerald-400/25">
                    {st.targetValue}
                  </span>
                </div>
                <p className="text-xs font-mono text-sky-300 bg-[#0f1219] px-3 py-2 rounded-lg border border-white/[0.05]">
                  {st.menuPath}
                </p>
                <p className="text-xs text-zinc-400 leading-relaxed">{st.benefit}</p>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
