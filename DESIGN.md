# FrameForge Apex — Brand & Design System (`DESIGN.md`)

## Philosophy
Synthesized from Linear's obsidian software-craft luxury, Raycast's tactile command-palette chrome, and hardware telemetry instrumentation precision.

## Surface Ladder
- **Canvas**: `#060709` (True obsidian near-black)
- **Chrome / Sidebar / Titlebar**: `#0a0c10`
- **Surface 1 (Card)**: `#0e1117` with specular top hairline `inset 0 1px 0 rgba(255,255,255,0.06)`
- **Surface 2 (Elevated / Interactive)**: `#141821`
- **Hairline Border**: `rgba(255,255,255,0.068)` (Hover: `rgba(34,211,238,0.28)`)

## Brand Accents
- **Primary CTA**: Crisp high-contrast Pure White `#f8fafc` with `#060709` ink (Raycast/Linear signature)
- **Precision Telemetry Signal**: Electric Cyan `#22d3ee`
- **Semantic States**: Emerald `#34d399` (Verified/Gain), Amber `#fbbf24` (Warning/Thermal), Rose `#fb7185` (Critical/Spillover), Indigo `#818cf8` (CPU/AI)

## Typography
- Primary UI: `Inter`, `Segoe UI Variable`, system sans with `font-feature-settings: "cv11", "ss03", "calt"`
- Telemetry & Metrics: `JetBrains Mono`, `Cascadia Code`, monospace with `font-variant-numeric: tabular-nums` (zero horizontal jitter on live updates)
- Headlines: Tight negative tracking (`-0.025em` to `-0.035em`)

## Motion Physics
- Navigation & Tab pills: Spring `stiffness: 440, damping: 34, mass: 0.8`
- View transitions: GPU-only `opacity` + `translateY(6px)` in `180ms` cubic-bezier `[0.16, 1, 0.3, 1]`
- Zero layout thrashing during live telemetry updates.
