<p align="center">
  <img src="ui/public/logo.svg" width="112" height="98" alt="Kick Miner logo">
</p>

<h1 align="center">Kick Miner</h1>

<h3 align="center"><a href="https://kick-alerts.com/kick-miner/demo">Try the demo</a></h3>

<p align="center">
  <strong>Farm Kick Drops, channel points and level challenges on as many accounts as you want, with no browser and no Kick tab open.</strong><br>
  A desktop app for Linux, Windows and macOS, or the same web dashboard on Docker, a NAS, a Raspberry Pi or Home Assistant. <strong>Light: under 100 MB of RAM</strong>.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/kick-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/kick-miner?label=release&color=53fc18" alt="Latest release"></a>
  <a href="https://github.com/SunkwiBOT/kick-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fkick-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-53fc18" alt="Platforms: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/kick-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-53fc18?logo=docker&logoColor=white" alt="Docker image for amd64 and arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-53fc18?logo=homeassistant&logoColor=white" alt="Home Assistant app"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-53fc18" alt="AGPL-3.0 license"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> •
  <a href="https://kick-alerts.com/kick-miner/demo">Try the demo</a> •
  <a href="docs/wiki/README.md">Documentation</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/kick-miner/issues/new">Report a bug</a>
</p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="docs/media/en/presentation.avif" alt="Video overview of Kick Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Which one do I need?**

| App | Integration |
|---|---|
| Runs Kick Miner on your Home Assistant machine. Needs Home Assistant OS. | Shows and controls Kick Miner in Home Assistant, wherever it runs: the app, Docker, a NAS or another computer. |
| [![App Kick Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Kick Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-kick-miner&category=integration) |

They work together: the app runs Kick Miner, and the integration brings its accounts to your dashboards and automations.

## Features

<table>
<tr><th>Feature</th><th width="346">In action</th></tr>
<tr>
<td><strong>Many accounts, one app</strong><br>Each account farms Drops and channel points on up to 2 channels, Kick's limit. Its Overview shows what it watches now, what comes next and why. The Home page shows the campaign each account farms, its dates and its progress bar. “Change” leaves the watched channel, for a while or for good.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="docs/media/en/accounts-mining.avif" width="320" alt="Every account farming, on the Home page"></a></td>
</tr>
<tr>
<td><strong>Add an account with its token</strong><br>Account Token, our browser extension for <a href="https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih">Chrome, every Chromium browser</a> and <a href="https://addons.mozilla.org/firefox/addon/account-token/">Firefox</a>, shows the token of the kick.com account you are signed in to: copy it, then paste it. Cookie-Editor copies it too. “Add an account” shows both ways step by step, and up to 50 tokens import at once.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/add-account.avif"><img src="docs/media/en/add-account.avif" width="320" alt="“Add an account”: Account Token's guide shows the token copied, then it is pasted and checked"></a></td>
</tr>
<tr>
<td><strong>What to farm, in order</strong><br>A farm list per account: priority categories, in-game items, emotes, linked and unlinked categories, badges. Drag the rows, switch one off, keep only your pinned campaigns. “Unlinked categories” can take only your priority ones. A campaign's bar has a stretch per reward: point at one for its minutes and state.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="docs/media/en/drops-order.avif" width="320" alt="The farming order, then “What to farm, in order”"></a></td>
</tr>
<tr>
<td><strong>Every Drops campaign</strong><br>Every running Kick campaign as a calendar or as cards, with search, filters and each campaign's details. Every campaign shows its start and end dates and its time left.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="docs/media/en/drops-catalogue.avif" width="320" alt="Every campaign as a calendar, as cards, then a campaign's details"></a></td>
</tr>
<tr>
<td><strong>Inventory and claims</strong><br>Rewards to claim, in progress, waiting for the publisher account link, and claimed; claimed automatically by default.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="docs/media/en/drops-inventory.avif" width="320" alt="The Kick inventory and its sections"></a></td>
</tr>
<tr>
<td><strong>Exclusions, side by side</strong><br>Ignore a campaign or a Drop, exclude a category or a word, for Drops or channel points apart; a campaign left out says why. A channel can be left out everywhere.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="docs/media/en/exclusions.avif" width="320" alt="A category and a word excluded"></a></td>
</tr>
<tr>
<td><strong>Level and challenges</strong><br>Each account's level, XP, day streak and Daily Reward; cases and challenges opened as soon as they are ready, and a live channel watched for XP when nothing else is, unless you turn that off.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/level-challenges.avif"><img src="docs/media/en/level-challenges.avif" width="320" alt="An account's Level & XP and its challenges"></a></td>
</tr>
<tr>
<td><strong>Channel points</strong><br>A channel list imported from a list, another account or the followed channels; subscribed channels first, a goal per channel.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/channel-points.avif"><img src="docs/media/en/channel-points.avif" width="320" alt="A channel found by search joins the list"></a></td>
</tr>
<tr>
<td><strong>Predictions</strong><br>Bet with a strategy or your own betting table, at a set time or as soon as your conditions are met, or on the outcome with the title you choose. The effect of your own bet on the odds is counted, and a loss limit stops the bets on a channel. Virtual strategies try other settings without spending your channel points, and a detailed history keeps every prediction. Off by default.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="docs/media/en/predictions.avif" width="320" alt="The betting strategies, a new one made from a betting table, then the history of the bets"></a></td>
</tr>
<tr>
<td><strong>Apply to other accounts</strong><br>A change made on one account, made again on the accounts you tick, nothing else touched. Copy another account's settings in one go, or export the accounts and the settings you choose to a file.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="docs/media/en/apply-to-accounts.avif" width="320" alt="A setting changed, then applied to other accounts"></a></td>
</tr>
<tr>
<td><strong>Journal and statistics</strong><br>Every event, every request to Kick and, if you want, every prediction; an error message says what is going on and leads to its details. Channel points, Drops and watch time over 7, 30 or 90 days, and each channel's curve.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/stats.avif"><img src="docs/media/en/stats.avif" width="320" alt="The Stats page over 30 days"></a></td>
</tr>
<tr>
<td><strong>Your stats on kick-alerts.com</strong><br>Optional: minutes watched, points earned and Drops claimed hour by hour, viewable remotely, and Kick Miner's live status: it sends what each account is doing (its state, what it watches, its campaigns' progress and its problems) every 15 minutes, and sooner when an account pauses or has a problem. It shows there under the name set in “Name shown on Kick Alerts”, never the computer's name.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="docs/media/en/site-stats.avif" width="320" alt="An account's “Sync with Kick Alerts”"></a></td>
</tr>
<tr>
<td><strong>Notifications</strong><br>Discord, Telegram, ntfy and webhooks: normal, compact or your own messages with a live preview and mentions of a Discord role or member, per account and in their own language. A summary of the day comes as a picture or as text.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="docs/media/en/notifications.avif" width="320" alt="The message formats and their live preview"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>An app with the dashboard in Home Assistant's sidebar, and an integration with each account's sensors, a switch, buttons and events, with the same details as Twitch Miner's. With the integration, the sidebar shows Kick Miner's own icon.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="docs/media/en/home-assistant.avif" width="320" alt="Kick Miner in Home Assistant's sidebar"></a></td>
</tr>
<tr>
<td><strong>Local API and remote access</strong><br>Tokens with their own permissions and webhooks; the desktop app's dashboard on your phone through Cloudflare Quick Tunnel or Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/local-api.avif"><img src="docs/media/en/local-api.avif" width="320" alt="The dashboard password, the proxies, then the local API"></a></td>
</tr>
<tr>
<td><strong>Desktop or server</strong><br>Linux, Windows and macOS, or Docker, a NAS, a Raspberry Pi or the server binary: the same dashboard. The computer stays awake while an account farms; on a server, you choose the password in your browser.</td>
<td></td>
</tr>
<tr>
<td><strong>Safe by default</strong><br>No Kick password: the session comes from your browser and is encrypted on disk; an optional app password, signed updates installed when you say so.</td>
<td></td>
</tr>
<tr>
<td><strong>29 languages</strong><br>A tray icon, desktop notifications, start with the system; every page remembers how you left it. An interface size from 80 to 150 % in the desktop app.</td>
<td></td>
</tr>
</table>

