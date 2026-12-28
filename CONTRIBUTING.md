# Contributing to Corex

Thank you for your interest in contributing to **Corex** (`cx` / `cxs`), an open-source project maintained by **[Bathypelagic](https://bathypelagic.com)**.

## Ways to Contribute

- **Report bugs** with reproduction steps, Corex version (`cx --version` or `/info`), OS, and terminal emulator.
- **Propose features or improvements** via [GitHub Issues](https://github.com/bathypelagic-oss/corex/issues) before starting large refactors.
- **Submit pull requests** for bug fixes, tests, performance improvements, or documentation updates.
- **Join discussions** on [Discord](https://discord.gg/MGMt6M6Yx).

## Development Setup

### Prerequisites

- **Rust toolchain** (stable, Rust 2021 edition) with `clippy` and `rustfmt`.
- **OpenSSH (`ssh`)** if working on `corex-fleet`.
- Optional: `bwrap`, `tmux`, `python3`, and `sshd` if running the sandboxed real-model scenarios in [`scripts/corex-lab/`](scripts/corex-lab/README.md).

### Clone & Build

```bash
git clone https://github.com/bathypelagic-oss/corex.git
cd corex
cargo build
```

### Workspace Layout

Corex is a Cargo workspace split into seven crates under `crates/`:

| Crate | Responsibility |
| :--- | :--- |
| `crates/corex-core` | Config, providers, wire protocols (DeepSeek, Gemini, Anthropic, OpenAI/Responses, Local), sessions, memory, updater, file locks, and embedded skills |
| `crates/corex-tools` | Native developer tools (`apply_patch`, `read_file`, `edit`, `grep_search`, `glob`, `run_shell_command`, `web_search`, `web_fetch`, `subagent`, `schedule`, `diagnostics`, MCP) and tool policy |
| `crates/corex-browser` | Chrome DevTools Protocol browser bridge and Native Messaging host |
| `crates/corex-prompt` | System prompt construction and workspace/global instruction assembly |
| `crates/corex-fleet` | Multi-node SSH orchestrator, telemetry, and Fleet tools (`cxs`) |
| `crates/corex-tui` | Ratatui interface, event loop, slash commands, diff/log rendering, and clipboard |
| `crates/corex-cli` | `cx` / `corex` binary entry point, CLI flags, headless mode, and Fleet CLI |

## Checks Before Opening a Pull Request

CI runs the following commands on every pull request (`.github/workflows/ci.yml`):

```bash
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

Please make sure both pass locally before opening a PR.

### Important Conventions

- **Keep bundled skills in sync:** `.agents/skills/` and `crates/corex-core/skills/` must stay identical. The test `builtin_skills::tests::the_repo_agents_copy_matches_the_embedded_skills` enforces byte-for-byte parity in CI.
- **Add regression tests:** Every bug fix or behavioral change should include focused unit or integration tests in the affected crate.
- **Preserve security & privacy boundaries:**
  - Never log or persist API keys or sensitive credentials into `settings.json`, forensic logs, or repository files.
  - Keep sensitive path checks (`crates/corex-tools/src/fs_tools.rs`) and untrusted-source taint enforcement (`crates/corex-tools/src/policy.rs`) intact.
- **Keep documentation coherent:** If you add or change CLI flags, slash commands, tools, environment variables, or configuration paths, update `README.md`, `CHANGELOG.md`, and the relevant files under `.agents/skills/` and `crates/corex-core/skills/`.
- **Performance measurements:** When updating footprint figures in `README.md`, run `./scripts/benchmark.sh` against a `--release` build and state the exact version, date, hardware, and OS.

## Pull Request Process

1. Fork the repository and create a branch from `main` (e.g., `fix/patch-offset` or `feat/browser-flag`).
2. Write clear, focused commits using [Conventional Commits](https://www.conventionalcommits.org/) (e.g., `fix(tools): ...`, `feat(tui): ...`, `docs(readme): ...`).
3. Run `cargo clippy --workspace --all-targets --locked` and `cargo test --workspace --locked`.
4. Open a pull request against `main` describing what changed, why, and how you tested it.

## Security Issues

Please do **not** open public issues for security vulnerabilities (such as command injection, credential leaks, SSRF, or path traversal bypasses). Report them privately via email to **`contact@sluisr.com`** with reproduction details so they can be addressed before public disclosure.

## Licensing

By contributing to Corex, you agree that your contributions will be licensed under the project's **[GNU AGPLv3 (`AGPL-3.0-only`)](LICENSE)** license.
