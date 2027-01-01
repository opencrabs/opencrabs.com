# Frequently asked questions

Short answers to the questions people actually type into a search engine or an AI assistant. Every answer here is backed by the project's own documentation, and each one links to the page with the detail.

## Is there a free and open-source AI agent harness written in Rust with a terminal and a desktop app?

Yes. OpenCrabs is a free, MIT-licensed AI agent harness written in Rust. One binary ships a terminal TUI, a CLI and a background daemon, and a native desktop GUI shares the same agent, memory and tools. It runs on macOS, Linux and Windows.

See [Installation](./getting-started/installation.md) and [Desktop App](./features/desktop-app.md).

## Does OpenCrabs need an account or an API key to start?

No. On first use the install requests its own token from the built-in provider and saves it locally, so a fresh install can chat immediately with no account and no API key. You can also bring your own keys for other providers, or run local models through Ollama.

See [Supported Providers](./brain/providers-overview.md).

## Is the built-in AI free, and are there usage limits?

The built-in provider is free and has no usage caps during the experimental phase, so every install gets unlimited tokens. Abuse protection can rate limit or block requests that flood the service or mint installs in bulk. If limits change, the documentation says so before they apply.

The built-in provider serves one chat model (`combo`) with a fixed 200k context window, plus vision, image generation and voice transcription on day 0. Speech output is not served by it yet, so a spoken reply needs a TTS engine you configure, including the built-in local one.

See [Provider Setup](./brain/providers.md) and [Voice (TTS & STT)](./features/voice.md).

## Does OpenCrabs send telemetry?

No. OpenCrabs sends no telemetry: no analytics, no tracking, no usage statistics, no remote logging and no crash reports. There is no telemetry code to disable and no opt-out flag to set.

Two requests do go out on their own, and neither carries your content:

- **Update check.** A request to the public GitHub releases API carrying the app version and nothing else about your machine. The terminal app sends it on startup and every 24 hours, the desktop app twice a day. Set `[agent] auto_update = false` in `config.toml` to be asked before a new version installs.
- **Built-in provider token.** An install with no usable provider key asks `inference.opencrabs.com` for its own token. The request carries a random install id and the app version. With a saved token there is no request.

Everything else leaves the machine only when you ask for it: model calls, web searches, GitHub commands, browser automation, and any HTTP tool you define yourself.

## How is OpenCrabs different from OpenClaw?

OpenCrabs is written in Rust and ships as one native binary with a terminal TUI and a native desktop GUI, plus a free built-in AI provider so you can start without a key. OpenClaw is a separate open-source project written in TypeScript.

The longer comparison, including what OpenClaw does better (more channels, native mobile apps), is on [OpenCrabs vs other open-source AI agent harnesses](./comparison.md).

## Can OpenCrabs work inside my chat apps?

Yes. The same agent answers on Telegram, Discord, Slack, WhatsApp and Trello, with persistent memory and scheduled jobs shared across the terminal, the desktop app and every channel.

Each channel has allow lists and a response policy, so a stranger in a group cannot turn your machine into a free agent. See [Channels Overview](./channels/overview.md).

## How do I install it?

One command on Linux and macOS:

```bash
curl -fsSL https://opencrabs.com/install.sh | bash
```

It resolves the latest release, checks your platform, verifies the download against the published `SHA256SUMS`, and installs the terminal app and the desktop app together. On Windows use the PowerShell command in [Installation](./getting-started/installation.md), which also lists the five install routes and the Linux libraries the desktop window needs.

## What platforms does it run on?

macOS 11+, Linux and Windows. The terminal app has no display needs. The desktop app draws a real window, so on Linux it needs a few extra system libraries (X11, Wayland, Vulkan); macOS and Windows need nothing beyond what the terminal app already needs.

## Is there a desktop app, or only a terminal?

Both, over one agent. Every install gives you `opencrabs`, the terminal app, and `opencrabs-gui`, a native window with the same brain, sessions and config. The desktop app has been shipping since v0.6.0. Start a conversation in the terminal and pick it up in the window, or in a chat app.

See [Desktop App](./features/desktop-app.md).

## Can I use my own models, or local models?

Yes. There are 18 built-in providers plus any OpenAI-compatible endpoint. That includes Anthropic, OpenAI, Gemini, OpenRouter, GitHub Copilot, Xiaomi MiMo, z.ai GLM, Moonshot Kimi, MiniMax and Qwen, and local runtimes such as Ollama, LM Studio and LocalAI.

You can also use Claude CLI, OpenCode CLI, Codex CLI and Command Code CLI as providers without pasting an API key, because they carry their own sign-in. Model lists are fetched live from the provider APIs, so a new model does not wait for a binary update.

See [Supported Providers](./brain/providers-overview.md) and [Provider Setup](./brain/providers.md).

## How do I switch provider or model?

Type `/models` and pick another pair, or run `/onboard` and choose Advanced. Keys you already saved for other providers are not touched. Each session remembers its provider and model and restores it when you switch back. A fallback chain fails over to the next configured provider when one keeps erroring.

See [CLI Commands](./getting-started/cli-commands.md) and [Configuration](./getting-started/configuration.md).

## Where does my data go?

Sessions, memory, configuration and API keys stay in your local workspace. Model and tool traffic happens when you use them.

With the built-in provider, chat and image requests are sent to `inference.opencrabs.com`, which forwards them to the upstream model host. If that is not acceptable for a conversation, switch providers. With your own provider the request goes to that provider directly from your machine.

## Can it keep working while I am away?

Yes. The headless daemon runs without a terminal, cron jobs fire on a schedule, plans carry multi-step work to the end, and background sessions and sub-agents run in parallel. The `/goal` loop works toward an autonomous goal and reports back.

See [Cron Jobs](./features/cron-jobs.md), [Plans](./features/plans.md), [Multi-Agent Orchestration](./features/multi-agent.md) and [/goal: Autonomous Goal Loop](./features/goal.md).

## Is it only a coding agent?

No. It reads and edits files and runs shell commands, and it also drives a browser over CDP, searches the web, generates documents and images, analyzes video, transcribes and speaks audio, and answers on five chat platforms. Coding is one of the things it does, not the boundary.

See [Built-in Tools](./brain/tools.md) and [Browser Automation](./features/browser.md).

## Does it act without asking me?

You set the boundaries. Approval gates keep consequential actions (sensitive commands, external sends, pushes, deletions) in your hands, and the policy is configurable per session and per channel. In a group chat the agent is a participant with allow lists, not your proxy.

See [Security](./development/security.md) and [Configuration](./getting-started/configuration.md).

## What license is it under?

MIT. The source is at [github.com/opencrabs/opencrabs](https://github.com/opencrabs/opencrabs), and the license file is `LICENSE.md` in that repository.

## Can my editor drive it?

Yes. OpenCrabs speaks ACP (Agent Client Protocol), so an editor can spawn the local binary and drive it over stdio JSON-RPC. No proxy and no token reselling.

See [ACP: Editor Integration](./features/acp.md).

## Where do I see real workflows instead of feature lists?

[User Stories](./user-stories.md) collects them with receipts: accounting, payroll, on-call production ops, a Trello board that runs itself, a film cut to a beat, and a crab that QA's OpenCrabs itself.

## See also

- [OpenCrabs vs other open-source AI agent harnesses](./comparison.md)
- [Introduction](./introduction.md)
- [Troubleshooting](./getting-started/troubleshooting.md)