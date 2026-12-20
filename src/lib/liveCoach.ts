import type {
  BottleneckAnalysis,
  LiveTelemetryPoint,
  TelemetrySession,
} from "../types";
import type { Lang } from "./i18n";

export type CoachActionKind =
  | "optimize_game"
  | "power_high_perf"
  | "open_shader"
  | "open_hogs"
  | "none";

export interface CoachCard {
  id: string;
  severity: "critical" | "warn" | "good" | "info";
  title: string;
  whatHappened: string;
  whyItMatters: string;
  actionText: string;
  actionKind: CoachActionKind;
  actionLabel?: string;
}

export interface LiveIncidentItem {
  id: string;
  time: string;
  severity: "critical" | "warn" | "info";
  message: string;
}

export interface ImpactMetricDiff {
  label: string;
  before: string;
  after: string;
  deltaLabel: string;
  improved: boolean;
  neutral?: boolean;
}

export interface ImpactVerdict {
  verdictType: "improved" | "mixed" | "regressed" | "neutral";
  headline: string;
  story: string;
  metrics: ImpactMetricDiff[];
}

/**
 * Evaluates rolling live telemetry samples and produces concrete, actionable
 * "What happened -> Why -> What you should do now" advice cards with 1-click actions.
 */
export function evaluateLiveCoach(
  samples: LiveTelemetryPoint[],
  latest: LiveTelemetryPoint | null,
  bottleneck: BottleneckAnalysis | null,
  lang: Lang
): CoachCard[] {
  if (!latest || samples.length === 0) {
    return [
      {
        id: "coach_idle",
        severity: "info",
        title:
          lang === "en"
            ? "AI Live Coach is Standing By"
            : "Canlı Yapay Zeka Koçu Hazır Bekliyor",
        whatHappened:
          lang === "en"
            ? "Live monitoring hasn't collected samples yet."
            : "Henüz canlı sensör verisi toplanmaya başlamadı.",
        whyItMatters:
          lang === "en"
            ? "Real in-game metrics reveal VRAM overflow, thermal throttling, single-core CPU bottlenecks, and micro-stutters."
            : "Oyun sırasındaki gerçek veriler; VRAM taşmasını, ısınma kaynaklı hız düşüşünü, tek çekirdek CPU darboğazını ve mikro-takılmaları net ortaya çıkarır.",
        actionText:
          lang === "en"
            ? 'Click "Start Monitoring" or run the 15-second "Before" test below while your game is running.'
            : 'Yukarıdan "İzlemeyi Başlat"a tıkla veya oyunun açıkken aşağıdaki 15 saniyelik "Öncesi Testini Kaydet" akışını başlat.',
        actionKind: "none",
      },
    ];
  }

  // Rolling window averages over the last 8 samples (~8-9 seconds) for stability
  const window = samples.slice(-8);
  const avgVram =
    window.reduce((acc, s) => acc + s.vramPressurePct, 0) / window.length;
  const maxVram = Math.max(...window.map((s) => s.vramPressurePct));
  const avgPeakCpu =
    window.reduce((acc, s) => acc + s.peakCorePct, 0) / window.length;
  const gpuVals = window
    .map((s) => s.gpuUsagePct)
    .filter((v): v is number => v !== null && v !== undefined);
  const avgGpu =
    gpuVals.length > 0
      ? gpuVals.reduce((a, b) => a + b, 0) / gpuVals.length
      : null;
  const maxTemp = Math.max(
    ...window.map((s) => s.gpuTempC ?? 0)
  );
  const ramPct =
    latest.ramTotalGb > 0 ? (latest.ramUsedGb / latest.ramTotalGb) * 100 : 0;

  const cards: CoachCard[] = [];

  // 1. VRAM Overflow / Stutter Risk
  if (maxVram >= 86 || avgVram >= 84) {
    cards.push({
      id: "vram_overflow",
      severity: "critical",
      title:
        lang === "en"
          ? "VRAM Overflow Detected (Stutter Cause)"
          : "VRAM Doluluğu Sınırda (Takılma Sebebi)",
      whatHappened:
        lang === "en"
          ? `VRAM reached ${maxVram.toFixed(0)}% (${latest.vramUsedMb} / ${latest.vramBudgetMb} MB).`
          : `Ekran kartı belleği (VRAM) %${maxVram.toFixed(0)} doluluğa ulaştı (${latest.vramUsedMb} / ${latest.vramBudgetMb} MB).`,
      whyItMatters:
        lang === "en"
          ? "When VRAM overflows, textures spill over PCIe into system RAM, causing sharp FPS drops and stuttering."
          : "VRAM taşmaya başladığında dokular sistem RAM'ine (PCIe üzerinden) taşınır; bu da ani FPS düşüşlerine ve takılmalara (stutter) yol açar.",
      actionText:
        lang === "en"
          ? "Lower Texture Quality & Shadow Resolution by one tier, or apply FrameForge's VRAM-aware Pareto plan."
          : "Oyunda Doku Kalitesi ve Gölge Çözünürlüğünü 1 kademe düşür veya FrameForge'un VRAM korumalı optimizasyon planını uygula.",
      actionKind: "optimize_game",
      actionLabel:
        lang === "en" ? "Optimize Game Now →" : "Oyunu Optimize Et →",
    });
  }

  // 2. GPU Thermal Throttling
  if (maxTemp >= 82) {
    cards.push({
      id: "gpu_thermal",
      severity: maxTemp >= 86 ? "critical" : "warn",
      title:
        lang === "en"
          ? `GPU Running Hot (${maxTemp}°C) — Boost Throttling Risk`
          : `Ekran Kartı Çok Isındı (${maxTemp}°C) — Hız Kısma Riski`,
      whatHappened:
        lang === "en"
          ? `GPU temperature hit ${maxTemp}°C${latest.gpuClockMhz ? ` at ${latest.gpuClockMhz} MHz` : ""}.`
          : `GPU sıcaklığı ${maxTemp}°C'ye çıktı${latest.gpuClockMhz ? ` (${latest.gpuClockMhz} MHz)` : ""}.`,
      whyItMatters:
        lang === "en"
          ? "Above 82°C, GPUs automatically reduce boost clocks (Thermal Throttling), making FPS fluctuate over time."
          : "82°C üstünde ekran kartları kendini korumak için saat hızını düşürür (Thermal Throttling); oyun ilk 10 dakikadan sonra kasmaya başlar.",
      actionText:
        lang === "en"
          ? 'Switch the game to FrameForge\'s "Silent / Cool" mode or cap FPS slightly below your monitor refresh rate.'
          : 'FrameForge\'da oyunu "Sessiz" moda al veya monitör Hz değerinin biraz altına FPS Kilidi koyarak sıcaklığı 7–10°C düşür.',
      actionKind: "optimize_game",
      actionLabel:
        lang === "en" ? "Switch to Cool Mode →" : "Serin Moda Geç →",
    });
  }

  // 3. Single-Core CPU Bottleneck
  if (avgPeakCpu >= 84 && (avgGpu === null || avgGpu < 82)) {
    cards.push({
      id: "cpu_bottleneck",
      severity: "warn",
      title:
        lang === "en"
          ? "Single-Core CPU Bottleneck Holding Back Your GPU"
          : "Tek Çekirdek CPU Darboğazı Ekran Kartını Bekletiyor",
      whatHappened:
        lang === "en"
          ? `Peak CPU core is pegged at ${avgPeakCpu.toFixed(0)}% while GPU usage sits at ${avgGpu !== null ? `${avgGpu.toFixed(0)}%` : "low load"}.`
          : `En yoğun işlemci çekirdeği %${avgPeakCpu.toFixed(0)} yükte tıkandı, ekran kartın ise sadece ${avgGpu !== null ? `%${avgGpu.toFixed(0)}` : "düşük yükte"} çalışıyor.`,
      whyItMatters:
        lang === "en"
          ? "Lowering resolution won't raise FPS here because the CPU's main game thread can't feed frames fast enough."
          : "Burada çözünürlük düşürsen bile FPS artmaz; çünkü işlemcinin ana oyun izleği ekran kartına yeterince hızlı kare yetiştiremiyor.",
      actionText:
        lang === "en"
          ? "Enable Windows High Performance power plan, close heavy background apps, and lower Crowd Density / Draw Distance."
          : "Windows Güç Planını Yüksek Performans yap, arka plan uygulamalarını azalt ve oyunda Kalabalık / Çizim Mesafesi / Fizik ayarlarını kıs.",
      actionKind: "power_high_perf",
      actionLabel:
        lang === "en"
          ? "Enable High Performance Power"
          : "Yüksek Performans Güç Planını Aç",
    });
  }

  // 4. Micro-Stutter / Frame-Pacing Alert (PresentMon)
  if (
    (latest.stutterScorePct !== null && latest.stutterScorePct >= 3.0) ||
    latest.framePacingGrade === "C" ||
    latest.framePacingGrade === "D"
  ) {
    cards.push({
      id: "stutter_alert",
      severity: "warn",
      title:
        lang === "en"
          ? `Frame-Pacing Stutter Detected (Grade ${latest.framePacingGrade ?? "C"})`
          : `Kare Süresi Takılması Tespit Edildi (Akıcılık: ${latest.framePacingGrade ?? "C"})`,
      whatHappened:
        lang === "en"
          ? `${(latest.stutterScorePct ?? 0).toFixed(1)}% of frames spiked${latest.zeroOnePctLowFps ? ` (0.1% Low dropped to ${latest.zeroOnePctLowFps.toFixed(0)} FPS)` : ""}.`
          : `Karelerin %${(latest.stutterScorePct ?? 0).toFixed(1)}'inde ani takılma yaşandı${latest.zeroOnePctLowFps ? ` (%0.1 Low: ${latest.zeroOnePctLowFps.toFixed(0)} FPS)` : ""}.`,
      whyItMatters:
        lang === "en"
          ? "Even with high average FPS, frame-time spikes make mouse movement feel choppy."
          : "Ortalama FPS yüksek görünse bile bu ani milisaniye sıçramaları oyunun akıcılığını bozar.",
      actionText:
        lang === "en"
          ? "Purge stale GPU Shader Caches and apply a consistent FPS cap."
          : "Eski/bozuk GPU Shader Cache önbelleğini temizle ve oyunda sabit FPS kilidi kullan.",
      actionKind: "open_shader",
      actionLabel:
        lang === "en" ? "Open Shader Cache Cleaner →" : "Shader Cache Temizle →",
    });
  }

  // 5. GPU Full Load (Optimization Opportunity)
  if (avgGpu !== null && avgGpu >= 94 && maxVram < 86 && maxTemp < 82) {
    cards.push({
      id: "gpu_bound",
      severity: "info",
      title:
        lang === "en"
          ? "GPU at Full Capacity — Free FPS Waiting"
          : "Ekran Kartın %95+ Tam Yükte — Kolay FPS Kazancı Mümkün",
      whatHappened:
        lang === "en"
          ? `GPU utilization averaged ${avgGpu.toFixed(0)}% (healthy GPU-bound state).`
          : `Ekran kartı ortalama %${avgGpu.toFixed(0)} yükte tam sınırda çalışıyor.`,
      whyItMatters:
        lang === "en"
          ? "Your CPU is keeping up nicely, so GPU-heavy settings (Volumetric Fog, Shadows, Reflections) directly control your FPS."
          : "İşlemcin ekran kartını rahatça besliyor; yani Hacimsel Sis, Gölge ve Yansıma gibi GPU ağırlıklı ayarları kısmak doğrudan net FPS kazancı verir.",
      actionText:
        lang === "en"
          ? "Apply FrameForge's Balanced Pareto plan + DLSS/FSR Quality to gain +20–35% FPS while keeping ~94% visual quality."
          : "FrameForge'da 'Dengeli' Pareto planını uygula (DLSS/FSR Kalite + Gölge/Sis ayarı) → Görsel kaliteyi %94 koruyup +%20–35 FPS al.",
      actionKind: "optimize_game",
      actionLabel:
        lang === "en" ? "Apply Balanced Plan →" : "Dengeli Planı Uygula →",
    });
  }

  // 6. System RAM Pressure
  if (ramPct >= 84) {
    cards.push({
      id: "ram_pressure",
      severity: "warn",
      title:
        lang === "en"
          ? `System RAM Almost Full (${ramPct.toFixed(0)}%)`
          : `Sistem Belleği (RAM) %${ramPct.toFixed(0)} Dolu`,
      whatHappened:
        lang === "en"
          ? `${latest.ramUsedGb.toFixed(1)} GB of ${latest.ramTotalGb.toFixed(0)} GB RAM is currently in use.`
          : `Toplam ${latest.ramTotalGb.toFixed(0)} GB RAM'in ${latest.ramUsedGb.toFixed(1)} GB'ı şu an kullanılıyor.`,
      whyItMatters:
        lang === "en"
          ? "When RAM exceeds 85%, Windows swaps game memory to SSD/HDD, causing sudden freezes."
          : "RAM %85'i geçtiğinde Windows oyun verilerini diske (pagefile) yazmaya başlar ve oyunda ani donmalar oluşur.",
      actionText:
        lang === "en"
          ? "Check Background Resource Hogs and close heavy browsers or launchers before playing."
          : "Arka Plan Kaynak Kullanımı taramasıyla fazla RAM yiyen tarayıcı/uygulamaları kapat.",
      actionKind: "open_hogs",
      actionLabel:
        lang === "en" ? "Inspect Background Apps →" : "Arka Planı İncele →",
    });
  }

  // 7. Healthy & Balanced fallback
  if (cards.length === 0) {
    const activeLabel = latest.activeGame
      ? lang === "en"
        ? `Active game: ${latest.activeGame}`
        : `Aktif oyun: ${latest.activeGame}`
      : lang === "en"
      ? "Desktop / Idle"
      : "Masaüstü / Oyun Bekleniyor";

    cards.push({
      id: "all_healthy",
      severity: "good",
      title:
        lang === "en"
          ? "System Running Smoothly — Zero Bottlenecks Right Now"
          : "Sistem Şu An Dengeli ve Serin — Darboğaz Tespit Edilmedi",
      whatHappened:
        lang === "en"
          ? `${activeLabel} · GPU ${avgGpu !== null ? `${avgGpu.toFixed(0)}%` : "—"} · Peak CPU ${avgPeakCpu.toFixed(0)}% · VRAM ${avgVram.toFixed(0)}%`
          : `${activeLabel} · GPU ${avgGpu !== null ? `%${avgGpu.toFixed(0)}` : "—"} · CPU Çekirdek %${avgPeakCpu.toFixed(0)} · VRAM %${avgVram.toFixed(0)}`,
      whyItMatters:
        lang === "en"
          ? bottleneck?.diagnosisTr || "Temperatures, VRAM, and CPU threads are well within safe gaming thresholds."
          : bottleneck?.diagnosisTr || "Sıcaklık, VRAM doluluğu ve işlemci çekirdek yükü şu an ideal sınırlar içinde.",
      actionText:
        lang === "en"
          ? latest.activeGame
            ? "Keep playing for 15+ seconds and save this session to compare Before vs After optimization!"
            : "Launch any game while monitoring is active — I will automatically detect real in-game bottlenecks and guide you."
          : latest.activeGame
          ? "15 saniye oynayıp bu oturumu kaydet; optimizasyon sonrası tekrar ölçtüğünde net FPS kazancını kanıtlayayım!"
          : "İzleme açıkken bir oyun başlat; oyun içi darboğaz oluştuğu anda sana ne olduğunu ve hangi ayarı değiştirmen gerektiğini söyleyeceğim.",
      actionKind: latest.activeGame ? "optimize_game" : "none",
      actionLabel: latest.activeGame
        ? lang === "en"
          ? "Open Game Optimizer →"
          : "Oyun Ayarlarını Aç →"
        : undefined,
    });
  }

  return cards;
}

