import React, { useEffect, useState } from "react";
import {
  BookOpen,
  Check,
  Cloud,
  Copy,
  Download,
  ExternalLink,
  FolderOpen,
  GraduationCap,
  HardDrive,
  HelpCircle,
  KeyRound,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  X,
} from "lucide-react";
import type { AiProviderConfig } from "../types";
import { api } from "../lib/api";
import type { Lang } from "../lib/i18n";

interface AiBrainPickerProps {
  open: boolean;
  lang: Lang;
  currentCfg: AiProviderConfig | null;
  onClose: () => void;
  onConfigured: (cfg: AiProviderConfig) => void;
}

interface CloudOption {
  id: "gemini" | "openrouter_deepseek" | "openrouter_qwen" | "groq_qwen";
  name: string;
  badge: string;
  provider: "gemini" | "openai";
  model: string;
  endpoint: string;
  keyUrl: string;
  keyPlaceholder: string;
  diskRam: string;
  iqNoteTr: string;
  iqNoteEn: string;
}

const CLOUD_OPTIONS: CloudOption[] = [
  {
    id: "gemini",
    name: "Google Gemini 2.5 Flash",
    badge: "Ücretsiz · Önerilen",
    provider: "gemini",
    model: "gemini-2.5-flash",
    endpoint: "",
    keyUrl: "https://aistudio.google.com/apikey",
    keyPlaceholder: "AIza... (Google AI Studio Anahtarı)",
    diskRam: "0 MB Disk · 0 MB RAM",
    iqNoteTr: "Çok yüksek zeka, kusursuz Türkçe, kredi kartı gerekmez",
    iqNoteEn: "Frontier intelligence, fast JSON tools, free tier without card",
  },
  {
    id: "openrouter_deepseek",
    name: "DeepSeek-R1 (OpenRouter)",
    badge: "Ücretsiz Katman",
    provider: "openai",
    model: "deepseek/deepseek-r1:free",
    endpoint: "https://openrouter.ai/api/v1/chat/completions",
    keyUrl: "https://openrouter.ai/keys",
    keyPlaceholder: "sk-or-v1-... (OpenRouter Anahtarı)",
    diskRam: "0 MB Disk · 0 MB RAM",
    iqNoteTr: "Tam 671B DeepSeek-R1 derin akıl yürütme — bilgisayarını hiç yormaz",
    iqNoteEn: "Full 671B DeepSeek-R1 reasoning with zero local RAM/VRAM usage",
  },
  {
    id: "openrouter_qwen",
    name: "Qwen 3 235B (OpenRouter)",
    badge: "Ücretsiz Katman",
    provider: "openai",
    model: "qwen/qwen3-235b-a22b:free",
    endpoint: "https://openrouter.ai/api/v1/chat/completions",
    keyUrl: "https://openrouter.ai/keys",
    keyPlaceholder: "sk-or-v1-... (OpenRouter Anahtarı)",
    diskRam: "0 MB Disk · 0 MB RAM",
    iqNoteTr: "Dev 235B Qwen 3 — mühendislik ve Türkçe analizde zirve",
    iqNoteEn: "Massive 235B Qwen 3 — elite engineering reasoning",
  },
  {
    id: "groq_qwen",
    name: "Qwen 3 32B (Groq Ultra-Hızlı)",
    badge: "Ücretsiz · 500 tok/sn",
    provider: "openai",
    model: "qwen/qwen3-32b",
    endpoint: "https://api.groq.com/openai/v1/chat/completions",
    keyUrl: "https://console.groq.com/keys",
    keyPlaceholder: "gsk_... (Groq API Anahtarı)",
    diskRam: "0 MB Disk · 0 MB RAM",
    iqNoteTr: "Saniyenin altında yanıt veren gerçek Qwen 3 32B",
    iqNoteEn: "Sub-second real Qwen 3 32B inference",
  },
];

interface LocalCompactOption {
  model: string;
  name: string;
  size: string;
  ram: string;
  tagTr: string;
  tagEn: string;
  descTr: string;
  descEn: string;
}

