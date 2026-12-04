# Installation

Five ways to get OpenCrabs running. Every install gives you two apps over the same agent: `opencrabs`, the terminal app, and `opencrabs-gui`, the desktop app, a native window with the same brain, sessions and config. See [Desktop App](../features/desktop-app.md) for what the window does.

## Desktop app requirements

The terminal app has no display needs. The desktop app draws a real window, so on Linux it needs a few extra system libraries the terminal never touches:

| Package | Why |
|---|---|
| `libxkbcommon0` + `libxkbcommon-x11-0` | Keyboard input over X11 |
| `libxcb1` | X11 connection |
| `libvulkan1` + `mesa-vulkan-drivers` | Rendering. Without a GPU driver the Mesa software renderer (lavapipe) covers it |
| `libwayland-client0` | Wayland sessions |

On Ubuntu/Debian:

```bash
sudo apt install -y libxkbcommon0 libxkbcommon-x11-0 libxcb1 libvulkan1 mesa-vulkan-drivers libwayland-client0
```

macOS (11+) and Windows need nothing beyond what the terminal app already needs: the desktop app links the platform frameworks and ships the MSVC runtime DLLs beside it.

## Quick install (Linux and macOS)

The fastest path. One command resolves the latest release, checks your platform, verifies the download against the published `SHA256SUMS`, installs `opencrabs` and the `rtk` helper, and installs the system libraries the Linux build needs.

```bash
curl -fsSL https://opencrabs.com/install.sh | bash
```

Only want the desktop app? Same command with the `--client desktop` flag:

```bash
curl -fsSL https://opencrabs.com/install.sh | bash -s -- --client desktop
```

On Windows, use PowerShell:

```powershell
iwr -useb https://opencrabs.com/install.ps1 | iex
```

On macOS the CLI is a symlink into `~/Applications/OpenCrabs.app`, because the icon needs a bundle to live in. On Linux it installs to `/usr/local/bin` when that directory is writable, otherwise to `~/.local/bin`, and it asks for `sudo` when the target needs it. When the install directory is not on your `PATH`, the script writes the entry into your shell startup file so the next terminal can run `opencrabs`; pass `--no-path` to leave your shell files alone. It refuses to install when glibc is older than 2.38 (Ubuntu 24.04+, Debian 13+, Fedora 39+) or when the system uses musl, and it names the package to install instead of failing silently.

Flags go after `bash -s --` when you pipe the script:

| Flag | Effect |
|---|---|
| `--dry-run` | Print the plan, download nothing |
| `--version <tag>` | Install a specific release instead of the latest |
| `--dir <path>` | Install into a different directory |
| `--no-deps` | Leave the system package manager alone |
| `--no-path` | Do not write a `PATH` entry into your shell startup file |
| `--client <which>` | Install `desktop`, `terminal` or `both` (the default). Every archive carries both apps, so this picks what lands on disk |
| `--no-launch` | Do not start OpenCrabs when the install finishes |