/**
 * Automatically selects the best Before vs After session pair for the Impact Report.
 */
export function findBestBeforeAfterPair(
  sessions: TelemetrySession[]
): { before: TelemetrySession; after: TelemetrySession } | null {
  if (sessions.length < 2) return null;

  const isBefore = (lbl: string) =>
    /önce|before|baseline|stock|orijinal/i.test(lbl);
  const isAfter = (lbl: string) =>
    /sonra|after|optimi/i.test(lbl);

  // 1. Prefer same game with explicit After (newer) & Before (older)
  for (const sAfter of sessions) {
    if (!isAfter(sAfter.label)) continue;
    const matchBefore = sessions.find(
      (s) => s.id !== sAfter.id && s.gameName === sAfter.gameName && isBefore(s.label)
    );
    if (matchBefore) {
      return { before: matchBefore, after: sAfter };
    }
  }

  // 2. Any explicit After & Before pair
  const anyAfter = sessions.find((s) => isAfter(s.label));
  const anyBefore = sessions.find((s) => isBefore(s.label) && s.id !== anyAfter?.id);
  if (anyAfter && anyBefore) {
    return { before: anyBefore, after: anyAfter };
  }

  // 3. Same game: oldest vs newest (sessions list is newest-first)
  for (let i = 0; i < sessions.length; i++) {
    for (let j = sessions.length - 1; j > i; j--) {
      if (sessions[i].gameName === sessions[j].gameName) {
        return { before: sessions[j], after: sessions[i] };
      }
    }
  }

  // 4. Fallback: second newest (A) vs newest (B)
  return { before: sessions[1], after: sessions[0] };
}

