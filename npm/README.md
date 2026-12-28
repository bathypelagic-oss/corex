# @sluisr/corex (`cx` & `cxs`)

> **Corex** — High-performance autonomous terminal agent for software engineering & server infrastructure automation (DeepSeek, Gemini, Claude, OpenAI & Local LLMs), written in native Rust and published under **[Bathypelagic](https://bathypelagic.com)**.

[![npm version](https://img.shields.io/npm/v/@sluisr/corex?color=blue)](https://www.npmjs.com/package/@sluisr/corex)
[![License](https://img.shields.io/badge/license-AGPL--3.0-blue)](https://github.com/bathypelagic-oss/corex/blob/main/LICENSE)

## Installation

Install globally via npm:

```bash
npm install -g @sluisr/corex
```

Or run directly without installing using `npx`:

```bash
npx @sluisr/corex
```

## Usage

Launch Corex in any project directory with `cx` (or `corex`):

```bash
cx
```

Open the Fleet & SysAdmin console (`cxs` or `cx --fleet`):

```bash
cxs
```

Or execute non-interactive tasks:

```bash
cx -p "Analyze this project and run all unit tests"
```

## Highlights

* **Native Rust Binary:** Single standalone native binary per platform (`12.0 – 17.4 MB`) with ~2.9 ms CLI startup, ~12.0 ms first TUI frame, and ~17.5 MiB idle resident memory (~2.9 MiB anonymous heap/stacks) on Linux x86_64.
* **Multi-Provider Support:** DeepSeek V4.1 (`deepseek-flash`, `deepseek-v4-pro`), Google Gemini, Anthropic Claude, OpenAI, Groq, Mistral AI, OpenRouter, GitHub Models, Azure AI Foundry, and NVIDIA NIM.
* **Offline Local LLMs ($0.00):** Private local inference via `llama-server` (`http://127.0.0.1:8080/v1`) or `Ollama` (`http://127.0.0.1:11434/v1` via `--local-url`).
* **Fleet & SysAdmin Console (`cxs`):** Manage remote VPS nodes and clusters over OpenSSH with live CPU/RAM/Disk telemetry and embedded SSH terminals.
* **Atomic Multi-File Patching & Tools:** Unified diff and `*** Begin Patch` patching (`apply_patch`), dynamic subagents, MCP servers, Chrome/Chromium browser control, and persistent timers/cron schedules.
* **Real-Time Prompt Queuing & KV Cache Preservation:** Queue follow-up prompts while responses stream and inspect live token/cache/cost telemetry via `/stats`.

## Links

* **Official Website:** [corex.sluisr.com](https://corex.sluisr.com)
* **Organization:** [bathypelagic.com](https://bathypelagic.com)
* **Discord Community:** [discord.gg/MGMt6M6Yx](https://discord.gg/MGMt6M6Yx)
* **GitHub Repository:** [github.com/bathypelagic-oss/corex](https://github.com/bathypelagic-oss/corex)
* **Bug Reports & Issues:** [github.com/bathypelagic-oss/corex/issues](https://github.com/bathypelagic-oss/corex/issues)
* **Contributing:** [CONTRIBUTING.md](https://github.com/bathypelagic-oss/corex/blob/main/CONTRIBUTING.md)

---
© 2026 **sluisr** / **Bathypelagic**. Licensed under GNU Affero General Public License v3.0 (`AGPL-3.0-only`). Commercial licensing options available upon request.
