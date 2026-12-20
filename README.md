<p align="center">
  <img src="ui/public/app-mark.svg" width="112" height="112" alt="Kick Miner logo">
</p>

<h1 align="center">Kick Miner</h1>

<h3 align="center"><a href="https://kick-alerts.com/kick-miner/demo">Try the demo</a></h3>

<p align="center">
  <strong>Farm Kick Drops, channel points and gamification challenges on as many accounts as you want, with no browser and no Kick tab open.</strong>
</p>

<p align="center">
  A desktop app for Linux, Windows and macOS, or a Docker image with the same web dashboard, to run on a home server or on a Raspberry Pi.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/kick-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/kick-miner?label=release&color=53fc18" alt="Latest release"></a>
  <a href="https://github.com/SunkwiBOT/kick-miner/releases"><img src="https://img.shields.io/github/downloads/SunkwiBOT/kick-miner/total?label=downloads&color=53fc18" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-53fc18" alt="Platforms: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/kick-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-53fc18?logo=docker&logoColor=white" alt="Docker image for amd64 and arm64"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-53fc18" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> •
  <a href="https://kick-alerts.com/kick-miner/demo">Try the demo</a> •
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/kick-miner">Docker</a> •
  <a href="https://kick-alerts.com">Kick Alerts 🔔</a> •
  <a href="https://github.com/SunkwiBOT/kick-miner/issues/new">Report a bug</a>
</p>

<p align="center">
  <img src="docs/media/en/presentation.avif" alt="Video overview of Kick Miner">
</p>

> [!NOTE]
> On first launch, Kick Miner offers to sign in to a
> [kick-alerts.com](https://kick-alerts.com) account, where the Drops campaigns come from:
> optional, it refreshes them more often and adds your stats and notifications on Kick Alerts.
> Signed in, the app sends this computer's system, the app's version and uptime, and each
> account's Kick name and id. Each account's stats are sent too, unless you turn off its sync.

## <a name="download"></a>Download

Download the file for your system from the
[latest release](https://github.com/SunkwiBOT/kick-miner/releases/latest).

| System | Package |
|---|---|
| **Windows** · x64 | [Installer](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_x64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_x64_portable.exe) |
| **Windows** · ARM64 | [Installer](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_arm64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_arm64_portable.exe) |
| **macOS** 13 or later · universal: Intel and Apple Silicon | [Disk image](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_macos_universal.dmg) (`.dmg`) |
| **Linux** · x86-64 | [`.AppImage`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.AppImage), [`.deb`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.deb) (Debian, Ubuntu) or [`.rpm`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.rpm) (Fedora, openSUSE) |
| **Linux** · ARM64 | [`.AppImage`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.AppImage), [`.deb`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.deb) (Debian, Ubuntu, Raspberry Pi OS) or [`.rpm`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.rpm) (Fedora, openSUSE) |
| **Linux server** · x86-64 or ARM64 | The server alone, without Docker ([x86-64](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner-server_linux_x64) or [ARM64](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner-server_linux_arm64)) |

On Linux, you can also install from a terminal. On ARM64, replace `x64` with `arm64` in
the commands.

Debian, Ubuntu, Raspberry Pi OS:

```bash
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.deb
sudo apt install ./kick-miner_linux_x64.deb
```

Fedora, openSUSE:

```bash
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.rpm
sudo dnf install ./kick-miner_linux_x64.rpm
# openSUSE: sudo zypper install ./kick-miner_linux_x64.rpm
```

AppImage, on any distribution:

```bash
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.AppImage
chmod +x kick-miner_linux_x64.AppImage
./kick-miner_linux_x64.AppImage
```

The same commands update an existing install: the file names do not change.

The macOS build is not notarized. The first time, open the app: macOS blocks it. Then go
to **System Settings › Privacy & Security** and click **Open Anyway**.

Updates are signed. The app checks for a new version when it starts, then every hour
(you can change how often in **App settings › Update › About**). It never installs one by itself: you
install it in one click, from the message that appears or from **App settings › Update › About**.

Data lives in the user data folder:

- Linux: `~/.local/share/kick-miner`
- Windows: `%APPDATA%\kick-miner`
- macOS: `~/Library/Application Support/kick-miner`

## <a name="features"></a>Features

Work in progress.