/**
 * Generates a human, honest, data-backed "Before vs After — Did Our Optimizations Work?" verdict report.
 */
export function evaluateImpactReport(
  before: TelemetrySession,
  after: TelemetrySession,
  lang: Lang
): ImpactVerdict {
  const a = before.analysis;
  const b = after.analysis;
  const metrics: ImpactMetricDiff[] = [];
  let positiveSignals = 0;
  let negativeSignals = 0;
  const highlights: string[] = [];

  // 1. Average FPS
  if (a.avgFps && b.avgFps && a.avgFps > 0) {
    const diff = b.avgFps - a.avgFps;
    const pct = (diff / a.avgFps) * 100;
    const improved = pct >= 2;
    const regressed = pct <= -3;
    if (improved) positiveSignals += 2;
    if (regressed) negativeSignals += 2;

    metrics.push({
      label: lang === "en" ? "Average FPS" : "Ortalama FPS",
      before: `${a.avgFps.toFixed(0)} FPS`,
      after: `${b.avgFps.toFixed(0)} FPS`,
      deltaLabel: `${pct >= 0 ? "+" : ""}${pct.toFixed(0)}% (${diff >= 0 ? "+" : ""}${diff.toFixed(0)})`,
      improved,
      neutral: !improved && !regressed,
    });
    if (improved) {
      highlights.push(
        lang === "en"
          ? `average FPS jumped +${pct.toFixed(0)}% (${a.avgFps.toFixed(0)} → ${b.avgFps.toFixed(0)} FPS)`
          : `ortalama FPS +%${pct.toFixed(0)} arttı (${a.avgFps.toFixed(0)} → ${b.avgFps.toFixed(0)} FPS)`
      );
    }
  }

  // 2. 1% Low FPS
  if (a.onePctLowFps && b.onePctLowFps && a.onePctLowFps > 0) {
    const diff = b.onePctLowFps - a.onePctLowFps;
    const pct = (diff / a.onePctLowFps) * 100;
    const improved = pct >= 2;
    const regressed = pct <= -3;
    if (improved) positiveSignals += 2;
    if (regressed) negativeSignals += 1;

    metrics.push({
      label: lang === "en" ? "1% Low FPS (Smoothness)" : "%1 Low FPS (Akıcılık)",
      before: `${a.onePctLowFps.toFixed(0)} FPS`,
      after: `${b.onePctLowFps.toFixed(0)} FPS`,
      deltaLabel: `${pct >= 0 ? "+" : ""}${pct.toFixed(0)}%`,
      improved,
      neutral: !improved && !regressed,
    });
    if (improved) {
      highlights.push(
        lang === "en"
          ? `1% Low smoothness rose +${pct.toFixed(0)}% (${a.onePctLowFps.toFixed(0)} → ${b.onePctLowFps.toFixed(0)} FPS)`
          : `%1 Low akıcılık +%${pct.toFixed(0)} yükseldi (${a.onePctLowFps.toFixed(0)} → ${b.onePctLowFps.toFixed(0)} FPS)`
      );
    }
  }

  // 3. VRAM Pressure (lower is better!)
  const vramDiff = b.maxVramPressurePct - a.maxVramPressurePct;
  const vramImproved = vramDiff <= -3;
  const vramWorse = vramDiff >= 6;
  if (vramImproved) positiveSignals += 1;
  if (vramWorse) negativeSignals += 1;
  metrics.push({
    label: lang === "en" ? "Peak VRAM Load" : "Pik VRAM Yükü",
    before: `${a.maxVramPressurePct.toFixed(0)}%`,
    after: `${b.maxVramPressurePct.toFixed(0)}%`,
    deltaLabel: `${vramDiff > 0 ? "+" : ""}${vramDiff.toFixed(0)} pt`,
    improved: vramImproved,
    neutral: !vramImproved && !vramWorse,
  });
  if (vramImproved) {
    highlights.push(
      lang === "en"
        ? `VRAM pressure dropped by ${Math.abs(vramDiff).toFixed(0)} points (${a.maxVramPressurePct.toFixed(0)}% → ${b.maxVramPressurePct.toFixed(0)}%)`
        : `VRAM baskısı ${Math.abs(vramDiff).toFixed(0)} puan azaldı (%${a.maxVramPressurePct.toFixed(0)} → %${b.maxVramPressurePct.toFixed(0)})`
    );
  }

  // 4. GPU Temperature (lower is better!)
  if (a.maxGpuTempC !== null && b.maxGpuTempC !== null) {
    const tempDiff = b.maxGpuTempC - a.maxGpuTempC;
    const tempImproved = tempDiff <= -2;
    const tempWorse = tempDiff >= 4;
    if (tempImproved) positiveSignals += 1;
    if (tempWorse) negativeSignals += 1;
    metrics.push({
      label: lang === "en" ? "Peak GPU Temp" : "Pik GPU Sıcaklığı",
      before: `${a.maxGpuTempC}°C`,
      after: `${b.maxGpuTempC}°C`,
      deltaLabel: `${tempDiff > 0 ? "+" : ""}${tempDiff}°C`,
      improved: tempImproved,
      neutral: !tempImproved && !tempWorse,
    });
    if (tempImproved) {
      highlights.push(
        lang === "en"
          ? `GPU ran ${Math.abs(tempDiff)}°C cooler (${a.maxGpuTempC}°C → ${b.maxGpuTempC}°C)`
          : `ekran kartı ${Math.abs(tempDiff)}°C daha serin çalıştı (${a.maxGpuTempC}°C → ${b.maxGpuTempC}°C)`
      );
    }
  }

  // 5. Peak CPU Core Load (lower load at same/higher FPS = more headroom!)
  const cpuDiff = b.avgPeakCorePct - a.avgPeakCorePct;
  const cpuImproved = cpuDiff <= -4;
  if (cpuImproved) positiveSignals += 1;
  metrics.push({
    label: lang === "en" ? "Peak CPU Core" : "Pik CPU Çekirdeği",
    before: `${a.avgPeakCorePct.toFixed(0)}%`,
    after: `${b.avgPeakCorePct.toFixed(0)}%`,
    deltaLabel: `${cpuDiff > 0 ? "+" : ""}${cpuDiff.toFixed(0)} pt`,
    improved: cpuImproved,
    neutral: !cpuImproved && cpuDiff < 6,
  });

  // Build final honest verdict
  if (positiveSignals > negativeSignals && positiveSignals >= 1) {
    const detailText =
      highlights.length > 0
        ? highlights.join(lang === "en" ? ", and " : ", ")
        : lang === "en"
        ? "system headroom improved across your telemetry metrics"
        : "sistem kaynak kullanımın belirgin şekilde rahatladı";

    return {
      verdictType: "improved",
      headline:
        lang === "en"
          ? `Our Analysis Confirms: Your Optimizations Worked on ${after.gameName}!`
          : `Analizlerimize Göre Uyguladıklarımız ${after.gameName} İçin İşe Yaradı!`,
      story:
        lang === "en"
          ? `Before using FrameForge (${before.label}), your system had heavier bottlenecks. After optimization (${after.label}), ${detailText}.`
          : `FrameForge kullanmadan önce (${before.label}) sistemin daha zorlanıyordu. Uyguladığımız ayarlardan sonra (${after.label}) ${detailText}.`,
      metrics,
    };
  }

  if (negativeSignals > positiveSignals) {
    return {
      verdictType: "regressed",
      headline:
        lang === "en"
          ? "Honest Check: The Latest Session Didn't Beat Your Baseline Yet"
          : "Dürüst Rapor: Son Oturum Henüz Eski Hâlinden Daha İyi Çıkmadı",
      story:
        lang === "en"
          ? `Comparing "${before.label}" vs "${after.label}", performance slightly dipped — either the in-game scene was heavier or the current preset wasn't ideal. You can restore the untouched original with 1 click or switch to Max FPS mode.`
          : `"${before.label}" ile "${after.label}" karşılaştırmasında net bir artış görülmedi — oyun sahnesi daha ağır olabilir veya seçilen mod bu oyuna uymamış olabilir. Dilersen tek tıkla "Optimize Edilmemiş Hâline Dön" yapabilir veya Maksimum FPS modunu deneyebilirsin.`,
      metrics,
    };
  }

  return {
    verdictType: "neutral",
    headline:
      lang === "en"
        ? `Baseline vs Latest Recorded for ${after.gameName}`
        : `${after.gameName} İçin Önce / Sonra Ölçümleri Yakın Çıktı`,
    story:
      lang === "en"
        ? `Metrics between "${before.label}" and "${after.label}" are very close. For exact FPS & 1% Low proof, enable Intel PresentMon below and run a 15-second capture inside the same game scene.`
        : `"${before.label}" ve "${after.label}" ölçümleri birbirine yakın görünüyor. Net FPS ve %1 Low farkını görmek için Intel PresentMon'u başlatıp oyunun aynı sahnesinde 15 saniyelik test alabilirsin.`,
    metrics,
  };
}
