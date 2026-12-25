import type { HardwareProfile, TelemetrySession } from "../types";

/**
 * Generates a high-resolution (1200x630) branded FrameForge A/B Performance Proof Card PNG
 * ready to share on Discord, Reddit, X, or YouTube! Zero external dependencies.
 */
export function downloadPerformanceCardPng(
  before: TelemetrySession,
  after: TelemetrySession,
  hw: HardwareProfile | null
) {
  const w = 1200;
  const h = 630;
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  // Obsidian background with restrained top horizon glow
  ctx.fillStyle = "#060709";
  ctx.fillRect(0, 0, w, h);

  const glow = ctx.createRadialGradient(w * 0.5, -80, 40, w * 0.5, -40, 680);
  glow.addColorStop(0, "rgba(34, 211, 238, 0.16)");
  glow.addColorStop(0.6, "rgba(99, 102, 241, 0.06)");
  glow.addColorStop(1, "rgba(6, 7, 9, 0)");
  ctx.fillStyle = glow;
  ctx.fillRect(0, 0, w, h);

  // Outer card frame
  ctx.strokeStyle = "rgba(255, 255, 255, 0.1)";
  ctx.lineWidth = 2;
  roundRect(ctx, 28, 28, w - 56, h - 56, 24);
  ctx.stroke();

  // Header Brand Mark
  ctx.fillStyle = "#22d3ee";
  ctx.font = "700 22px Inter, Segoe UI, sans-serif";
  ctx.fillText("FRAMEFORGE", 68, 86);

  ctx.fillStyle = "#71717a";
  ctx.font = "500 15px Inter, Segoe UI, sans-serif";
  ctx.fillText("CLOSED-LOOP AI GAME OPTIMIZER · ZERO-INJECTION VERIFIED", 225, 85);

  // Game Title
  ctx.fillStyle = "#ffffff";
  ctx.font = "700 42px Inter, Segoe UI, sans-serif";
  ctx.fillText(after.gameName || before.gameName, 68, 152);

  // Hardware Spec Line
  const gpuName = hw?.primaryGpu?.name ?? "PC GPU";
  const cpuName = hw?.cpu.name ?? "PC CPU";
  ctx.fillStyle = "#a1a1aa";
  ctx.font = "500 18px Inter, Segoe UI, sans-serif";
  ctx.fillText(`${gpuName}  ·  ${cpuName}`, 68, 188);

  // 4 Big Metric Comparison Cards (smart fallback so empty FPS or 0% hybrid-laptop VRAM never looks broken!)
  const hasFps = Boolean(before.analysis.avgFps || after.analysis.avgFps);
  const hasVram =
    before.analysis.maxVramPressurePct > 0 || after.analysis.maxVramPressurePct > 0;

  const cards = [
    hasFps
      ? {
          label: "ORTALAMA FPS (ETW)",
          beforeVal: before.analysis.avgFps ? `${before.analysis.avgFps}` : "—",
          afterVal: after.analysis.avgFps ? `${after.analysis.avgFps}` : "—",
          accent: "#34d399",
        }
      : {
          label: "ORTALAMA GPU YÜKÜ",
          beforeVal:
            before.analysis.avgGpuPct !== null
              ? `%${Math.round(before.analysis.avgGpuPct)}`
              : "—",
          afterVal:
            after.analysis.avgGpuPct !== null
              ? `%${Math.round(after.analysis.avgGpuPct)}`
              : "—",
          accent: "#34d399",
        },
    hasVram
      ? {
          label: "DXGI VRAM BASINCI",
          beforeVal: `%${Math.round(before.analysis.maxVramPressurePct)}`,
          afterVal: `%${Math.round(after.analysis.maxVramPressurePct)}`,
          accent: "#22d3ee",
        }
      : {
          label: "ORTALAMA CPU YÜKÜ",
          beforeVal: `%${Math.round(before.analysis.avgCpuPct)}`,
          afterVal: `%${Math.round(after.analysis.avgCpuPct)}`,
          accent: "#22d3ee",
        },
    {
      label: "PEAK TEK ÇEKİRDEK CPU",
      beforeVal: `%${before.analysis.avgPeakCorePct}`,
      afterVal: `%${after.analysis.avgPeakCorePct}`,
      accent: "#818cf8",
    },
    {
      label: "MAX GPU SICAKLIK",
      beforeVal: before.analysis.maxGpuTempC ? `${before.analysis.maxGpuTempC}°C` : "—",
      afterVal: after.analysis.maxGpuTempC ? `${after.analysis.maxGpuTempC}°C` : "—",
      accent: "#fbbf24",
    },
  ];

  const cardW = 250;
  const cardH = 215;
  const gap = 22;
  const startX = 68;
  const startY = 235;

  cards.forEach((c, idx) => {
    const x = startX + idx * (cardW + gap);
    ctx.fillStyle = "#0e1117";
    roundRect(ctx, x, startY, cardW, cardH, 16);
    ctx.fill();

    ctx.strokeStyle = "rgba(255,255,255,0.085)";
    ctx.lineWidth = 1.5;
    roundRect(ctx, x, startY, cardW, cardH, 16);
    ctx.stroke();

    ctx.fillStyle = "#94a3b8";
    ctx.font = "600 13px Inter, Segoe UI, sans-serif";
    ctx.fillText(c.label, x + 22, startY + 38);

    ctx.fillStyle = "#71717a";
    ctx.font = "500 14px Inter, Segoe UI, sans-serif";
    ctx.fillText("Önce", x + 22, startY + 78);

    ctx.fillStyle = "#d4d4d8";
    ctx.font = "700 28px Consolas, monospace";
    ctx.fillText(c.beforeVal, x + 22, startY + 110);

    ctx.fillStyle = "#71717a";
    ctx.font = "500 14px Inter, Segoe UI, sans-serif";
    ctx.fillText("Sonra (Pareto AI)", x + 22, startY + 148);

    ctx.fillStyle = c.accent;
    ctx.font = "700 36px Consolas, monospace";
    ctx.fillText(c.afterVal, x + 22, startY + 190);
  });

  // Footer Summary Bar
  ctx.fillStyle = "#0b0e15";
  roundRect(ctx, 68, 484, w - 136, 78, 14);
  ctx.fill();
  ctx.strokeStyle = "rgba(34, 211, 238, 0.25)";
  ctx.stroke();

  ctx.fillStyle = "#22d3ee";
  ctx.font = "600 15px Inter, Segoe UI, sans-serif";
  ctx.fillText(
    `Teşhis Geçişi:  ${before.analysis.primaryBottleneck}  →  ${after.analysis.primaryBottleneck}`,
    92,
    518
  );
  ctx.fillStyle = "#71717a";
  ctx.font = "500 13px Inter, Segoe UI, sans-serif";
  ctx.fillText(
    `FrameForge v11.2 · Anti-Cheat Safe (Vanguard & EAC Compatible) · ${new Date().toLocaleDateString("tr-TR")}`,
    92,
    544
  );

  const link = document.createElement("a");
  const safeName = (after.gameName || "game")
    .replace(/[^a-zA-Z0-9_-]/g, "_")
    .toLowerCase();
  link.download = `FrameForge_AB_${safeName}.png`;
  link.href = canvas.toDataURL("image/png");
  link.click();
}

function roundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number
) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.lineTo(x + w - r, y);
  ctx.quadraticCurveTo(x + w, y, x + w, y + r);
  ctx.lineTo(x + w, y + h - r);
  ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  ctx.lineTo(x + r, y + h);
  ctx.quadraticCurveTo(x, y + h, x, y + h - r);
  ctx.lineTo(x, y + r);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.closePath();
}
