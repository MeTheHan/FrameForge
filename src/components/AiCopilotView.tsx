import React, { useEffect, useRef, useState } from "react";
import {
  Bookmark,
  Bot,
  Brain,
  Check,
  ChevronDown,
  Cpu,
  KeyRound,
  Play,
  Plus,
  Radar,
  RotateCcw,
  Send,
  Settings,
  Sparkles,
  ThumbsUp,
  Trash2,
  Wrench,
  X,
  Zap,
} from "lucide-react";
import type {
  AiAdviceResponse,
  AiChatMessage,
  AiMemoryNote,
  AiProposedAction,
  AiProviderConfig,
  BottleneckAnalysis,
  DetectedGame,
  HardwareProfile,
  SystemAuditReport,
} from "../types";
import { api } from "../lib/api";
import { AiBrainPicker } from "./AiBrainPicker";
import type { Lang } from "../lib/i18n";

interface ChatTurn {
  id: string;
  role: "user" | "assistant";
  text: string;
  response?: AiAdviceResponse;
}

interface AiCopilotViewProps {
  hw: HardwareProfile | null;
  audit: SystemAuditReport | null;
  games: DetectedGame[];
  bottleneck: BottleneckAnalysis | null;
  lang: Lang;
  onExecuteAction: (action: AiProposedAction) => Promise<boolean>;
  onOpenAiSettings: () => void;
}

