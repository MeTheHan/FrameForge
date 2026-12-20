# Security & Anti-Cheat Safety Policy

## Anti-Cheat Safety Guarantee (Zero-Injection · Zero-Driver)

FrameForge is architected from the ground up to remain **100% safe alongside kernel-level anti-cheat systems** including Riot Vanguard, Easy Anti-Cheat (EAC), BattlEye, VAC, and RICOCHET:

- **Zero DLL Injection / Process Hooking:** FrameForge never injects DLLs, patches game memory, or hooks DirectX/Vulkan `Present()` pipelines.
- **Zero Unsigned Kernel Drivers:** FrameForge never installs or loads `WinRing0.sys` or vulnerable BYOVD drivers. All hardware telemetry uses pure Windows user-space APIs (`DXGI`, dynamic `nvml.dll`, Win32 `PDH`, `ntdll.dll::NtQueryTimerResolution`, and official Intel PresentMon ETW `--output_stdout`).
- **Write-Lock Guard:** FrameForge refuses to modify any game configuration file while the target game executable is running.
- **Atomic SHA-256 Original Baseline Vault:** Before modifying any game configuration file, FrameForge archives the untouched pre-optimization file with a SHA-256 checksum so you can restore the original state in one click.
- **Local-First Privacy:** API keys (if configured for Gemini, OpenRouter, Groq, or OpenAI), long-term AI memory, and ML weights are stored exclusively in `%APPDATA%\FrameForge\`. No telemetry or personal data is ever transmitted automatically.

## Supported Versions

| Version | Supported |
| ------- | --------- |
| `10.x`  | ✅ Actively supported |
| `< 10.0`| ❌ Upgrade to latest release |

## Reporting a Vulnerability

If you discover a security vulnerability (for example: path traversal in config/backup operations, command injection, unsafe URL opening, or unintended privilege escalation):

1. **Do NOT open a public GitHub issue** for active security vulnerabilities.
2. Report it privately via **GitHub Security Advisories** ("Security" tab → "Report a vulnerability").
3. Include clear reproduction steps, affected file/command, and potential impact.

We aim to acknowledge reports within **48 hours** and release a patched build promptly.
