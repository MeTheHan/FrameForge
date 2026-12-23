<div align="center">

<img src="./assets/header.svg" alt="FrameForge — Closed-Loop Self-Learning AI PC Game Optimizer" width="100%" />

<br />
<br />

<a href="https://github.com/MeTheHan/FrameForge/releases/latest">
  <img src="https://img.shields.io/badge/Download_Windows_.exe-v11.0.0_(2.5_MB)-38bdf8?style=for-the-badge&logo=windows&logoColor=0b0e14" alt="Download FrameForge for Windows" />
</a>
&nbsp;
<a href="https://methehan.github.io/FrameForge/">
  <img src="https://img.shields.io/badge/Visit_Official_Website-methehan.github.io/FrameForge-34d399?style=for-the-badge&logo=googlechrome&logoColor=0b0e14" alt="FrameForge Official Website" />
</a>

<br />
<br />

[![GitHub Stars](https://img.shields.io/github/stars/MeTheHan/FrameForge?style=flat-square&logo=github&color=38bdf8&labelColor=131722)](https://github.com/MeTheHan/FrameForge/stargazers)
[![GitHub Forks](https://img.shields.io/github/forks/MeTheHan/FrameForge?style=flat-square&logo=github&color=34d399&labelColor=131722)](https://github.com/MeTheHan/FrameForge/network/members)
[![License: MIT](https://img.shields.io/badge/License-MIT-34d399?style=flat-square&labelColor=131722)](./LICENSE)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-38bdf8?style=flat-square&logo=tauri&logoColor=white&labelColor=131722)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-Native_Core-f97316?style=flat-square&logo=rust&logoColor=white&labelColor=131722)](https://www.rust-lang.org/)
[![React 19](https://img.shields.io/badge/React-19_+_TypeScript-61dafb?style=flat-square&logo=react&logoColor=white&labelColor=131722)](https://react.dev/)
[![Platform](https://img.shields.io/badge/Platform-Windows_10_%2F_11_(x64)-a78bfa?style=flat-square&labelColor=131722)](#-quick-start)

<br />

[See It In Action](#-see-it-in-action) · [Why FrameForge?](#-why-frameforge) · [Features](#-features) · [Architecture](#-architecture) · [Quick Start](#-quick-start) · [Train Your AI](#-technical-deep-dives) · [Security](./SECURITY.md)

<br />

<a href="https://github.com/MeTheHan/FrameForge/releases/latest">
  <img src="./assets/hero-banner.jpg" alt="FrameForge Desktop Showcase" width="100%" />
</a>

</div>

---

## 🎬 See It In Action

<div align="center">
  <img src="./assets/demo.gif" alt="FrameForge Closed-Loop Optimization Workflow" width="100%" />
</div>

> **Scan verified games across 9 stores → Calibrate to your real silicon & personal ML weights → Apply 4D Pareto or surgical AI config patches with SHA-256 original backup → Prove real FPS, 1% Low, VRAM & thermal gains with Intel PresentMon ETW.**

---

## ⚡ Why FrameForge?

Most PC "game optimizers" fall into two broken extremes: static lookup tables that treat a 45W ultrabook GPU the same as a 115W desktop card, or sketchy registry/RAM-cleaner placebo apps that ship vulnerable kernel drivers (`WinRing0.sys`) and risk anti-cheat bans.

**FrameForge** takes a strict systems-engineering approach — measuring your **real silicon throughput**, adapting via **local closed-loop machine learning**, editing game config files offline with **SHA-256 untouched original rollback**, and proving whether optimizations actually worked using **Intel PresentMon ETW**.

| Capability | **FrameForge v10.1** | NVIDIA App / GFE | Generic "FPS Boosters" | Manual `.ini` Tweaking |
| :--- | :---: | :---: | :---: | :---: |
| **GPU Vendor Support** | NVIDIA, AMD & Intel | NVIDIA only | Mixed | All |
| **Real Silicon Calibration (45W vs 115W)** | ✅ 5s WebGL2 + Rust IPC | ❌ Static GPU name table | ❌ None | ❌ Guesswork |
| **4D Visual-to-FPS Pareto Solver** | ✅ Preserves textures, cuts fog/blur | ⚠️ Opaque slider | ❌ Placebo tweaks | ⚠️ Hours of testing |
| **Self-Learning Local ML Weights** | ✅ Adapts from your sessions | ❌ Static | ❌ None | ❌ None |
| **Autonomous ReAct AI + Custom Patching** | ✅ Reads raw configs + 1-click patch | ❌ None | ❌ None | ❌ Manual |
| **Anti-Cheat Safety (Vanguard / EAC / BE)** | ✅ 0 DLL injection · 0 kernel drivers | ✅ Official | ⚠️ Often flags/hooks | ✅ Manual |
| **1-Click Untouched Original Rollback** | ✅ SHA-256 Original Baseline Vault | ⚠️ Overwrites | ❌ Rarely reversible | ❌ Manual backups |
| **Before vs After FPS & 0.1% Low Proof** | ✅ PresentMon ETW + PNG Card | ⚠️ Overlay only | ❌ None | ❌ External tools |
| **Installer Size & Footprint** | **~2.5 MB** native Rust | ~450+ MB | ~150+ MB + ads | — |

---

## ✨ Features

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🎯 4D Pareto Solver + Self-Learning ML</h3>
      <p>
        Evaluates every graphics setting across <b>(GPU, CPU, VRAM, Visual Fidelity)</b>. Keeps textures crisp when DXGI VRAM headroom allows while trimming low-value GPU killers (Volumetric Fog, Reflections, Lumen GI). Online gradient ML (<code>ml_learner.rs</code>) automatically adapts GPU, CPU, VRAM, and thermal weights after every telemetry session and 5-second Silicon Benchmark.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>🧠 Autonomous Multi-Step AI v10 + Distillation</h3>
      <p>
        A ReAct agent with <b>6 live native inspection tools</b> (raw game config reader, live sensors, background process scanner, shader cache &amp; DLSS DLL inspector, telemetry history, Pareto solver), persistent local memory, and <b>1-click surgical config patching</b>. Works locally or with free <b>Gemini 2.5 Flash</b>, <b>DeepSeek-R1</b>, <b>Qwen 3</b>, <b>Ollama</b> &amp; <b>LM Studio</b> — plus 1-click LoRA distillation (<code>👍</code>) to train your own ~950 MB model.
      </p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📊 Zero-Injection Telemetry &amp; Impact Proof</h3>
      <p>
        Streams real-time <b>Intel PresentMon ETW</b> (<code>Avg FPS</code>, <code>1% Low</code>, <code>0.1% Low</code>, Stutter %, and Digital Foundry-style <code>S/A/B/C/D</code> Frame-Pacing Grade), DXGI VRAM budget, dynamic <code>nvml.dll</code>, and Win32 PDH universal GPU load. Includes an <b>Active AI Coach</b> (what happened → why → 1-click fix), 15-second guided <b>Before vs After Verdict</b>, exportable 1200×630 PNG benchmark cards, and a draggable click-to-close <b>Micro-HUD</b>.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>🛡️ 9-Store Scanner &amp; SHA-256 Rollback Vault</h3>
      <p>
        Auto-discovers genuinely installed games across <b>Steam, Epic, Riot, Ubisoft, Rockstar, GOG, EA, Xbox &amp; custom folders</b> with strict physical executable verification (zero ghost/uninstalled games) + 10,000+ Ludusavi config manifest sync. Every edit archives your untouched original file with SHA-256 verification, blocks writes while the game is running, and provides a permanent <b>Restore Unoptimized Original</b> button + Steam Cloud read-only lock &amp; UE4/5 <code>Engine.ini</code> Stutter-Killer.
      </p>
    </td>
  </tr>
</table>

---

## 🏗️ Architecture

FrameForge separates its serene, GPU-light **React 19 + Tailwind v4** interface from a high-performance **native Rust (Tauri v2)** systems core communicating purely through user-space Windows APIs.

```mermaid
flowchart TD
    UI["React 19 + TypeScript UI\n(Games · AI Engineer · Performance · System Health · Vault)"]
    IPC["Tauri v2 Typed IPC Bridge"]

    subgraph RUST["Native Rust Core (src-tauri/src)"]
        HW["Hardware & Silicon Bench\n(hardware.rs · silicon_bench.rs)"]
        TEL["Zero-Injection Telemetry\n(telemetry.rs · presentmon.rs · gpu_pdh.rs)"]
        ML["Self-Learning ML & Distillation\n(ml_learner.rs)"]
        PAR["4D Pareto & UE5 Engine\n(pareto.rs · ue_tuner.rs · games.rs)"]
        AI["Autonomous Multi-Step ReAct AI\n(ai_advisor.rs · 6 Live Tools)"]
        CFG["Atomic Config & SHA-256 Vault\n(config_engine.rs · shader_cache.rs)"]
    end

    subgraph OS["Windows User-Space & Local Storage (Zero Kernel Drivers)"]
        WIN["DXGI · nvml.dll · Win32 PDH\nntdll.dll Timer · PresentMon ETW"]
        DISK["Game Configs (.ini/.json/.xml/.cfg)\nSHA-256 Original Vault · ml_weights.json"]
        LLM["Optional Neural LLMs\n(Gemini · DeepSeek · Qwen · Ollama · LM Studio)"]
    end

    UI <--> IPC
    IPC <--> HW
    IPC <--> TEL
    IPC <--> PAR
    IPC <--> AI
    IPC <--> CFG

    HW --> WIN
    TEL --> WIN
    TEL -->|"Real Session Feedback"| ML
    HW -->|"5s Silicon Score"| ML
    ML -->|"Learned PC Weights"| PAR
    AI -->|"ReAct Tool Probes"| TEL
    AI -->|"Read Raw Configs"| CFG
    AI <-->|"Strict JSON + Tool Calls"| LLM
    PAR --> CFG
    CFG -->|"Game-Closed Guard + SHA-256"| DISK
```

---

## 🔍 Technical Deep-Dives

<details>
<summary><b>🛡️ Security, Anti-Cheat Safety &amp; Zero-Driver Diagnostics</b></summary>
<br />

- **Zero DLL Injection:** FrameForge never attaches to game processes or hooks DirectX/Vulkan rendering. The **Micro-HUD** runs as an independent transparent Tauri desktop window, and FPS/frame-time capture uses official **Intel PresentMon Console ETW** (`--output_stdout`).
- **Zero Kernel Drivers (`WinRing0` Free):** Vulnerable BYOVD drivers like `WinRing0.sys` are intentionally avoided so Riot Vanguard, Easy Anti-Cheat, BattlEye, VAC, and Windows Defender remain 100% happy.
- **Low-Level User-Space Inspection:** Measures live Windows Timer Resolution via `ntdll.dll::NtQueryTimerResolution`, checks DWM Multi-Plane Overlay (MPO) state (`OverlayTestMode`), and inspects CPU Hybrid / AMD 3D V-Cache topology safely.
- **Atomic Config Protection:** Refuses to edit any file if the target game `.exe` is running, preserves formatting/comments across INI/JSON/XML/Valve-KV/CFG files, and locks the very first pre-FrameForge snapshot as `isOriginalBaseline: true` for instant one-click recovery.

</details>

<details>
<summary><b>🤖 AI Brain Size vs Intelligence &amp; Training Your Own ~950 MB Model (FrameForge-1.5B)</b></summary>
<br />

FrameForge ships with an in-app **AI Brain Picker & Beginner API Guide** (`AI Engineer → Choose AI Brain`):

| Option | Disk Size | Gaming RAM/VRAM | Best For |
| :--- | :---: | :---: | :--- |
| **Free Cloud (Gemini 2.5 Flash / DeepSeek-R1 / Qwen 3 / Groq)** | **0 MB** | **0 MB** | Maximum intelligence with zero impact on gaming FPS |
| **Compact Local `qwen2.5:1.5b` / `deepseek-r1:1.5b` (Q4)** | ~980 MB – 1.1 GB | ~1.5 GB | Offline privacy under 1 GB |
| **Compact Local `qwen2.5:3b` (Q4)** | ~1.9 GB | ~2.6 GB | Best offline balance of size, reasoning & tool calling |
| **Local `qwen2.5:7b` (Q4)** | ~4.7 GB | ~5.5 GB | High-VRAM (8 GB+) offline rigs |

**Distill & Train Your Own ~950 MB Specialist Model (`FrameForge-1.5B`):**
1. Click **`👍 Add to 1.5B Training Set`** under great Gemini/DeepSeek/Qwen answers in the AI tab (anonymized ChatML saved to `%APPDATA%\FrameForge\distillation_dataset.jsonl`).
2. Upload your dataset + [`training/FrameForge_1_5B_Colab_Trainer.ipynb`](./training/FrameForge_1_5B_Colab_Trainer.ipynb) (or [`training/finetune_frameforge_1_5b.py`](./training/finetune_frameforge_1_5b.py)) to **Google Colab (Free T4 GPU)** and click **Run All**.
3. Import the exported ~950 MB `Q4_K_M` `.gguf` into Ollama — FrameForge auto-detects it immediately.

Want zero-key cloud AI for your own fork/deployment? Deploy the included 30-line free Cloudflare Worker proxy in [`cloudflare-ai-gateway/`](./cloudflare-ai-gateway/README.md).

</details>

<details>
<summary><b>❓ Frequently Asked Questions (FAQ)</b></summary>
<br />

**Q: Can FrameForge get me banned in VALORANT, CS2, Apex, or Warzone?**
No. FrameForge never injects code, never modifies memory, never installs kernel drivers, and never touches game files while a game is running. It edits standard user settings files (the exact same files the in-game Graphics menu writes to) while the game is closed.

**Q: What if I don't like the optimized settings?**
Click the permanent **Restore Unoptimized Original** button on any game page (or restore any historical backup from **Settings & Vault**). FrameForge restores the exact SHA-256 verified file from before its very first edit.

**Q: Does it work on AMD Radeon and Intel Arc GPUs, or laptops?**
Yes. VRAM budgets come from universal Windows DXGI, GPU utilization falls back cleanly to Win32 PDH on AMD/Intel GPUs, and the 5-second Silicon Benchmark catches laptop power-limit differences (e.g. 45W vs 115W TGP) automatically.

**Q: Does FrameForge require an API key or internet connection?**
No. Hardware diagnostics, 9-store game scanning, 4D Pareto optimization, 5-second Silicon Calibration, Self-Learning ML, Live Telemetry Coach, and Local AI all work 100% offline. Cloud AI (Gemini / DeepSeek / Qwen / Groq), PresentMon download, Ludusavi sync, and GitHub update checks are completely optional.

</details>

---

## 🚀 Quick Start

### Option 1: Download Pre-Built Windows Release (Recommended)

1. Go to [**Releases**](https://github.com/MeTheHan/FrameForge/releases/latest).
2. Download either:
   - **`FrameForge_x.x.x_x64-setup.exe`** (~2.5 MB NSIS Windows Installer), or
   - **`frameforge.exe`** (Portable — run directly, zero installation).
3. Launch FrameForge, run the **5-second Silicon Benchmark** in **System Health**, and optimize any detected game in 1 click.

### Option 2: Build From Source (Local Development)

**Prerequisites:** Windows 10/11 (x64), [Node.js 20+](https://nodejs.org/), [Rust stable](https://rustup.rs/), and Visual Studio 2022 C++ Build Tools.

```powershell
# 1. Clone the repository
git clone https://github.com/MeTheHan/FrameForge.git
cd frameforge

# 2. Install frontend dependencies
npm install

# 3. Run in live development mode (hot-reload React + Rust backend)
npm run tauri dev

# 4. Build optimized release .exe + NSIS Windows installer
npm run tauri build
```

Release binaries are generated at:
- Portable executable: `src-tauri/target/release/frameforge.exe`
- Windows NSIS installer: `src-tauri/target/release/bundle/nsis/FrameForge_11.0.0_x64-setup.exe`

---

## ⭐ Star History

<div align="center">
  <a href="https://star-history.com/#MeTheHan/FrameForge&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=MeTheHan/FrameForge&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=MeTheHan/FrameForge&type=Date" />
      <img alt="FrameForge Star History Chart" src="https://api.star-history.com/svg?repos=MeTheHan/FrameForge&type=Date&theme=dark" width="100%" />
    </picture>
  </a>
</div>

---

<div align="center">

If **FrameForge** boosted your 1% Low FPS or saved your frametimes, consider leaving a ⭐ on GitHub!

Released under the [MIT License](./LICENSE) · Built with Rust, Tauri v2, and React 19 · **Zero Placebo · Zero Injection**

</div>