export const AiCopilotView: React.FC<AiCopilotViewProps> = ({
  hw,
  audit,
  games,
  bottleneck,
  lang,
  onExecuteAction,
  onOpenAiSettings,
}) => {
  const [turns, setTurns] = useState<ChatTurn[]>([]);
  const [input, setInput] = useState("");
  const [thinking, setThinking] = useState(false);
  const [aiCfg, setAiCfg] = useState<AiProviderConfig | null>(null);
  const [memory, setMemory] = useState<AiMemoryNote[]>([]);
  const [showMemory, setShowMemory] = useState(false);
  const [newMemoryText, setNewMemoryText] = useState("");
  const [busyActionKey, setBusyActionKey] = useState<string | null>(null);
  const [doneActionKeys, setDoneActionKeys] = useState<Record<string, boolean>>({});
  const [distilledTurns, setDistilledTurns] = useState<Record<string, number>>({});
  const [expandedSteps, setExpandedSteps] = useState<Record<string, boolean>>({});

  // Full AI Brain Picker (0MB Cloud Table + Compact Q4 Local Table + Beginner API Guide)
  const [showQuickSetup, setShowQuickSetup] = useState(false);

  const scrollEndRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    api.getAiConfig().then(setAiCfg).catch(() => {});
    api.getAiMemory().then(setMemory).catch(() => {});
  }, []);

  useEffect(() => {
    scrollEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [turns, thinking]);

  const firstGameName = games[0]?.name ?? "Rocket League";

  const starterPrompts =
    lang === "en"
      ? [
          `Read ${firstGameName}'s real config file & patch hidden FPS killers`,
          "What is eating my RAM & CPU right now?",
          "Which hardware part should I upgrade first?",
          "Remember: I always prefer max smoothness and zero Motion Blur",
        ]
      : [
          `${firstGameName} config dosyasını oku ve gizli FPS törpülerini yamala`,
          "Şu an arkada en çok RAM ve CPU yiyenler neler?",
          "Bilgisayarımda hangi parçayı yükseltmeliyim?",
          "Unutma: Ben her zaman yüksek akıcılık isterim, Motion Blur sevmiyorum",
        ];

  const handleAddMemory = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newMemoryText.trim()) return;
    try {
      const updated = await api.addAiMemory("preference", newMemoryText.trim());
      setMemory(updated);
      setNewMemoryText("");
    } catch {}
  };

  const handleDeleteMemory = async (id: string) => {
    try {
      setMemory(await api.deleteAiMemory(id));
    } catch {}
  };

  const handleRunAutopilot = async () => {
    if (thinking) return;
    const label =
      lang === "en"
        ? "Run Autonomous Full-PC Auto-Pilot Inspection"
        : "Otonom Tam PC Denetimi (Auto-Pilot) Başlat";
    setTurns((prev) => [...prev, { id: `u_${Date.now()}`, role: "user", text: label }]);
    setThinking(true);
    try {
      const res = await api.runAiAutopilotAudit(bottleneck, lang);
      const turnId = `a_${Date.now()}`;
      setTurns((prev) => [
        ...prev,
        { id: turnId, role: "assistant", text: res.explanation, response: res },
      ]);
      setExpandedSteps((prev) => ({ ...prev, [turnId]: true }));
      api.getAiMemory().then(setMemory).catch(() => {});
    } catch (err) {
      setTurns((prev) => [
        ...prev,
        { id: `e_${Date.now()}`, role: "assistant", text: String(err) },
      ]);
    } finally {
      setThinking(false);
    }
  };

  const handleSend = async (overrideText?: string) => {
    const q = (overrideText ?? input).trim();
    if (!q || thinking) return;

    const userTurn: ChatTurn = {
      id: `u_${Date.now()}`,
      role: "user",
      text: q,
    };
    setTurns((prev) => [...prev, userTurn]);
    if (!overrideText) setInput("");
    setThinking(true);

    try {
      const history: AiChatMessage[] = turns.slice(-8).map((tr) => ({
        role: tr.role,
        content: tr.response
          ? `${tr.response.headline}: ${tr.response.explanation}`
          : tr.text,
      }));
      const res = await api.askAi(q, null, null, bottleneck, history, lang);
      const turnId = `a_${Date.now()}`;
      setTurns((prev) => [
        ...prev,
        {
          id: turnId,
          role: "assistant",
          text: res.explanation,
          response: res,
        },
      ]);
      setExpandedSteps((prev) => ({ ...prev, [turnId]: true }));
      if (res.learnedMemory) {
        api.getAiMemory().then(setMemory).catch(() => {});
      }
    } catch (err) {
      setTurns((prev) => [
        ...prev,
        {
          id: `e_${Date.now()}`,
          role: "assistant",
          text: String(err),
        },
      ]);
    } finally {
      setThinking(false);
    }
  };

  const handleDistillTurn = async (turnIdx: number, turn: ChatTurn) => {
    if (!turn.response) return;
    const prevUser = turns
      .slice(0, turnIdx)
      .reverse()
      .find((t) => t.role === "user");
    try {
      const count = await api.saveDistillationExample(
        prevUser?.text || "PC optimization question",
        turn.response.providerUsed,
        turn.response.headline,
        turn.response.explanation,
        turn.response.suggestedTweaks
      );
      setDistilledTurns((prev) => ({ ...prev, [turn.id]: count }));
    } catch {}
  };

  const handleRunAction = async (turnId: string, idx: number, action: AiProposedAction) => {
    const key = `${turnId}_${idx}`;
    setBusyActionKey(key);
    try {
      const ok = await onExecuteAction(action);
      if (ok) {
        setDoneActionKeys((prev) => ({ ...prev, [key]: true }));
      }
    } finally {
      setBusyActionKey(null);
    }
  };

  const isNeuralConfigured =
    aiCfg &&
    (aiCfg.provider === "ollama" ||
      (aiCfg.provider !== "offline" && aiCfg.apiKey.trim().length > 0));

  return (
    <div className="flex flex-col h-[calc(100vh-96px)] max-w-[1060px] mx-auto gap-4">
      {/* Top Header */}
      <div className="shrink-0 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h1 className="text-2xl font-semibold tracking-tight text-[#f1f3f5] flex items-center gap-2.5">
              <Brain className="w-5 h-5 text-sky-400" />
              {lang === "en" ? "FrameForge Autonomous AI v9" : "FrameForge Otonom AI v9"}
            </h1>
            <p className="text-sm text-zinc-400 mt-0.5">
              {lang === "en"
                ? "Multi-step ReAct agent: reads real game config files, runs 6 live PC tools, remembers your preferences & writes surgical patches."
                : "Çok adımlı otonom ajan: gerçek oyun config dosyalarını okur, 6 canlı araç çalıştırır, tercihlerini hatırlar ve özel ayar yamaları üretir."}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              onClick={handleRunAutopilot}
              disabled={thinking}
              className="ff-btn-primary px-3.5 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
            >
              <Radar className="w-3.5 h-3.5" />
              <span>{lang === "en" ? "Auto-Pilot Audit" : "Otonom PC Denetimi"}</span>
            </button>

            <button
              onClick={() => setShowMemory((v) => !v)}
              className={`px-3 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer transition ${
                showMemory
                  ? "bg-sky-400/15 border border-sky-400/35 text-sky-200"
                  : "ff-btn-secondary"
              }`}
            >
              <Bookmark className="w-3.5 h-3.5 text-sky-400" />
              <span>
                {lang === "en" ? "Memory" : "Hafıza"} ({memory.length})
              </span>
            </button>

            <button
              onClick={() => setShowQuickSetup((v) => !v)}
              className={`px-3 py-2 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer transition ${
                isNeuralConfigured
                  ? "bg-emerald-500/15 border border-emerald-400/30 text-emerald-300"
                  : "ff-btn-secondary border-sky-400/30 text-sky-200"
              }`}
            >
              <KeyRound className="w-3.5 h-3.5" />
              <span>
                {isNeuralConfigured
                  ? `AI Beyni: ${aiCfg!.model}`
                  : lang === "en"
                  ? "Choose AI Brain / API Guide"
                  : "AI Beyni Seç & API Rehberi"}
              </span>
            </button>

            <button
              onClick={onOpenAiSettings}
              className="ff-btn-secondary p-2 rounded-xl text-xs cursor-pointer"
              title={lang === "en" ? "AI Settings" : "AI Ayarları"}
            >
              <Settings className="w-3.5 h-3.5 text-zinc-400" />
            </button>

            {turns.length > 0 && (
              <button
                onClick={() => {
                  setTurns([]);
                  setDoneActionKeys({});
                  setExpandedSteps({});
                }}
                className="ff-btn-secondary p-2 rounded-xl text-xs cursor-pointer text-zinc-400 hover:text-white"
                title={lang === "en" ? "Clear chat" : "Sohbeti temizle"}
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            )}
          </div>
        </div>

        {/* Long-Term AI Memory Drawer */}
        {showMemory && (
          <div className="ff-card p-4 border-sky-400/25 space-y-3">
            <div className="flex items-center justify-between">
              <p className="text-xs font-semibold text-white flex items-center gap-1.5">
                <Bookmark className="w-3.5 h-3.5 text-sky-400" />
                {lang === "en"
                  ? "Long-Term AI Memory (Persisted Locally — Guides Every Future Answer)"
                  : "Uzun Süreli AI Hafızası (Yerel Kaydedilir — Tüm Gelecek Önerileri Yönlendirir)"}
              </p>
              <button
                onClick={() => setShowMemory(false)}
                className="text-zinc-400 hover:text-white cursor-pointer"
              >
                <X className="w-3.5 h-3.5" />
              </button>
            </div>
            <form onSubmit={handleAddMemory} className="flex gap-2">
              <input
                type="text"
                value={newMemoryText}
                onChange={(e) => setNewMemoryText(e.target.value)}
                placeholder={
                  lang === "en"
                    ? "Add a standing preference (e.g. Always keep FPS capped at 141, hate Motion Blur)"
                    : "Kalıcı tercih ekle (ör. Her oyunda Motion Blur kapalı olsun, 144 Hz akıcılık önceliğim)"
                }
                className="flex-1 px-3 py-1.5 text-xs rounded-xl bg-[#12141a] border border-white/10 text-white focus:outline-none focus:border-sky-400/50"
              />
              <button
                type="submit"
                className="ff-btn-secondary px-3 py-1.5 rounded-xl text-xs flex items-center gap-1 cursor-pointer"
              >
                <Plus className="w-3.5 h-3.5" />
                {lang === "en" ? "Save" : "Ekle"}
              </button>
            </form>
            {memory.length === 0 ? (
              <p className="text-xs text-zinc-500">
                {lang === "en"
                  ? "No saved preferences yet. Tell the AI 'Remember: ...' in chat or add a rule above."
                  : "Henüz kayıtlı tercih yok. Sohbette 'Unutma: ...' diye yazdığında AI bunu otomatik hafızasına alır."}
              </p>
            ) : (
              <div className="flex flex-wrap gap-2">
                {memory.map((m) => (
                  <div
                    key={m.id}
                    className="px-3 py-1.5 rounded-lg bg-[#14171f] border border-white/[0.08] text-xs text-zinc-200 flex items-center gap-2"
                  >
                    <span>{m.fact}</span>
                    <button
                      onClick={() => handleDeleteMemory(m.id)}
                      className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                    >
                      <X className="w-3 h-3" />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}

        {/* Full Size vs Intelligence AI Brain Picker & Beginner API Guide */}
        <AiBrainPicker
          open={showQuickSetup}
          lang={lang}
          currentCfg={aiCfg}
          onClose={() => setShowQuickSetup(false)}
          onConfigured={(cfg) => setAiCfg(cfg)}
        />

        {/* Live Context Strip */}
        <div className="flex flex-wrap items-center gap-2 text-xs">
          {hw?.primaryGpu && (
            <span className="px-2.5 py-1 rounded-lg bg-[#181b22] border border-white/[0.07] text-zinc-300 flex items-center gap-1.5">
              <Cpu className="w-3 h-3 text-sky-400" />
              {hw.primaryGpu.name
                .replace("NVIDIA GeForce ", "")
                .replace("AMD Radeon ", "")}{" "}
              · {(hw.primaryGpu.vramTotalMb / 1024).toFixed(0)} GB
            </span>
          )}
          {audit && (
            <span className="px-2.5 py-1 rounded-lg bg-[#181b22] border border-white/[0.07] text-zinc-300 tnum">
              Audit {audit.score}/100
            </span>
          )}
          <span className="px-2.5 py-1 rounded-lg bg-[#181b22] border border-white/[0.07] text-zinc-300 tnum">
            {games.length} {lang === "en" ? "Games" : "Oyun"}
          </span>
          {bottleneck && (
            <span className="px-2.5 py-1 rounded-lg bg-amber-500/10 border border-amber-400/25 text-amber-300">
              {bottleneck.primaryBottleneck}
            </span>
          )}
        </div>
      </div>

      {/* Chat Viewport */}
      <div className="flex-1 min-h-0 overflow-y-auto space-y-4 pr-1">
        {turns.length === 0 ? (
          <div className="ff-card p-6 space-y-5 my-auto">
            <div className="flex items-start gap-3">
              <div className="w-10 h-10 rounded-xl bg-sky-400/15 border border-sky-400/25 flex items-center justify-center shrink-0">
                <Bot className="w-5 h-5 text-sky-400" />
              </div>
              <div className="space-y-1">
                <h2 className="text-base font-semibold text-white">
                  {lang === "en"
                    ? "Autonomous Multi-Step AI Performance Engineer"
                    : "Otonom Çok Adımlı AI Performans Mühendisi"}
                </h2>
                <p className="text-xs text-zinc-400 leading-relaxed">
                  {lang === "en"
                    ? "Click 'Auto-Pilot Audit' above to scan your entire PC + raw game configs automatically, or ask any specific question below."
                    : "Yukarıdan 'Otonom PC Denetimi'ne basarak tüm bilgisayarını + ham oyun config dosyalarını tek tıkla taratabilir veya aşağıdan doğrudan soru sorabilirsin."}
                </p>
              </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
              {starterPrompts.map((prompt) => (
                <button
                  key={prompt}
                  onClick={() => handleSend(prompt)}
                  className="p-3.5 rounded-xl bg-[#14171f] hover:bg-[#1a1f2b] border border-white/[0.07] hover:border-sky-400/35 text-left text-xs text-zinc-200 transition cursor-pointer flex items-center justify-between gap-2"
                >
                  <span>{prompt}</span>
                  <Send className="w-3.5 h-3.5 text-sky-400 shrink-0 opacity-70" />
                </button>
              ))}
            </div>
          </div>
        ) : (
          turns.map((turn, turnIdx) =>
            turn.role === "user" ? (
              <div key={turn.id} className="flex justify-end">
                <div className="max-w-[78%] px-4 py-3 rounded-2xl bg-[#202736] border border-sky-400/20 text-sm text-white">
                  {turn.text}
                </div>
              </div>
            ) : (
              <div key={turn.id} className="ff-card p-5 space-y-4">
                {turn.response ? (
                  <>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <h3 className="text-base font-semibold text-white flex items-center gap-2">
                        <Bot className="w-4 h-4 text-sky-400 shrink-0" />
                        {turn.response.headline}
                      </h3>
                      <div className="flex items-center gap-1.5">
                        {turn.response.toolRounds && turn.response.toolRounds > 0 ? (
                          <span className="text-[11px] font-mono px-2 py-0.5 rounded-md bg-sky-500/15 text-sky-300 border border-sky-400/25">
                            {turn.response.toolRounds}{" "}
                            {lang === "en" ? "Agent Rounds" : "Otonom Tur"}
                          </span>
                        ) : null}
                        <span
                          className={`text-[11px] font-mono px-2.5 py-0.5 rounded-md ${
                            turn.response.isNeuralLlm
                              ? "bg-emerald-500/15 text-emerald-300 border border-emerald-400/25"
                              : "bg-white/[0.05] text-zinc-400"
                          }`}
                        >
                          {turn.response.providerUsed}
                        </span>
                      </div>
                    </div>

                    {/* Learned Memory Confirmation */}
                    {turn.response.learnedMemory && (
                      <div className="px-3.5 py-2 rounded-xl bg-sky-500/10 border border-sky-400/25 text-xs text-sky-200 flex items-center gap-2">
                        <Bookmark className="w-3.5 h-3.5 text-sky-400 shrink-0" />
                        <span>
                          <strong>
                            {lang === "en" ? "Saved to AI Memory: " : "AI Hafızasına Kaydedildi: "}
                          </strong>
                          {turn.response.learnedMemory}
                        </span>
                      </div>
                    )}

                    {/* VISIBLE MULTI-STEP AGENT INVESTIGATION TRACE */}
                    {turn.response.reasoningSteps &&
                      turn.response.reasoningSteps.length > 0 && (
                        <div className="rounded-xl bg-[#12151c] border border-white/[0.07] overflow-hidden">
                          <button
                            type="button"
                            onClick={() =>
                              setExpandedSteps((prev) => ({
                                ...prev,
                                [turn.id]: !prev[turn.id],
                              }))
                            }
                            className="w-full px-3.5 py-2 flex items-center justify-between text-xs text-zinc-400 hover:text-zinc-200 cursor-pointer"
                          >
                            <span className="flex items-center gap-2 font-medium">
                              <Brain className="w-3.5 h-3.5 text-sky-400" />
                              {lang === "en"
                                ? `Autonomous Investigation Trace (${turn.response.reasoningSteps.length} steps)`
                                : `Otonom İnceleme & Düşünce Zinciri (${turn.response.reasoningSteps.length} adım)`}
                            </span>
                            <ChevronDown
                              className={`w-4 h-4 transition-transform ${
                                expandedSteps[turn.id] ? "rotate-180" : ""
                              }`}
                            />
                          </button>
                          {expandedSteps[turn.id] && (
                            <div className="px-3.5 pb-3 pt-1 space-y-1.5 border-t border-white/[0.05]">
                              {turn.response.reasoningSteps.map((st, sIdx) => (
                                <div
                                  key={sIdx}
                                  className="text-[11px] flex flex-wrap items-baseline gap-1.5 font-mono"
                                >
                                  <span className="text-sky-400 shrink-0">
                                    [{st.tool}]
                                  </span>
                                  <span className="text-zinc-300">{st.finding}</span>
                                </div>
                              ))}
                            </div>
                          )}
                        </div>
                      )}

                    <p className="text-sm text-zinc-200 leading-relaxed whitespace-pre-line">
                      {turn.response.explanation}
                    </p>

                    {turn.response.bulletPoints.length > 0 && (
                      <div className="space-y-1.5 pt-1">
                        {turn.response.bulletPoints.map((b, i) => (
                          <div
                            key={i}
                            className="text-xs text-zinc-300 flex items-start gap-2 leading-relaxed"
                          >
                            <span className="text-sky-400 mt-0.5">•</span>
                            <span>{b}</span>
                          </div>
                        ))}
                      </div>
                    )}

                    {turn.response.suggestedTweaks.length > 0 && (
                      <div className="p-3.5 rounded-xl bg-[#13161e] border border-white/[0.06] space-y-1.5">
                        <p className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                          {lang === "en"
                            ? "Recommended Engineering Tweaks"
                            : "Önerilen Somut Ayarlar"}
                        </p>
                        {turn.response.suggestedTweaks.map((tw, i) => (
                          <p key={i} className="text-xs text-sky-300 leading-relaxed">
                            → {tw}
                          </p>
                        ))}
                      </div>
                    )}

                    {/* 1-CLICK EXECUTABLE AGENT ACTIONS + INLINE CUSTOM PATCH PREVIEW */}
                    {turn.response.proposedActions &&
                      turn.response.proposedActions.length > 0 && (
                        <div className="pt-2 border-t border-white/[0.06] space-y-3">
                          <p className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 flex items-center gap-1.5">
                            <Zap className="w-3.5 h-3.5 text-sky-400" />
                            {lang === "en"
                              ? "1-Click Safe Agent Actions"
                              : "Tek Tıkla Güvenli Ajan Aksiyonları"}
                          </p>

                          <div className="space-y-2.5">
                            {turn.response.proposedActions.map((act, idx) => {
                              const key = `${turn.id}_${idx}`;
                              const isBusy = busyActionKey === key;
                              const isDone = Boolean(doneActionKeys[key]);
                              const isRestore = act.actionType === "restore_original";
                              const isPatch =
                                act.actionType === "apply_custom_config_patch" &&
                                act.customSettings &&
                                act.customSettings.length > 0;

                              return (
                                <div key={key} className="space-y-2">
                                  {isPatch && (
                                    <div className="p-3 rounded-xl bg-[#12151c] border border-sky-400/20 space-y-1">
                                      <p className="text-[11px] font-semibold text-sky-300 flex items-center gap-1.5">
                                        <Wrench className="w-3 h-3" />
                                        {lang === "en"
                                          ? "AI Surgical Config Patch Preview (SHA-256 Backup Auto-Saved):"
                                          : "AI Cerrahi Config Yaması Önizlemesi (SHA-256 Yedek Otomatik):"}
                                      </p>
                                      {act.customSettings!.map((cs, cIdx) => (
                                        <div
                                          key={cIdx}
                                          className="text-xs font-mono flex flex-wrap items-center justify-between gap-2 text-zinc-300"
                                        >
                                          <span>
                                            {cs.section ? `${cs.section} ` : ""}
                                            {cs.key} →{" "}
                                            <strong className="text-emerald-300">
                                              {cs.value}
                                            </strong>
                                          </span>
                                          <span className="text-[11px] font-sans text-zinc-500">
                                            {cs.reason}
                                          </span>
                                        </div>
                                      ))}
                                    </div>
                                  )}

                                  <button
                                    disabled={isBusy}
                                    onClick={() => handleRunAction(turn.id, idx, act)}
                                    title={act.description}
                                    className={`px-4 py-2 rounded-xl text-xs font-medium inline-flex items-center gap-2 transition cursor-pointer disabled:opacity-50 ${
                                      isDone
                                        ? "bg-emerald-500/15 border border-emerald-400/35 text-emerald-300"
                                        : isRestore
                                        ? "ff-btn-secondary border-amber-400/30 text-amber-200"
                                        : idx === 0
                                        ? "ff-btn-primary"
                                        : "ff-btn-secondary"
                                    }`}
                                  >
                                    {isDone ? (
                                      <Check className="w-3.5 h-3.5" />
                                    ) : isRestore ? (
                                      <RotateCcw className="w-3.5 h-3.5" />
                                    ) : isPatch ? (
                                      <Wrench className="w-3.5 h-3.5" />
                                    ) : (
                                      <Play className="w-3.5 h-3.5" />
                                    )}
                                    <span>
                                      {isBusy
                                        ? lang === "en"
                                          ? "Executing..."
                                          : "Uygulanıyor..."
                                        : isDone
                                        ? lang === "en"
                                          ? `Done: ${act.label}`
                                          : `Uygulandı: ${act.label}`
                                        : act.label}
                                    </span>
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </div>
                      )}

                    {/* Smart Follow-Up Chips + Knowledge Distillation Thumbs-Up */}
                    <div className="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-white/[0.05]">
                      <div className="flex flex-wrap gap-2">
                        {turn.response.followUps?.map((fu, idx) => (
                          <button
                            key={idx}
                            onClick={() => handleSend(fu)}
                            className="px-3 py-1.5 rounded-lg bg-[#14171f] hover:bg-[#1c212e] border border-white/[0.07] text-xs text-zinc-300 hover:text-white transition cursor-pointer"
                          >
                            {fu}
                          </button>
                        ))}
                      </div>

                      <button
                        type="button"
                        disabled={Boolean(distilledTurns[turn.id])}
                        onClick={() => handleDistillTurn(turnIdx, turn)}
                        title={
                          lang === "en"
                            ? "Save this anonymized Q&A to distillation_dataset.jsonl for future FrameForge-1.5B fine-tuning"
                            : "Bu kaliteli yanıtı anonim olarak distillation_dataset.jsonl eğitim setine ekle (FrameForge-1.5B için)"
                        }
                        className={`px-2.5 py-1.5 rounded-lg text-[11px] flex items-center gap-1.5 transition cursor-pointer ${
                          distilledTurns[turn.id]
                            ? "bg-emerald-500/15 text-emerald-300 border border-emerald-400/25"
                            : "bg-white/[0.04] hover:bg-white/[0.08] text-zinc-400 hover:text-zinc-200"
                        }`}
                      >
                        <ThumbsUp className="w-3 h-3" />
                        <span>
                          {distilledTurns[turn.id]
                            ? lang === "en"
                              ? `Distilled (#${distilledTurns[turn.id]})`
                              : `Eğitim Setine Eklendi (#${distilledTurns[turn.id]})`
                            : lang === "en"
                            ? "Add to 1.5B Training Set"
                            : "1.5B Eğitim Setine Ekle"}
                        </span>
                      </button>
                    </div>
                  </>
                ) : (
                  <p className="text-sm text-rose-300">{turn.text}</p>
                )}
              </div>
            )
          )
        )}

        {thinking && (
          <div className="ff-card p-4 flex items-center gap-3 text-xs text-sky-300">
            <Sparkles className="w-4 h-4 animate-pulse" />
            <span>
              {lang === "en"
                ? "Autonomous Agent is probing live sensors, reading raw game configs, checking DLSS/shaders & reasoning..."
                : "Otonom Ajan canlı sensörleri ölçüyor, ham oyun config dosyalarını okuyor, DLSS/shader kontrol edip akıl yürütüyor..."}
            </span>
          </div>
        )}
        <div ref={scrollEndRef} />
      </div>

      {/* Bottom Input Bar */}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          handleSend();
        }}
        className="shrink-0 ff-card p-2.5 flex items-center gap-2"
      >
        <input
          type="text"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder={
            lang === "en"
              ? `Ask anything — e.g. "Read ${firstGameName}'s config and remove Motion Blur" or "Remember: I want quiet fans"`
              : `Her şeyi sor — ör. "${firstGameName} config'ini oku ve Motion Blur'u kapat" veya "Unutma: hep sessiz çalışsın"`
          }
          className="flex-1 px-3.5 py-2.5 text-sm bg-transparent text-white placeholder-zinc-500 focus:outline-none"
        />
        <button
          type="submit"
          disabled={thinking || !input.trim()}
          className="ff-btn-primary px-4 py-2.5 rounded-xl text-xs flex items-center gap-1.5 cursor-pointer disabled:opacity-40"
        >
          <Send className="w-3.5 h-3.5" />
          {lang === "en" ? "Send" : "Gönder"}
        </button>
      </form>
    </div>
  );
};