const LOCAL_OPTIONS: LocalCompactOption[] = [
  {
    model: "qwen2.5:0.5b",
    name: "Qwen 2.5 0.5B (4-bit)",
    size: "~390 MB",
    ram: "~600 MB",
    tagTr: "Ultra Hafif",
    tagEn: "Ultra-Light",
    descTr: "En küçük boyut; her PC'de anında çalışır ama karmaşık akıl yürütmede basit kalır.",
    descEn: "Smallest download; runs anywhere, basic reasoning.",
  },
  {
    model: "qwen2.5:1.5b",
    name: "Qwen 2.5 1.5B (4-bit)",
    size: "~980 MB",
    ram: "~1.5 GB",
    tagTr: "1 GB Altı Favori",
    tagEn: "Best Under 1 GB",
    descTr: "1 GB altında şaşırtıcı derecede zeki! Sensör ve config verilerini rahatça anlar.",
    descEn: "Surprisingly capable under 1 GB; understands live telemetry well.",
  },
  {
    model: "deepseek-r1:1.5b",
    name: "DeepSeek-R1 1.5B (4-bit)",
    size: "~1.1 GB",
    ram: "~1.7 GB",
    tagTr: "Mini Düşünen",
    tagEn: "Mini Reasoner",
    descTr: "Sıkıştırılmış DeepSeek-R1! İnternetsiz adım adım düşünme isteyenler için.",
    descEn: "Compressed DeepSeek-R1 reasoning offline on your PC.",
  },
  {
    model: "qwen2.5:3b",
    name: "Qwen 2.5 3B (4-bit)",
    size: "~1.9 GB",
    ram: "~2.6 GB",
    tagTr: "Lokal Tatlı Nokta",
    tagEn: "Local Sweet-Spot",
    descTr: "İnternetsiz kullanım için en dengeli boyut: akıcı Türkçe + güçlü config analizi.",
    descEn: "Best offline balance of compact size, language quality & tool calling.",
  },
  {
    model: "qwen2.5:7b",
    name: "Qwen 2.5 7B (4-bit)",
    size: "~4.7 GB",
    ram: "~5.5 GB",
    tagTr: "Güçlü GPU",
    tagEn: "High-VRAM",
    descTr: "8 GB+ VRAM'li güçlü ekran kartları için masaüstü seviye lokal zeka.",
    descEn: "Desktop-grade offline intelligence for 8GB+ VRAM GPUs.",
  },
];

