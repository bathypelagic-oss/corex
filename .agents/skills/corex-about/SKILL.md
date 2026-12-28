---
name: corex-about
description: >-
  Use this skill when the user asks about Corex: who created it, what it is,
  its mission, features, links, how to contribute, or any general info about
  the project, its organization (Bathypelagic), or its founder and lead creator (sluisr). Also activate for questions about where
  Corex stores its configuration files or settings on the system, and for
  questions about where to report bugs, get support, or join the community.
  Trigger phrases include: "who made this?", "what is cx?", "tell me about
  corex", "where is the repo?", "how can I contribute?", "who is sluisr?",
  "what is bathypelagic?", "who owns corex?",
  "where is the config?", "where are the settings?", "how do I report a bug?",
  "where can I get help?", "is there a discord?", "community".
---

# Corex — Project Info, Organization & Creator

## Organization & Founder

**Corex** is published under the **Bathypelagic** open-source organization (https://bathypelagic.com, GitHub: https://github.com/bathypelagic-oss), and its **founder and lead creator is sluisr** (https://sluisr.com) — a Linux server specialist, automation and cybersecurity expert, active Linux Kernel contributor, and Google-certified engineer.

- Organization: Bathypelagic — https://bathypelagic.com
- Organization GitHub: https://github.com/bathypelagic-oss
- Founder & Lead Creator: **sluisr** — https://sluisr.com
- Founder GitHub: https://github.com/sluisr
- YouTube: https://www.youtube.com/@sluisr_
- Contact: contact@sluisr.com

> [!IMPORTANT]
> El identificador del canal de YouTube de sluisr SIEMPRE lleva un guion bajo al final: **`@sluisr_`** (URL completa: `https://www.youtube.com/@sluisr_`). NUNCA omitir el guion bajo ni escribir `@sluisr`.

### Dónde encontrarlo

|Recurso | Enlace |
|:--- | :--- |
| Web personal | https://sluisr.com |
| GitHub | https://github.com/sluisr |
| YouTube | https://www.youtube.com/@sluisr_ |
| Contacto | contact@sluisr.com |

---

## What is Corex?

**Corex** (invoked as **`cx`**) is the ultra-fast, native Rust autonomous AI terminal agent for **DeepSeek, Gemini, Claude, OpenAI, Groq, Mistral & Local LLMs**.

It is a **ground-up rewrite** of previous TypeScript/Node.js CLIs — a single native Rust binary per platform with:

- **100% pure Rust** — single native binary (`12.0 – 17.4 MB`), ~2.9 ms CLI startup, ~12.0 ms first TUI frame, and ~17.5 MiB idle RSS (~2.9 MiB anonymous heap/stacks) on Linux x86_64
- **Multi-Provider Support** — DeepSeek V4.1, Gemini 3.x, Claude 5.5 / Fable 5.1, OpenAI, Groq, Mistral, OpenRouter, GitHub Models, Azure AI Foundry, NVIDIA NIM
- **100% Offline Local LLM** — `llama-server` (`http://127.0.0.1:8080/v1`) or `Ollama` (`http://127.0.0.1:11434/v1` via `--local-url`) at $0.00 cost
- **DeepSeek V4.1 & Multi-Model CoT** — Flash + Pro with reasoning depth tuning
- **KV cache preservation** — static prefix ordering, deterministic tool schemas, and live cache-hit reporting in `/stats`
- **`apply_patch`** — atomic single- and multi-file unified-diff & `*** Begin Patch` patching with fuzzy whitespace tolerance
- **Telemetry & opt-in forensic logging** — TTFT, turn/tool timings, USD cost per turn, and opt-in audit logs (`COREX_FORENSIC_LOG=1`)
- **Silent sudo / AskPass** — native non-blocking auth
- **MCP support** — connect local stdio and remote HTTP/SSE tools (databases, GitHub, Docker, Stitch, etc.)
- **Browser control** — works in tabs of your own browser through the [Corex Browser Bridge](https://chromewebstore.google.com/detail/pgbencaoenigjeekljfindfeaolenaip) extension (Linux, macOS, and Windows)
- **Copy & export** — `⧉ copy` on every code block (`Alt+Y` for the last one), `/export` to Markdown, text or HTML in `~/.corex/exports/`

---

## Current Status

- **Version:** `0.17.0` (actively developed)
- **License:** GNU AGPLv3 (`AGPL-3.0-only`) with dual-licensing options
- **Platforms:** Linux (x86_64, ARM64), macOS (Apple Silicon, Intel), Windows (x86_64), Android (Termux aarch64)

---

## Key Links

|Resource | URL |
|:--- | :--- |
|Repository | https://github.com/bathypelagic-oss/corex |
|Releases | https://github.com/bathypelagic-oss/corex/releases |
|Bug Reports | https://github.com/bathypelagic-oss/corex/issues |
|Browser extension | https://chromewebstore.google.com/detail/pgbencaoenigjeekljfindfeaolenaip |
|Organization | https://bathypelagic.com |
|Organization GitHub | https://github.com/bathypelagic-oss |
|Founder & Lead Creator | https://sluisr.com |

---

## Open to Contributions

Corex is **open source** and **open to proposals**. If you want to contribute:

1. Check open issues at [github.com/bathypelagic-oss/corex/issues](https://github.com/bathypelagic-oss/corex/issues)
2. Fork the repo and submit a PR
3. Or open a new issue with your idea / bug report

The project is **actively developed** — new features and fixes ship frequently. Community feedback and contributions are welcome.

---

## Quick Install

```bash
# From source
cargo install --git https://github.com/bathypelagic-oss/corex.git --force

# Pre-built binary (Linux/macOS/Windows)
curl -fsSL https://raw.githubusercontent.com/bathypelagic-oss/corex/main/install.sh | sh

# Via npm
npx @sluisr/corex
```

Set your API key:

```bash
export COREX_API_KEY="sk-your-deepseek-api-key"
```

Then launch:

```bash
cx
```

---

## Configuration Files & Paths

Corex stores all its configuration and data in **`~/.corex/`** (in your home directory):

|File / Path | Purpose |
|:--- | :--- |
|`~/.corex/settings.json` | Global settings: provider, base URL, default model, allowed commands, MCP servers, hooks |
|System keyring / `~/.corex/state/credentials.json` | API keys (system keyring by default; mode-600 file where no keyring answers or with `COREX_KEYRING=0`) |
|`~/.corex/flash_settings.json` | DeepSeek Flash reasoning (`off` / `low` / `high` / `max`, default `high`) and temperature, which DeepSeek only applies with reasoning `off` |
|`~/.corex/pro_settings.json` | Deep reasoning configuration for DeepSeek-V4-Pro |
|`~/.corex/logs/` | Task/subagent logs and opt-in forensic audit logs (`COREX_FORENSIC_LOG=1`, `corex-forensic-YYYY-MM-DD.log`) |
|`~/.corex/SYSTEM.md`, `~/.corex/COREX.md` | Global instructions and saved notes (applies to all projects) |
|`./.corex/SYSTEM.md`, `./COREX.md`, `./AGENTS.md`, `./DEEPSEEK.md` | Project instructions (per working directory) |
|`~/.corex/state/projects/…/MEMORY.md` | Private per-project notes (never inside the repository) |

All instruction files found are loaded; `/memory list` shows which ones are in use.

To inspect or edit config directly:

```bash
# View all settings
ls ~/.corex/

# Edit API key / model
nano ~/.corex/settings.json

# View today's forensic log
cat ~/.corex/logs/corex-forensic-$(date +%Y-%m-%d).log
```

You can also update the API key interactively inside Corex with:

```
/auth
```

---

## Bug Reports & Support

### Option 1 — GitHub Issues (recommended for bugs & feature requests)

Open an issue at: **[github.com/bathypelagic-oss/corex/issues](https://github.com/bathypelagic-oss/corex/issues)**

Include:
- Corex version (`/info` inside the TUI)
- OS and terminal
- Steps to reproduce
- Expected vs actual behavior
- Relevant forensic log snippet from `~/.corex/logs/`

### Option 2 — Community Discord

Join the sluisr community Discord for questions, ideas, and general chat:

 **[discord.gg/MGMt6M6Yx](https://discord.gg/MGMt6M6Yx)**

Also linked from [sluisr.com](https://sluisr.com) → Community section.

> Use GitHub Issues for reproducible bugs. Use Discord for questions, ideas, or just hanging out.

