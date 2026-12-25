# The Desktop App

OpenCrabs ships two apps over the same agent. `opencrabs` is the terminal app you already know. `opencrabs-gui` is a native window with the same brain, the same sessions and the same config, rendered as cards instead of panes. Neither is a cut-down version of the other: the window runs the full agent, serves your channels and runs cron.

Both live in every release archive (v0.6.0). On macOS the window has its own bundle, `OpenCrabs Desktop.app`, so a double click opens the window instead of the terminal. On Linux the archive carries `opencrabs-gui.desktop` and an icon, so the window gets a menu entry with a real icon. On Windows the zip carries `opencrabs-gui.exe` beside the CLI.

## One profile, one owner

Launching either app claims the profile. If a background daemon is already serving that profile, the app you just opened takes it over: the daemon is asked to stop and the interactive app inherits the channels, the cron scheduler and the background work. That is the same rule the terminal app has always followed, and it means you never end up with two agents answering the same Telegram message.

Starting a second daemon is refused outright, and the error names the PID holding the profile.

## What the window gives you

| Surface | What it is for |
|---|---|
| Conversation | The transcript, with a turn folding and unfolding per `ctrl+o`, attachments rendering in place and code blocks keeping their own scroll |
| Rail | Collapsible crab cards over a Recents list (v0.7.0), sessions pinned first, with a find field and a filter for automation sessions |
| Topics | A tab row per conversation, placed top, left, bottom or right |
| Split panes | Two or more conversations side by side, each with its own composer and transcript |
| Projects | Project and session cards, with batch assignment over a selection |
| Seeker | One field that finds a conversation, a command, a screen, a skill or a docs page |
| Settings | The agent's own config and credentials, written to `config.toml` and `keys.toml` |
| Themes | Four palettes, a font row and whole-window transparency |
| Hint row | A suggestion card that rides on the composer, naming the command or follow-up that fits what you just typed |

## Voice messages in the composer

From v0.6.1 the composer carries a microphone. Press it and the composer becomes the recording block; send, and your voice note lands in the conversation with a seekable waveform, so a long note can be scrubbed instead of replayed from the top. A voice note folds its transcript behind a toggle, so you can read what was said without playing it back, and a note lands with the project it belongs to.

When a voice note reaches the agent, the answer comes back aloud, spoken, for that turn. A typed message in the same conversation still gets a written answer: audio answers only the turn that spoke.

## Remote crabs

From v0.6.2 the desktop app pairs with a crab on another machine and holds both. One switch swaps between this machine's crab and the paired one, and the swap rereads every store, so the conversations, topics and projects you see are the remote crab's. An open remote conversation follows its turn live, and when the remote crab reaches a tool that needs approval, a card above the composer names the tool and answers it. Pairing and scopes live in [A2A](./a2a.md).

From v0.7.0 the paired crab is a first-class citizen of the window. Its conversation opens in its own split pane beside your local one (#3402), the rail menu offers the same actions as a local crab's and runs them on the host (#3376), and the composer is the same composer: a slash typed to a remote crab runs on that crab, where its answer lives (#3365, #3366). Settings, projects, skills, usage and Mission Control read the crab on screen behind `a2a:manage` (#3394, #3399, #3400). The rail itself becomes collapsible crab cards over a Recents list, and the fold is saved in the layout (#3338).

## Notifications that open their session (v0.7.0)

A macOS notification banner names the session it came from, and a click opens that session in the window. A failed-turn banner carries the same link, so the notification is a door instead of a dead end (#3427).

## Custom providers in the models picker

From v0.6.2 the picker takes any OpenAI-compatible endpoint: a dialog asks for the base URL, the model and the key, and the entry lands beside the built-in providers. No hand-editing of `config.toml`.

## Footer chips

The composer footer carries clickable chips: `/models` opens the model picker, `/cd` opens the working-directory picker. A split pane's status row carries the same chips, so the command you would have typed is a click instead.

## Mermaid diagrams in documents

From v0.6.2 a fenced `mermaid` block in a document paints as a diagram instead of staying raw text.

## A first-run welcome turn

A fresh profile starts with a welcome turn from the agent instead of an empty transcript, so the first thing the desktop app shows is the crab speaking, not a blank pane.

## The bang operator

Typing `!` opens the editor dialog from the composer. It previews rich text and edits raw, with mouse and scroll, so a long draft can be shaped without fighting the single-line input.

## The chords

The window keeps the terminal's chords where they make sense and moves the rest onto the platform key. `ctrl+h` opens the help panel, which lists every chord the window answers, grouped the way the terminal groups them.

| Chord | What it does |
|---|---|
| `alt+space` (or `cmd+k`) | Open Seeker |
| `ctrl+,` | Open the settings card |
| `ctrl+shift+t` | Choose a theme |
| `alt+p` | Open projects |
| `ctrl+n` | New session |
| `ctrl+s` | List sessions |
| `ctrl+f` | Find in the rail |
| `ctrl+g` | Files for the selected session |
| `ctrl+shift+p` | Pin the selected session |
| `ctrl+d` | Delete the selected session (asks first) |
| `ctrl+shift+\|` / `ctrl+shift+_` | Split the window |
| `alt+tab` / `alt+shift+tab` | Rotate the caret between panes |
| `ctrl+o` | Fold or unfold the newest turn |
| `ctrl+k` | Clear the session |
| `ctrl+plus` / `ctrl+minus` / `ctrl+zero` | Zoom the window |
| `ctrl+h` | Help |
| `ctrl+shift+u` | Usage: tokens, cost and context |
| `cmd/ctrl+1..9` | Jump to the nth topic; topics win over sessions, digit 0 opens the tenth |

Bare letters belong to the rail's find field once it is focused, which is why rename, topics and close-topic stay terminal-only: a typed name cannot double as a command. The row menu carries those actions in the window.

## The window follows config.toml live

From v0.6.1 the window hot-reloads `config.toml` instead of needing a restart. One reload pass serves both front ends, so a value saved in the settings card is read by the terminal on its next boot and a value edited by hand is picked up by the window in place.

## Settings without a text editor

`ctrl+,` opens one card over the conversation, and every row writes through the same validated config path the terminal uses, so a value saved in the window is a value the terminal reads on its next boot.

The card covers the agent's approval policy, completion and failure notifications, redaction for groups and direct messages, lazy tool loading, the thinking-loop timeout, time markers, debug logging, the memory knobs, and a credentials section that writes an API key into `keys.toml` while keeping it masked on screen.

## Projects

`alt+p` opens the projects screen. Projects and sessions are cards, and the selection is what an action applies to: assigning, moving or clearing runs as one guarded operation over everything picked, so a batch cannot half-apply. The screen is backed by the same project service the terminal uses, which means a project you create in the window is the project `opencrabs -p` lists.

## Related

- [Themes](./themes.md) for the four window palettes, the font row and transparency
- [Seeker](./seeker.md) for what the card searches
- [Message actions](./message-actions.md) for editing, reacting, replying and forwarding a row
- [Split Panes](./split-panes.md) for the pane layout both apps share