> [!NOTE]
> Signing in to a [kick-alerts.com](https://kick-alerts.com) account is optional: it brings the Drops
> catalogue every 2 minutes and your stats on kick-alerts.com. What the app sends, and when:
> [Security & privacy](docs/wiki/security-and-privacy.md).

## <a name="download"></a>Download

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installer](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_x64-setup.exe) · [portable](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_x64_portable.exe)<br><sub>ARM64: [installer](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_arm64-setup.exe) · [portable](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_arm64_portable.exe)</sub> | [Disk image](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_macos_universal.dmg)<br><sub>13 or later, Intel and Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/kick-miner) · [Linux server](docs/wiki/install.md#linux-server)<br><sub>amd64 and arm64</sub> |

<details>
<summary><strong>macOS</strong>: the first launch</summary>

The macOS build is not notarized: the first time, open the app, then go to
**System Settings › Privacy & Security** and click **Open Anyway**. Terminal commands, data
folders and updates: [Install](docs/wiki/install.md).

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>: <code>compose.yaml</code></summary>

```yaml
services:
  miner:
    image: ghcr.io/sunkwibot/kick-miner:latest
    pull_policy: always
    restart: unless-stopped
    ports: ["8080:8080"]
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, then open <http://localhost:8080> at once: the first person who opens it chooses the password.
The variables, HTTPS behind a reverse proxy and single sign-on: [Docker](docs/wiki/docker.md).

</details>

## Documentation

| | |
|---|---|
| **Get started** | [Install](docs/wiki/install.md) · [Add an account](docs/wiki/add-an-account.md) · [On your phone](docs/wiki/phone.md) |
| **Farm** | [Drops](docs/wiki/drops.md) · [Channel points](docs/wiki/channel-points.md) · [Level & challenges](docs/wiki/level-and-challenges.md) · [Journal & statistics](docs/wiki/journal-and-statistics.md) · [Notifications](docs/wiki/notifications.md) · [Kick Alerts account](docs/wiki/kick-alerts-account.md) |
| **Run on a server** | [Docker](docs/wiki/docker.md) · [Home Assistant](docs/wiki/home-assistant.md) |
| **Scripts** | [Local API & remote access](docs/wiki/local-api-and-remote-access.md) |
| **Help** | [Security & privacy](docs/wiki/security-and-privacy.md) |

> [!WARNING]
> This project is not affiliated with Kick. Automating an account may break Kick's terms or
> a campaign's rules.

By the team behind [**Twitch Alerts 🔔**](https://ttv-alerts.com) and
[**Kick Alerts 🔔**](https://kick-alerts.com), the Discord bots that announce live streams and
Drops campaigns. [AGPL-3.0](LICENSE).
