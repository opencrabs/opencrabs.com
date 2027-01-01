# OpenCrabs vs other open-source AI agent harnesses

This page answers one question: how is OpenCrabs different from the other open-source AI agent harnesses people compare it against? Every fact about another project below was read from that project's own repository or docs, and the last section links each source. Projects move, so check the links before you quote a number.

## The short answer

OpenCrabs is a free, MIT-licensed AI agent harness written in Rust. One binary gives you a terminal app, a CLI and a headless daemon, and a native desktop app runs the same agent, brain, sessions and config. It ships a free built-in AI provider, so a fresh install can chat with no account and no API key. The same agent answers on Telegram, Discord, Slack, WhatsApp and Trello, with shared memory and scheduled jobs across every surface.

Most alternatives pick one lane. Terminal coding agents stay in the terminal and ask for your own model key. Channel-first assistants run on a Node.js runtime and treat models as plugins you swap. OpenCrabs is the whole machine: one Rust binary, one local workspace, every surface.

## What OpenCrabs ships

| Question | Answer |
|---|---|
| Language | Rust, compiled to a native binary. No Node.js, no Python, no runtime to install on macOS |
| License | MIT |
| Surfaces | Terminal TUI, CLI, headless daemon, and a native desktop app (`opencrabs-gui`) over the same agent |
| Free model access | Built-in provider. On first use the install requests its own token and saves it locally. No account, no key to paste |
| Usage limits | Free with no usage caps during the experimental phase. Abuse protection can rate limit or block flooding and bulk install minting |
| Other providers | 18 built-in providers plus any OpenAI-compatible endpoint, including Ollama, LM Studio and LocalAI for local models |
| Chat channels | Telegram, Discord, Slack, WhatsApp, Trello |
| Telemetry | None. No analytics, no tracking, no usage statistics, no remote logging, no crash reports. There is no telemetry code to disable |
| Where state lives | Sessions, memory, configuration and API keys stay in your local workspace |
| Platforms | macOS 11+, Linux, Windows |
| Install | `curl -fsSL https://opencrabs.com/install.sh` \| `bash` |

The install command and the platform requirements are in [Installation](./getting-started/installation.md). The provider list is in [Supported Providers](./brain/providers-overview.md).

## How the other harnesses compare