export const AiBrainPicker: React.FC<AiBrainPickerProps> = ({
  open,
  lang,
  currentCfg,
  onClose,
  onConfigured,
}) => {
  const [tab, setTab] = useState<"cloud" | "local" | "guide" | "train">("cloud");
  const [selectedCloud, setSelectedCloud] = useState<CloudOption>(CLOUD_OPTIONS[0]);
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [ollamaInstalled, setOllamaInstalled] = useState<boolean | null>(null);
  const [installedLocalModels, setInstalledLocalModels] = useState<string[]>([]);
  const [distilledCount, setDistilledCount] = useState<number>(0);
  const [copiedCmd, setCopiedCmd] = useState<boolean>(false);
  const [busyModel, setBusyModel] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<{ kind: "ok" | "err" | "info"; text: string } | null>(
    null
  );

  useEffect(() => {
    if (!open) return;
    api.checkOllamaInstalled().then(setOllamaInstalled).catch(() => setOllamaInstalled(false));
    api
      .listOllamaModels("http://localhost:11434")
      .then(setInstalledLocalModels)
      .catch(() => setInstalledLocalModels([]));
    api
      .getMlModel()
      .then((m) => setDistilledCount(m.distilledExamplesCount))
      .catch(() => {});
  }, [open]);

  if (!open) return null;

  const handleSaveCloud = async () => {
    if (!apiKeyInput.trim()) {
      setStatusMsg({
        kind: "err",
        text:
          lang === "en"
            ? "Please paste your free API key first (click 'Get Free Key' right next to it)."
            : "Önce ücretsiz API anahtarını yapıştır (hemen yanındaki 'Ücretsiz Anahtar Al' butonuna tıklayabilirsin).",
      });
      return;
    }
    const nextCfg: AiProviderConfig = {
      provider: selectedCloud.provider,
      apiKey: apiKeyInput.trim(),
      model: selectedCloud.model,
      endpoint: selectedCloud.endpoint,
    };
    await api.updateAiConfig(nextCfg);
    onConfigured(nextCfg);
    setApiKeyInput("");
    setStatusMsg({
      kind: "ok",
      text:
        lang === "en"
          ? `${selectedCloud.name} activated! You now have full zero-RAM neural AI.`
          : `${selectedCloud.name} aktif edildi! Artık 0 MB RAM harcayarak gerçek dev yapay zeka kullanıyorsun.`,
    });
  };

  const handleInstallLocal = async (modelId: string) => {
    setBusyModel(modelId);
    setStatusMsg({
      kind: "info",
      text:
        lang === "en"
          ? `Downloading ${modelId} via Ollama (first download takes 1–3 min depending on internet speed)...`
          : `${modelId} Ollama üzerinden indiriliyor (internet hızına göre 1–3 dk sürebilir, pencereyi kapatmadan bekleyebilirsin)...`,
    });
    try {
      const msg = await api.pullOllamaModel(modelId);
      const nextCfg: AiProviderConfig = {
        provider: "ollama",
        apiKey: "",
        model: modelId,
        endpoint: "http://localhost:11434",
      };
      onConfigured(nextCfg);
      setInstalledLocalModels((prev) => Array.from(new Set([...prev, modelId])));
      setStatusMsg({ kind: "ok", text: msg });
    } catch (e) {
      setStatusMsg({ kind: "err", text: String(e) });
    } finally {
      setBusyModel(null);
    }
  };

  const handleUseInstalledLocal = async (modelId: string) => {
    const nextCfg: AiProviderConfig = {
      provider: "ollama",
      apiKey: "",
      model: modelId,
      endpoint: "http://localhost:11434",
    };
    await api.updateAiConfig(nextCfg);
    onConfigured(nextCfg);
    setStatusMsg({
      kind: "ok",
      text:
        lang === "en"
          ? `Switched to local model: ${modelId}`
          : `Lokal modele geçildi: ${modelId}`,
    });
  };

  return (
    <div className="ff-card p-5 border-sky-400/30 space-y-4">
      {/* Header + Tabs */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-sm font-semibold text-white flex items-center gap-2">
            <Sparkles className="w-4 h-4 text-sky-400" />
            {lang === "en"
              ? "Choose Your AI Brain — Size vs Intelligence Comparison"
              : "Yapay Zeka Beynini Seç — Boyut vs Zeka Karşılaştırması"}
          </h2>
          <p className="text-xs text-zinc-400 mt-0.5">
            {lang === "en"
              ? "Pick 0 MB Free Cloud (smartest, uses zero gaming RAM) OR a compressed 4-bit offline model (~390 MB to ~4.7 GB)."
              : "İster 0 MB yer kaplayan Ücretsiz Bulut (en zeki, oyun RAM'i yemez), ister sıkıştırılmış 4-bit internetsiz mini model (~390 MB – 1.9 GB) seç."}
          </p>
        </div>

        <div className="flex items-center gap-2">
          <div className="inline-flex p-0.5 rounded-xl bg-[#12141a] border border-white/[0.07]">
            <button
              type="button"
              onClick={() => setTab("cloud")}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer flex items-center gap-1.5 transition ${
                tab === "cloud" ? "bg-[#232834] text-white" : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              <Cloud className="w-3.5 h-3.5 text-sky-400" />
              {lang === "en" ? "Free Cloud (0 MB)" : "Ücretsiz Bulut (0 MB)"}
            </button>
            <button
              type="button"
              onClick={() => setTab("local")}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer flex items-center gap-1.5 transition ${
                tab === "local" ? "bg-[#232834] text-white" : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              <HardDrive className="w-3.5 h-3.5 text-emerald-400" />
              {lang === "en" ? "Compact Offline (Q4)" : "Sıkıştırılmış Lokal"}
            </button>
            <button
              type="button"
              onClick={() => setTab("guide")}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer flex items-center gap-1.5 transition ${
                tab === "guide" ? "bg-[#232834] text-white" : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              <HelpCircle className="w-3.5 h-3.5 text-amber-300" />
              {lang === "en" ? "What is an API?" : "API Nedir?"}
            </button>
            <button
              type="button"
              onClick={() => setTab("train")}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer flex items-center gap-1.5 transition ${
                tab === "train" ? "bg-[#232834] text-white" : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              <GraduationCap className="w-3.5 h-3.5 text-sky-400" />
              {lang === "en" ? "Train Your AI (1.5B)" : "Kendi AI'ını Eğit"}
            </button>
          </div>
          <button
            onClick={onClose}
            className="p-1.5 text-zinc-400 hover:text-white cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      {/* TAB 1: FREE CLOUD MODELS (0 MB DISK / 0 MB RAM) */}
      {tab === "cloud" && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
            {CLOUD_OPTIONS.map((opt) => {
              const active = selectedCloud.id === opt.id;
              const isCurrent = currentCfg?.model === opt.model;
              return (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => {
                    setSelectedCloud(opt);
                    setStatusMsg(null);
                  }}
                  className={`p-3.5 rounded-xl border text-left transition cursor-pointer space-y-1.5 ${
                    active
                      ? "bg-[#1d2432] border-sky-400/50"
                      : "bg-[#14171f] border-white/[0.06] hover:border-white/15"
                  }`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-white">{opt.name}</span>
                    <span className="text-[10px] font-medium px-2 py-0.5 rounded-md bg-emerald-500/15 text-emerald-300 border border-emerald-400/25">
                      {isCurrent ? (lang === "en" ? "Active" : "Aktif") : opt.badge}
                    </span>
                  </div>
                  <p className="text-[11px] font-mono text-sky-300">{opt.diskRam}</p>
                  <p className="text-xs text-zinc-400 leading-relaxed">
                    {lang === "en" ? opt.iqNoteEn : opt.iqNoteTr}
                  </p>
                </button>
              );
            })}
          </div>

          <div className="p-3.5 rounded-xl bg-[#12151c] border border-white/[0.07] space-y-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
              <span className="text-zinc-300 font-medium">
                {lang === "en"
                  ? `Connect ${selectedCloud.name}:`
                  : `${selectedCloud.name} Bağla:`}
              </span>
              <button
                type="button"
                onClick={() => setTab("guide")}
                className="text-sky-400 hover:text-sky-300 underline cursor-pointer text-[11px]"
              >
                {lang === "en"
                  ? "Never used an API key before? Read 30s guide →"
                  : "API anahtarı nedir bilmiyor musun? 30 sn rehberi aç →"}
              </button>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={() => api.openReleaseUrl(selectedCloud.keyUrl)}
                className="ff-btn-secondary px-3 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer shrink-0"
              >
                <ExternalLink className="w-3.5 h-3.5 text-sky-400" />
                {lang === "en" ? "Get Free Key" : "Ücretsiz Anahtar Al"}
              </button>
              <input
                type="password"
                value={apiKeyInput}
                onChange={(e) => setApiKeyInput(e.target.value)}
                placeholder={selectedCloud.keyPlaceholder}
                className="flex-1 min-w-[220px] px-3 py-2 text-xs font-mono rounded-xl bg-[#0e1016] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
              />
              <button
                type="button"
                onClick={handleSaveCloud}
                className="ff-btn-primary px-4 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer"
              >
                <KeyRound className="w-3.5 h-3.5" />
                {lang === "en" ? "Activate" : "Bağla & Etkinleştir"}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* TAB 2: COMPACT QUANTIZED 4-BIT LOCAL MODELS (390 MB -> 4.7 GB) */}
      {tab === "local" && (
        <div className="space-y-3">
          <div className="p-3 rounded-xl bg-[#12151c] border border-white/[0.07] flex flex-wrap items-center justify-between gap-2 text-xs">
            <span className="text-zinc-300">
              {ollamaInstalled
                ? lang === "en"
                  ? "Ollama detected on your PC! Click any compact 4-bit model below to download & activate."
                  : "Bilgisayarında Ollama algılandı! Aşağıdan istediğin sıkıştırılmış 4-bit modeli tek tıkla indirip etkinleştirebilirsin."
                : lang === "en"
                ? "To run offline compressed models on your PC, install the free Ollama engine first (1-minute setup)."
                : "İnternetsiz sıkıştırılmış modelleri kendi PC'nde çalıştırmak için önce ücretsiz Ollama motorunu kurman gerekir (1 dk)."}
            </span>
            {!ollamaInstalled && (
              <button
                type="button"
                onClick={() => api.openReleaseUrl("https://ollama.com/download")}
                className="ff-btn-primary px-3 py-1.5 rounded-lg text-xs flex items-center gap-1.5 cursor-pointer shrink-0"
              >
                <ExternalLink className="w-3.5 h-3.5" />
                {lang === "en" ? "Download Ollama" : "Ollama İndir"}
              </button>
            )}
          </div>

          <div className="overflow-hidden rounded-xl border border-white/[0.07]">
            <table className="w-full text-left text-xs">
              <thead className="bg-[#12151c] text-zinc-400 border-b border-white/[0.06]">
                <tr>
                  <th className="py-2.5 px-3.5 font-medium">Model</th>
                  <th className="py-2.5 px-3 font-medium">
                    {lang === "en" ? "Disk" : "Boyut"}
                  </th>
                  <th className="py-2.5 px-3 font-medium">RAM</th>
                  <th className="py-2.5 px-3 font-medium hidden sm:table-cell">
                    {lang === "en" ? "Intelligence" : "Zeka & Kalite"}
                  </th>
                  <th className="py-2.5 px-3.5 text-right font-medium">
                    {lang === "en" ? "Action" : "İşlem"}
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/[0.05] bg-[#151821]">
                {LOCAL_OPTIONS.map((m) => {
                  const isInstalled = installedLocalModels.some((im) =>
                    im.startsWith(m.model)
                  );
                  const isActive = currentCfg?.model?.startsWith(m.model);
                  const isDownloading = busyModel === m.model;
                  return (
                    <tr key={m.model} className="hover:bg-white/[0.02]">
                      <td className="py-2.5 px-3.5">
                        <p className="font-semibold text-white">{m.name}</p>
                        <span className="text-[10px] text-sky-300">
                          {lang === "en" ? m.tagEn : m.tagTr}
                        </span>
                      </td>
                      <td className="py-2.5 px-3 font-mono tnum text-zinc-200">
                        {m.size}
                      </td>
                      <td className="py-2.5 px-3 font-mono tnum text-zinc-400">
                        {m.ram}
                      </td>
                      <td className="py-2.5 px-3 text-zinc-400 hidden sm:table-cell max-w-[280px]">
                        {lang === "en" ? m.descEn : m.descTr}
                      </td>
                      <td className="py-2.5 px-3.5 text-right">
                        {isActive ? (
                          <span className="inline-flex items-center gap-1 text-emerald-400 font-medium">
                            <Check className="w-3.5 h-3.5" />
                            {lang === "en" ? "Active" : "Aktif"}
                          </span>
                        ) : isInstalled ? (
                          <button
                            type="button"
                            onClick={() => handleUseInstalledLocal(m.model)}
                            className="ff-btn-secondary px-3 py-1 rounded-lg text-xs cursor-pointer"
                          >
                            {lang === "en" ? "Use" : "Kullan"}
                          </button>
                        ) : (
                          <button
                            type="button"
                            disabled={!ollamaInstalled || busyModel !== null}
                            onClick={() => handleInstallLocal(m.model)}
                            className="ff-btn-secondary px-3 py-1 rounded-lg text-xs inline-flex items-center gap-1 cursor-pointer disabled:opacity-40"
                          >
                            {isDownloading ? (
                              <RefreshCw className="w-3 h-3 animate-spin" />
                            ) : (
                              <Download className="w-3 h-3 text-sky-400" />
                            )}
                            {isDownloading
                              ? lang === "en"
                                ? "Pulling..."
                                : "İniyor..."
                              : lang === "en"
                              ? "Install"
                              : "İndir"}
                          </button>
                        )}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* TAB 3: BEGINNER-FRIENDLY "WHAT IS AN API KEY & HOW TO GET ONE FREE IN 30s?" GUIDE */}
      {tab === "guide" && (
        <div className="space-y-4 text-xs text-zinc-300 leading-relaxed">
          <div className="p-4 rounded-xl bg-[#12151c] border border-white/[0.07] space-y-2">
            <h3 className="text-sm font-semibold text-white flex items-center gap-2">
              <BookOpen className="w-4 h-4 text-sky-400" />
              {lang === "en"
                ? "What is an API Key? (Plain-English Explanation)"
                : "API Anahtarı Nedir? (En Basit Anlatımla)"}
            </h3>
            <p>
              {lang === "en"
                ? "Instead of downloading a giant 400 GB AI model onto your PC (which would eat your SSD and gaming RAM), an API Key is a personal free passcode that lets FrameForge talk directly to Google Gemini, DeepSeek-R1, or Qwen 3 servers."
                : "Bilgisayarına 5 GB – 400 GB arası dev yapay zeka dosyaları indirip SSD'ni ve oyun RAM'ini doldurmak yerine; API Anahtarı, FrameForge'un Google Gemini, DeepSeek-R1 veya Qwen 3 sunucularına senin adına güvenli şekilde bağlanmasını sağlayan ücretsiz kişisel şifredir."}
            </p>
            <div className="flex flex-wrap items-center gap-4 pt-1 text-[11px] text-emerald-300">
              <span className="flex items-center gap-1">
                <ShieldCheck className="w-3.5 h-3.5" />
                {lang === "en" ? "No credit card required" : "Kredi kartı gerekmez (%100 ücretsiz katman)"}
              </span>
              <span className="flex items-center gap-1">
                <ShieldCheck className="w-3.5 h-3.5" />
                {lang === "en" ? "Stored only locally on your PC" : "Anahtarın yalnızca kendi PC'nde saklanır"}
              </span>
              <span className="flex items-center gap-1">
                <ShieldCheck className="w-3.5 h-3.5" />
                {lang === "en" ? "0 MB gaming RAM/VRAM impact" : "Oyun oynarken 0 MB RAM/VRAM harcar"}
              </span>
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            {/* Step-by-step Gemini */}
            <div className="p-4 rounded-xl bg-[#14171f] border border-white/[0.07] space-y-2.5">
              <p className="font-semibold text-white">1. Google Gemini (En Kolayı)</p>
              <ol className="list-decimal list-inside space-y-1 text-zinc-400">
                <li>
                  {lang === "en"
                    ? "Open Google AI Studio with your Google account."
                    : "Google hesabınla Google AI Studio sayfasını aç."}
                </li>
                <li>
                  {lang === "en"
                    ? 'Click "Create API key" (free).'
                    : '"Create API key" butonuna tıkla (ücretsiz).'}
                </li>
                <li>
                  {lang === "en"
                    ? "Copy the code starting with AIza... and paste it in the Free Cloud tab."
                    : "AIza... ile başlayan kodu kopyalayıp Ücretsiz Bulut sekmesine yapıştır."}
                </li>
              </ol>
              <button
                type="button"
                onClick={() => api.openReleaseUrl("https://aistudio.google.com/apikey")}
                className="ff-btn-secondary w-full py-1.5 rounded-lg text-xs flex items-center justify-center gap-1.5 cursor-pointer"
              >
                <ExternalLink className="w-3 h-3 text-sky-400" />
                aistudio.google.com
              </button>
            </div>

            {/* Step-by-step OpenRouter */}
            <div className="p-4 rounded-xl bg-[#14171f] border border-white/[0.07] space-y-2.5">
              <p className="font-semibold text-white">2. DeepSeek-R1 & Qwen 3 (OpenRouter)</p>
              <ol className="list-decimal list-inside space-y-1 text-zinc-400">
                <li>
                  {lang === "en"
                    ? "Sign in free at OpenRouter.ai."
                    : "OpenRouter.ai sitesine Google/GitHub ile ücretsiz gir."}
                </li>
                <li>
                  {lang === "en"
                    ? 'Click "Create Key" (free tier works with :free models).'
                    : '"Create Key" de (ücretsiz :free modeller kredi kartı istemez).'}
                </li>
                <li>
                  {lang === "en"
                    ? "Copy sk-or-v1-... and select DeepSeek-R1 or Qwen 3 in Cloud tab."
                    : "sk-or-v1-... anahtarını yapıştırıp DeepSeek-R1 veya Qwen 3 seç!"}
                </li>
              </ol>
              <button
                type="button"
                onClick={() => api.openReleaseUrl("https://openrouter.ai/keys")}
                className="ff-btn-secondary w-full py-1.5 rounded-lg text-xs flex items-center justify-center gap-1.5 cursor-pointer"
              >
                <ExternalLink className="w-3 h-3 text-sky-400" />
                openrouter.ai/keys
              </button>
            </div>

            {/* Step-by-step Groq */}
            <div className="p-4 rounded-xl bg-[#14171f] border border-white/[0.07] space-y-2.5">
              <p className="font-semibold text-white">3. Groq (Ultra Hızlı Qwen 3)</p>
              <ol className="list-decimal list-inside space-y-1 text-zinc-400">
                <li>
                  {lang === "en"
                    ? "Sign in free at console.groq.com."
                    : "console.groq.com adresine ücretsiz giriş yap."}
                </li>
                <li>
                  {lang === "en"
                    ? 'Go to API Keys → "Create API Key".'
                    : 'API Keys menüsünden "Create API Key" oluştur.'}
                </li>
                <li>
                  {lang === "en"
                    ? "Paste gsk_... in Free Cloud tab for 500 tok/s Qwen 3 32B."
                    : "gsk_... kodunu yapıştır — saniyenin altında Qwen 3 yanıtı al!"}
                </li>
              </ol>
              <button
                type="button"
                onClick={() => api.openReleaseUrl("https://console.groq.com/keys")}
                className="ff-btn-secondary w-full py-1.5 rounded-lg text-xs flex items-center justify-center gap-1.5 cursor-pointer"
              >
                <ExternalLink className="w-3 h-3 text-sky-400" />
                console.groq.com
              </button>
            </div>
          </div>
        </div>
      )}

      {/* TAB 4: INTERACTIVE TUTORIAL — HOW TO TRAIN YOUR OWN ~950 MB FRAMEFORGE-1.5B AI */}
      {tab === "train" && (
        <div className="space-y-4 text-xs text-zinc-300 leading-relaxed">
          {/* Part 1: Automatic Self-Learning ML */}
          <div className="p-4 rounded-xl bg-[#12151c] border border-emerald-400/20 space-y-1.5">
            <h3 className="text-sm font-semibold text-white">
              {lang === "en"
                ? "Part 1: Automatic Personal ML Engine (Zero Setup)"
                : "1. Kısım: Kendi Kendini Eğiten Kişisel ML Motoru (Otomatik!)"}
            </h3>
            <p className="text-zinc-400">
              {lang === "en"
                ? "No coding needed: Run the 5s Silicon Benchmark (System Health) and save 15s game sessions (Performance). FrameForge automatically updates its local GPU/CPU/VRAM math weights specifically for your PC."
                : "Hiç kod yazmana gerek yok: Sistem Sağlığı sekmesinden 5sn Silikon Testini yap ve Performans sekmesinde 15sn oyun oturumları kaydet. FrameForge her oturumda senin bilgisayarına özel GPU/CPU/VRAM ağırlıklarını arka planda kendi kendine öğrenir."}
            </p>
          </div>

          {/* Part 2: 4-Step ~950 MB Custom Language Model Distillation Tutorial */}
          <div className="p-4 rounded-xl bg-[#14171f] border border-white/[0.07] space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-sm font-semibold text-white flex items-center gap-2">
                <GraduationCap className="w-4 h-4 text-sky-400" />
                {lang === "en"
                  ? "Part 2: Train Your Own ~950 MB Chat Model (FrameForge-1.5B) in 4 Steps"
                  : "2. Kısım: Kendi ~950 MB'lık Yapay Zekanı (FrameForge-1.5B) 4 Adımda Eğit"}
              </h3>
              <span className="text-[11px] font-mono px-2.5 py-0.5 rounded-md bg-sky-500/15 text-sky-300 border border-sky-400/25">
                {lang === "en"
                  ? `Collected Samples: ${distilledCount}`
                  : `Biriken Ders Örneği: ${distilledCount}`}
              </span>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              {/* Step 1 */}
              <div className="p-3.5 rounded-xl bg-[#11141b] border border-white/[0.06] space-y-2">
                <p className="font-semibold text-sky-300">
                  {lang === "en"
                    ? "Step 1 — Collect Teacher Examples (Distillation)"
                    : "Adım 1 — Öğretmen Modelden Ders Biriktir"}
                </p>
                <p className="text-zinc-400">
                  {lang === "en"
                    ? 'Connect free Gemini 2.5 Flash or DeepSeek-R1, ask real PC optimization questions, and click "👍 Add to 1.5B Training Set" under great answers. They save automatically to distillation_dataset.jsonl.'
                    : 'Ücretsiz Bulut sekmesinden Gemini 2.5 Flash veya DeepSeek-R1 bağla, oyun/PC soruları sor ve beğendiğin her cevabın altındaki "👍 1.5B Eğitim Setine Ekle" butonuna bas.'}
                </p>
                <button
                  type="button"
                  onClick={() => api.openDistillationFolder()}
                  className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs inline-flex items-center gap-1.5 cursor-pointer"
                >
                  <FolderOpen className="w-3.5 h-3.5 text-sky-400" />
                  {lang === "en" ? "Open Dataset Folder" : "Eğitim Dosyası Klasörünü Aç"}
                </button>
              </div>

              {/* Step 2 */}
              <div className="p-3.5 rounded-xl bg-[#11141b] border border-white/[0.06] space-y-2">
                <p className="font-semibold text-sky-300">
                  {lang === "en"
                    ? "Step 2 — Open Free Google Colab (T4 GPU)"
                    : "Adım 2 — Ücretsiz Google Colab Aç (T4 GPU)"}
                </p>
                <p className="text-zinc-400">
                  {lang === "en"
                    ? "Use Google's free cloud GPU so your own PC isn't stressed. In Colab choose: Runtime → Change runtime type → T4 GPU."
                    : "Kendi bilgisayarını yormadan Google'ın ücretsiz ekran kartını kullan: Colab'ı aç → Çalışma Zamanı → Çalışma zamanı türünü değiştir → T4 GPU seç."}
                </p>
                <button
                  type="button"
                  onClick={() => api.openReleaseUrl("https://colab.research.google.com/")}
                  className="ff-btn-secondary px-3 py-1.5 rounded-lg text-xs inline-flex items-center gap-1.5 cursor-pointer"
                >
                  <ExternalLink className="w-3.5 h-3.5 text-sky-400" />
                  colab.research.google.com
                </button>
              </div>

              {/* Step 3 */}
              <div className="p-3.5 rounded-xl bg-[#11141b] border border-white/[0.06] space-y-2">
                <div className="flex items-center justify-between gap-2">
                  <p className="font-semibold text-sky-300">
                    {lang === "en"
                      ? "Step 3 — Upload & Run Training (~10–15 min)"
                      : "Adım 3 — Yükle & Eğitimi Başlat (~10–15 dk)"}
                  </p>
                  <button
                    type="button"
                    onClick={() => {
                      navigator.clipboard.writeText(
                        "!pip install unsloth datasets trl\n!python finetune_frameforge_1_5b.py --dataset distillation_dataset.jsonl"
                      );
                      setCopiedCmd(true);
                      setTimeout(() => setCopiedCmd(false), 2000);
                    }}
                    className="text-[11px] text-sky-400 hover:text-sky-300 inline-flex items-center gap-1 cursor-pointer"
                  >
                    {copiedCmd ? <Check className="w-3 h-3" /> : <Copy className="w-3 h-3" />}
                    {copiedCmd ? (lang === "en" ? "Copied" : "Kopyalandı") : lang === "en" ? "Copy" : "Kopyala"}
                  </button>
                </div>
                <p className="text-zinc-400">
                  {lang === "en"
                    ? "Upload distillation_dataset.jsonl + training/FrameForge_1_5B_Colab_Trainer.ipynb (or finetune_frameforge_1_5b.py) and run:"
                    : "Colab'a distillation_dataset.jsonl ile projedeki training/FrameForge_1_5B_Colab_Trainer.ipynb defterini (veya .py scriptini) atıp çalıştır:"}
                </p>
                <pre className="p-2.5 rounded-lg bg-[#0b0d12] border border-white/[0.06] text-[10.5px] font-mono text-emerald-300 overflow-x-auto">
{`!pip install unsloth datasets trl
!python finetune_frameforge_1_5b.py --dataset distillation_dataset.jsonl`}
                </pre>
              </div>

              {/* Step 4 */}
              <div className="p-3.5 rounded-xl bg-[#11141b] border border-white/[0.06] space-y-2">
                <p className="font-semibold text-sky-300">
                  {lang === "en"
                    ? "Step 4 — Plug Your ~950 MB Model Into FrameForge"
                    : "Adım 4 — İnen ~950 MB Modeli FrameForge'a Tak"}
                </p>
                <p className="text-zinc-400">
                  {lang === "en"
                    ? "Colab outputs a ~950 MB 4-bit Q4_K_M .gguf file. Import it into Ollama with one line and FrameForge auto-detects your custom offline AI!"
                    : "Colab sana ~950 MB'lık sıkıştırılmış .gguf dosyasını verir. Tek satırla Ollama'ya eklediğinde FrameForge artık %100 sana ait internetsiz modeli otomatik algılar:"}
                </p>
                <pre className="p-2.5 rounded-lg bg-[#0b0d12] border border-white/[0.06] text-[10.5px] font-mono text-sky-300 overflow-x-auto">
{`ollama create frameforge-1.5b -f Modelfile`}
                </pre>
              </div>
            </div>
          </div>
        </div>
      )}

      {statusMsg && (
        <div
          className={`p-3 rounded-xl text-xs border ${
            statusMsg.kind === "ok"
              ? "bg-emerald-500/10 border-emerald-400/30 text-emerald-300"
              : statusMsg.kind === "err"
              ? "bg-rose-500/10 border-rose-400/30 text-rose-300"
              : "bg-sky-500/10 border-sky-400/30 text-sky-300"
          }`}
        >
          {statusMsg.text}
        </div>
      )}
    </div>
  );
};
