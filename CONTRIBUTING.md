# Contributing to FrameForge

Thank you for helping make **FrameForge** the most accurate, transparent, and anti-cheat-safe PC game optimizer ever built!

## Core Engineering Principles

Before opening a PR, please ensure your contribution respects FrameForge's non-negotiable standards:

1. **Zero Placebo Tweaks:** Every optimization must have measurable GPU, CPU, VRAM, frame-pacing, or latency impact. No snake-oil registry scripts or "RAM cleaner" myths.
2. **100% Anti-Cheat Safe:** Never introduce DLL injection, memory patching, or kernel drivers (`WinRing0`). Stick to user-space Windows APIs, Intel PresentMon ETW, and format-preserving offline config editing.
3. **Calm, Eye-Friendly UX:** Preserve FrameForge's matte graphite design language (`DESIGN.md`) — generous whitespace, readable typography, and zero neon visual clutter.
4. **Full Bilingual Support:** Add both Turkish (`tr`) and English (`en`) strings in `src/lib/i18n.ts` for any new UI text.

## Local Development Setup

### Prerequisites
- **Windows 10/11 (x64)**
- **Node.js 20+**
- **Rust stable toolchain** (`rustup.rs`) + **Visual Studio 2022 C++ Build Tools**
- **WebView2 Runtime** (pre-installed on Windows 11)

### Run in Dev Mode
```powershell
git clone https://github.com/MeTheHan/FrameForge.git
cd frameforge
npm install
npm run tauri dev
```

### Verify Before Opening a PR
```powershell
npx tsc --noEmit
cd src-tauri
cargo check
```

## High-Impact Ways to Contribute

- **Add a Game Pareto Profile:** Add a verified `SettingSpec` table in `src-tauri/src/pareto.rs` and config discovery rules in `src-tauri/src/games.rs` (include real-world FPS/VRAM benchmarks in your PR!).
- **Expand Store & Config Discovery:** Improve path detection for GOG, EA App, Ubisoft Connect, Epic, or indie engines.
- **Contribute to Open Distillation Data:** Submit verified, anonymized PC optimization Q&A examples to `training/seed_distillation_dataset.jsonl` for the open `FrameForge-1.5B` model.
- **Translations & Bug Fixes:** Fix edge cases across AMD/Intel/NVIDIA GPUs and Windows 10/11 laptops.