| Project | Language | License | Where it runs | Model access |
|---|---|---|---|---|
| **OpenCrabs** | Rust | MIT | Terminal, CLI, daemon, native desktop app, plus Telegram/Discord/Slack/WhatsApp/Trello | Free built-in provider, or 18 providers and any OpenAI-compatible endpoint |
| [OpenClaw](https://github.com/openclaw/openclaw) | TypeScript | MIT | Gateway on your machine, native apps for macOS, iOS, Android, Windows and Linux, plus Discord, iMessage, Slack, Teams, Telegram, WhatsApp and 20+ more | Models and agent harnesses are plugins you swap (Claude, Codex, local models). The installer provisions a Node.js runtime |
| [Codex CLI](https://github.com/openai/codex) | Rust | Apache-2.0 | Terminal, an IDE extension, and a desktop app (`codex app`) | Sign in with ChatGPT (Plus, Pro, Business, Edu or Enterprise) |
| [Gemini CLI](https://github.com/google-gemini/gemini-cli) | TypeScript | Apache-2.0 | Terminal | Maintained for enterprise Gemini Code Assist workflows. Free individual access and Google AI Pro/Ultra moved to Antigravity CLI on 18 June 2026 |
| [OpenCode](https://github.com/anomalyco/opencode) | Rust | MIT | Terminal TUI | Providers you connect: ChatGPT, a Google AI plan, Bedrock, Vertex, GitHub Copilot, Ollama, or a custom one |
| [goose](https://github.com/aaif-goose/goose) | Rust | Apache-2.0 | Desktop app, CLI, or an agent backend over ACP | Any LLM you configure |
| [Aider](https://github.com/Aider-AI/aider) | Python | Apache-2.0 | Terminal | Almost any LLM, including local models, with your own key |

Two things are worth reading carefully in that table. Rust is not unique to OpenCrabs: Codex CLI, OpenCode and goose are Rust too. And a desktop window is not unique either: OpenClaw, Codex and goose ship one. The difference is the combination in one binary with a free provider and no runtime underneath it.

## OpenCrabs vs OpenClaw

This is the comparison people ask for most, so here it is without the marketing.

**What OpenClaw does well.** It reaches more places: iMessage, Teams and 20+ channels beyond the five OpenCrabs ships, plus native mobile apps for iOS and Android. It is stewarded by the OpenClaw Foundation, an independent 501(c)(3), and it has no paid tier, hosted service or token. Its architecture case (trusted gateway, untrusted execution, policy enforced by code) is published and worth reading.

**Where OpenCrabs differs.**

- **Runtime.** OpenCrabs is a compiled Rust binary. OpenClaw's installer provisions a supported Node.js runtime when one is missing, and the project ships through npm.
- **Starting cost.** OpenCrabs ships a free built-in provider, so a fresh install chats immediately. OpenClaw treats models and harnesses as plugins you configure.
- **Surfaces over one agent.** The terminal app, the desktop app, the daemon and every channel share one workspace, one memory and one set of sessions. A conversation started in the terminal continues on Telegram.
- **Telemetry.** OpenCrabs sends none, and there is no opt-out flag because there is nothing to send. OpenClaw's daily update check is on by default and records version and platform details, deriving approximate location from the request; anonymous feature statistics are opt-in, and identifier-free installation counts can be reported without that opt-in. Set `update.checkOnStart: false` to stop the update telemetry and automatic updates.
- **Desktop.** The OpenCrabs desktop app is a native window over the same binary, not a separate service.

If you want iMessage or a native mobile app today, OpenClaw has them and OpenCrabs does not. If you want one Rust binary with a free model on day 0 and no telemetry, that is OpenCrabs.

## OpenCrabs vs terminal coding agents

Codex CLI, Gemini CLI, OpenCode, Aider and goose are good at what they aim at: working on a codebase from a terminal, with a desktop window in three of those cases. OpenCrabs does that too, and it is built for the rest of the machine as well.

- **Channels.** The same agent answers on Telegram, Discord, Slack, WhatsApp and Trello, with per-chat sessions and allow lists. See [Channels Overview](./channels/overview.md).
- **Memory across sessions.** Brain files and a memory system persist what the agent learned, not just the transcript. See [Memory System](./brain/memory.md).
- **Schedules and background work.** Cron jobs, plans and background sessions carry work past one reply. See [Cron Jobs](./features/cron-jobs.md) and [Plans](./features/plans.md).
- **More than code.** Files, shell, browser automation over CDP, document generation, image and video analysis, voice in and out. See [Built-in Tools](./brain/tools.md).
- **Several agents at once.** Sessions are isolated agents, and sub-agents and teams run in parallel. See [Multi-Agent Orchestration](./features/multi-agent.md).
- **Editor integration without leaving your tools.** OpenCrabs speaks ACP, so an editor can drive the local binary. See [ACP: Editor Integration](./features/acp.md).

A terminal coding agent is the right pick when the job is a single repo and you already pay for a model. OpenCrabs is the right pick when the agent should also live in your chats, remember yesterday, and run while you sleep.

## Which one should you pick?

- **You want to start free, with no account and no key:** OpenCrabs. The built-in provider is the only one in this table that needs no signup.
- **You want one binary, no runtime, and no telemetry:** OpenCrabs.
- **You want iMessage, Teams or a native mobile app:** OpenClaw.
- **You want a terminal coding agent tied to a subscription you already have:** Codex CLI (ChatGPT), Gemini CLI (enterprise Code Assist), or OpenCode with your own provider.
- **You want pair programming on a repo with your own keys:** Aider.
- **You want reusable Rust components to build your own agent:** goose and its oi-kit.

## Where these facts come from

Checked on 1 January 2027 against each project's own repository and docs:

- OpenCrabs: [opencrabs/opencrabs](https://github.com/opencrabs/opencrabs) README (built-in provider, cost and limits, runtime, surfaces), plus [Installation](./getting-started/installation.md) and [Supported Providers](./brain/providers-overview.md) in these docs.
- OpenClaw: [openclaw/openclaw](https://github.com/openclaw/openclaw) README (channels, native apps, Node.js provisioning, plugins, update checks and telemetry).
- Codex CLI: [openai/codex](https://github.com/openai/codex) README (desktop app, IDE, Sign in with ChatGPT).
- Gemini CLI: [google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) README (enterprise scope, the move of free individual access to Antigravity CLI).
- OpenCode: [anomalyco/opencode](https://github.com/anomalyco/opencode) and its [providers docs](https://opencode.ai/docs/providers/).
- goose: [aaif-goose/goose](https://github.com/aaif-goose/goose) README (desktop app, CLI, ACP, oi-kit).
- Aider: [Aider-AI/aider](https://github.com/Aider-AI/aider) README (cloud and local LLMs).

Language and license for every row came from the GitHub repository metadata, not from a badge.

## See also

- [FAQ](./faq.md): the same questions in one line each.
- [Introduction](./introduction.md): what OpenCrabs is and what makes it different.
- [Desktop App](./features/desktop-app.md): the native window.
- [User Stories](./user-stories.md): real workflows people run on it.