Both scripts are plain shell and PowerShell, readable before you run them: [install.sh](https://opencrabs.com/install.sh) and [install.ps1](https://opencrabs.com/install.ps1).

### Two apps in every archive (v0.6.0)

Every release archive carries both clients: `opencrabs` is the terminal app and `opencrabs-gui` is the window. The installer lands both, because a download that quietly drops one leaves you with a client you cannot start. Pass `--client desktop` when you only want the window, `--client terminal` when you only want the terminal, and `--client both` (the default) for the pair.

On macOS the archive holds two bundles. `OpenCrabs.app` is the terminal app and `OpenCrabs Desktop.app` is the window, so a double click opens the one you picked instead of always landing in the terminal. On Linux the archive carries `opencrabs.desktop` and `opencrabs-gui.desktop` with `opencrabs.png`, so both clients get a menu entry and a real icon rather than the generic exec glyph.

Either one can start the session. Whichever you launch claims the profile: it takes the profile from a running background daemon, serves your channels, runs cron and keeps background work alive, so the app you opened is the app doing the work.

The installer starts OpenCrabs for you when it finishes, so a one-liner ends in the chat rather than in an instruction to type a second command. It only does that when a terminal is actually attached: a piped run, a redirected console, or CI keeps the old `Run: opencrabs` advice, because a TUI cannot draw into a log file. Pass `--no-launch` or `-NoLaunch` to install without starting it.

## Option 1: Homebrew (recommended on macOS and Linux)

```bash
brew install opencrabs
```

OpenCrabs is in [homebrew-core](https://github.com/Homebrew/homebrew-core/blob/HEAD/Formula/o/opencrabs.rb). Homebrew ships prebuilt bottles for Apple Silicon Macs (macOS 15 and newer) and for Linux amd64 and arm64, so no Rust toolchain is needed there. On an Intel Mac, Homebrew builds it from source instead; use the `macos-amd64` release binary if you'd rather skip the build.

Run `opencrabs` after install. It goes straight to the chat with its built-in provider already live, so the crab greets you and you can start talking. Run `opencrabs --onboard` when you want the setup wizard.

## Option 2: Download Binary (all platforms)

Grab a pre-built binary from [GitHub Releases](https://github.com/opencrabs/opencrabs/releases).

### Linux (amd64)

One line on purpose: a pasted block whose `TAG=` assignment runs alone, or whose trailing newline fires the binary before the download finishes, is the most common way this install fails. Every step here is chained with `&&`, and it ends by proving the command resolves. It installs both clients (`opencrabs` and `opencrabs-gui`) plus the `.desktop` entries; add the [desktop app libraries](#desktop-app-requirements) before launching the window:

```bash
sudo apt update && sudo apt install -y curl jq libgomp1 && TAG=$(curl -sL https://api.github.com/repos/opencrabs/opencrabs/releases/latest | jq -r .tag_name) && D=$(mktemp -d) && curl -fsSL "https://github.com/opencrabs/opencrabs/releases/download/${TAG}/opencrabs-${TAG}-linux-amd64.tar.gz" | tar xz -C "$D" && sudo install -m 755 "$D/opencrabs" "$D/opencrabs-gui" "$D/rtk" /usr/local/bin/ && command -v opencrabs && opencrabs --version
```

### Linux (arm64)

```bash
sudo apt update && sudo apt install -y curl jq libgomp1 && TAG=$(curl -sL https://api.github.com/repos/opencrabs/opencrabs/releases/latest | jq -r .tag_name) && D=$(mktemp -d) && curl -fsSL "https://github.com/opencrabs/opencrabs/releases/download/${TAG}/opencrabs-${TAG}-linux-arm64.tar.gz" | tar xz -C "$D" && sudo install -m 755 "$D/opencrabs" "$D/opencrabs-gui" "$D/rtk" /usr/local/bin/ && command -v opencrabs && opencrabs --version
```

### macOS (arm64 / Apple Silicon)

The macOS archive contains `OpenCrabs.app` and `OpenCrabs Desktop.app`, not a loose binary, because macOS only reads an app icon out of a bundle. So the manual route copies both bundles into `~/Applications` and links the CLI into `/usr/local/bin`:

```bash
D=$(mktemp -d) && TAG=$(curl -sL https://api.github.com/repos/opencrabs/opencrabs/releases/latest | jq -r .tag_name) && curl -fsSL "https://github.com/opencrabs/opencrabs/releases/download/${TAG}/opencrabs-${TAG}-macos-arm64.tar.gz" | tar xz -C "$D" && mkdir -p ~/Applications && cp -R "$D/OpenCrabs.app" "$D/OpenCrabs Desktop.app" ~/Applications/ && sudo mkdir -p /usr/local/bin && sudo ln -sf ~/Applications/OpenCrabs.app/Contents/MacOS/opencrabs /usr/local/bin/opencrabs && command -v opencrabs && opencrabs --version
```

Do not run `./opencrabs` after extracting the macOS archive. That file does not exist there, and looking for it is how the old instructions wasted an afternoon. The one-line installer above does all of this for you.

### Windows

The one-liner installs every file the release archive ships, which is `opencrabs.exe`, `opencrabs-gui.exe`, `rtk.exe` and the four MSVC runtime DLLs beside them, into `%LOCALAPPDATA%\OpenCrabs\bin`, and adds that folder to your user `PATH`, so `opencrabs` resolves from any new terminal. The DLLs are what let the exe start on a machine that never installed Visual Studio or the vc_redistributable:

```powershell
iwr -useb https://opencrabs.com/install.ps1 | iex
```

To pass flags, build a script block, because piping straight into `iex` swallows them:

```powershell
& ([scriptblock]::Create((iwr -useb https://opencrabs.com/install.ps1))) -Dir "$env:USERPROFILE\bin"
```

| Flag | Effect |
|---|---|
| `-DryRun` | Print the plan, download nothing |
| `-Version <tag>` | Install a specific release instead of the latest |
| `-Dir <path>` | Install into a different directory (default `%LOCALAPPDATA%\OpenCrabs\bin`) |
| `-NoPathUpdate` | Install the binaries but leave your user `PATH` alone |
| `-Client <which>` | Install `desktop`, `terminal` or `both` (the default) |
| `-NoLaunch` | Install the binaries but do not start OpenCrabs at the end |
| `-Help` | Show the script's own help |

The Windows zip carries `opencrabs.exe`, `opencrabs-gui.exe`, `rtk.exe` and the four MSVC runtime DLLs beside them, and `Expand-Archive` keeps them together in the destination, so the manual route only has to pick a directory and add it to `PATH` itself. This is that whole route on one line:

```powershell
$tag = (Invoke-RestMethod https://api.github.com/repos/opencrabs/opencrabs/releases/latest).tag_name; $ProgressPreference = 'SilentlyContinue'; $dest = "$env:LOCALAPPDATA\OpenCrabs\bin"; Invoke-WebRequest "https://github.com/opencrabs/opencrabs/releases/download/$tag/opencrabs-$tag-windows-amd64.zip" -OutFile "$env:TEMP\opencrabs.zip" -UseBasicParsing; Expand-Archive "$env:TEMP\opencrabs.zip" -DestinationPath $dest -Force; [Environment]::SetEnvironmentVariable('Path', "$dest;" + [Environment]::GetEnvironmentVariable('Path','User'), 'User'); $env:Path = "$dest;$env:Path"; Get-Command opencrabs; opencrabs --version
```

`Expand-Archive -DestinationPath .` is what the old instructions said, and it is why people ended up with an `opencrabs.exe` in whichever folder they happened to be in, invisible to every other terminal.

It goes straight to the chat with its built-in provider already live. Run `opencrabs --onboard` when you want the setup wizard.

> **Windows is a first-class platform (v0.5.3):** platform-aware shell handling, BOM/UTF-16
> file reads, and tilde/cwd fallbacks are built in, and CI builds Windows on every PR (#627).

> **Verify your download (optional):** every release publishes a `SHA256SUMS` file alongside the tarballs.

> **Terminal permissions required.** OpenCrabs reads/writes brain files, config, and project files. Your terminal app needs filesystem access or the OS will block operations.
>
> | OS | What to do |
> |---|---|
> | **macOS** | **System Settings → Privacy & Security → Full Disk Access** → toggle your terminal app ON (Alacritty, iTerm2, Terminal, etc.). If not listed, click "+" and add it from `/Applications/`. Without this, macOS repeatedly prompts "would like to access data from other apps". |
> | **Windows** | Run your terminal (Windows Terminal, PowerShell, cmd) **as Administrator** on first run, or grant the terminal **write access** to `%USERPROFILE%\.opencrabs\` and your project directories. Windows Defender may also prompt, click "Allow". |
> | **Linux** | Ensure your user owns `~/.opencrabs/` and project directories. On SELinux/AppArmor systems, the terminal process needs read/write access to those paths. Flatpak/Snap terminals may need `--filesystem=home` or equivalent permission. |

> `/rebuild` works even with pre-built binaries: it auto-clones the source to `~/.opencrabs/source/` on first use, then builds and hot-restarts.

## Option 3: Build from Source

Required for `/rebuild`, adding custom tools, or modifying the agent.

### Quick setup (recommended)

The setup script auto-detects your platform (macOS, Debian/Ubuntu, Fedora/RHEL, Arch) and installs all build dependencies + Rust:

```bash
# Install all dependencies
curl -fsSL https://raw.githubusercontent.com/opencrabs/opencrabs/main/src/scripts/setup.sh | bash

# Clone and build
git clone https://github.com/opencrabs/opencrabs.git
cd opencrabs
cargo build --release
./target/release/opencrabs
```

### Manual setup

If you prefer to install dependencies yourself:

- **Rust stable**: [Install Rust](https://rustup.rs/). Stable toolchain works since v0.2.85
- **An API key** from at least one supported provider
- **SQLite** (bundled via rusqlite)
- **macOS:** `brew install cmake pkg-config`
- **Debian/Ubuntu:** `sudo apt install build-essential pkg-config libssl-dev cmake`
- **Fedora/RHEL:** `sudo dnf install gcc gcc-c++ make pkg-config openssl-devel cmake`
- **Arch:** `sudo pacman -S base-devel pkg-config openssl cmake`

```bash
git clone https://github.com/opencrabs/opencrabs.git
cd opencrabs
cargo build --release
./target/release/opencrabs
```

> OpenCrabs uses `keys.toml` instead of `.env` for API keys. The onboarding wizard will help you set it up, or edit `~/.opencrabs/keys.toml` directly.

## Option 4: Docker

Run OpenCrabs in an isolated container. Build takes ~15min (Rust release + LTO).

```bash
git clone https://github.com/opencrabs/opencrabs.git
cd opencrabs
docker compose -f src/docker/compose.yml up --build
```

Config, workspace, and memory DB persist in a Docker volume across restarts. API keys in `keys.toml` are mounted into the container at runtime, never baked into the image.

## Autostart on Boot

Keep OpenCrabs running as a background daemon that starts with your system.

### Linux (systemd)

The binary writes the unit itself, so the file cannot drift from the version you are running:

```bash
opencrabs service install
```

That writes `~/.config/systemd/user/opencrabs.service` with `Type=simple` and `OOMPolicy=continue`, then reloads systemd. Start it with `opencrabs service start`: a user unit does not come back after a reboot unless lingering is enabled (see below), while a system-wide unit is enabled so it does. `OOMPolicy=continue` matters because the daemon is the parent of every tool call and cron child: without it, one child killed by the OOM killer stops the whole unit and takes every agent lane with it. The unit name carries the profile when you are not on `default`, as `opencrabs-<profile>.service`.

On a headless SSH session the per-user systemd bus is often missing, and the command fails with `Failed to connect to bus`. Enable lingering so the user service runs without a login, or install a system-wide unit instead:

```bash
sudo loginctl enable-linger $(whoami)
# or
sudo opencrabs service install
```

Manage the daemon with `opencrabs service start|stop|restart|status`, or with systemctl directly.

Check status: `systemctl --user status opencrabs` | Logs: `journalctl --user -u opencrabs -f`

### macOS (launchd)

```bash
cat > ~/Library/LaunchAgents/com.opencrabs.agent.plist << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.opencrabs.agent</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/opencrabs</string>
        <string>daemon</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/opencrabs.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/opencrabs.err</string>
</dict>
</plist>
EOF

launchctl load ~/Library/LaunchAgents/com.opencrabs.agent.plist
```

Update the path in `ProgramArguments` to match your install location.

### Windows (Task Scheduler)

Register the task against whatever `Get-Command opencrabs` resolves to, not a guessed path. The installer writes to `%LOCALAPPDATA%\OpenCrabs\bin`, so a hardcoded `%USERPROFILE%\.cargo\bin` registers a task pointing at a file that does not exist: the task gets created, never starts, and the symptom looks like "OpenCrabs does not autostart" rather than a wrong path.

1. `Win + R` → `taskschd.msc`
2. **Create Basic Task** → Name: `OpenCrabs`
3. Trigger: **When I log on**
4. Action: **Start a program** → the path printed by `(Get-Command opencrabs).Source`, Arguments: `daemon`
5. In Properties > Settings, check **If the task fails, restart every 1 minute**

Or via PowerShell, which resolves the path for you:

```powershell
$exe = (Get-Command opencrabs).Source
$action = New-ScheduledTaskAction -Execute $exe -Argument "daemon"
$trigger = New-ScheduledTaskTrigger -AtLogOn
$settings = New-ScheduledTaskSettingsSet -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
Register-ScheduledTask -TaskName "OpenCrabs" -Action $action -Trigger $trigger -Settings $settings
```

`opencrabs service install` is Linux only. On Windows it reports "not supported on this platform", which is why the task is registered by hand here.

## Updating

- **Homebrew users:** `brew upgrade opencrabs` (if you type `/evolve` on a Homebrew install, it delegates to Homebrew, the binary stays managed by brew, and the old tap is retired in favour of homebrew-core autobumps)
- **Binary users:** Type `/evolve` in the TUI to download the latest release
- **Source users:** `git pull && cargo build --release`, or type `/rebuild` in the TUI
- **Docker users:** `docker compose pull && docker compose up -d`
