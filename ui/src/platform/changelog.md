# Changelog

Every release of Kick Miner, newest first, with the same notes as its GitHub release. After an update, the dashboard's “What's new” window lists the releases after the version the user had before.

## Unreleased

## v1.0.3

### Fixes
- Scrolling up a long list, like Channel points, no longer jumps back down.
- A long list no longer uses the processor for nothing while you are not scrolling.

## v1.0.2

### Features
- Interface size, from 80 % to 150 %, in the desktop app.
- Minutes left on every Drop.
- One progress bar per campaign, a stretch per reward, with its dates everywhere.
- “Sync with Kick Alerts” sends what each account is doing, under a name you choose.
- Add an account with Miner Connect or Cookie-Editor, with an animated guide.
- Home Assistant gives the same details as Twitch Miner, with Kick Miner's own icon.

### Changes
- Home shows each campaign with its stream, its reward and its step.
- “Recent activity” is the Journal's own table.
- Channels are selected and edited like accounts on Home.

### Fixes
- Long lists and the channel points page freeze much less.
- Pages no longer move when a time or a count changes.
- An account watching a Drop never says it has nothing to watch.
- Home Assistant diagnostics no longer hold account ids.

Only if you wrote your own script for the local API: `SET_GLOBAL_SETTINGS` now also needs `interface_scale`. Nothing changes for Docker, the apps or Home Assistant.

## v1.0.1

### Features
- Every page remembers its tab, filters and view, and a link opens it just as it is.
- A refresh button on the Inventory page.
- "Send stats to Kick Alerts" is on by default for a new account.

### Changes
- A new account farms in-game items and emotes too, never unlinked categories.
- Each channel of the list shows its place.

### Fixes
- The Watch order follows its rules strictly from top to bottom.
- Garbled or stretched rows in long lists.
- An account never watches its own channel.
- An unlinked game is farmed only while "Unlinked categories" is on.
- A renamed account and its new picture show without signing in again.

## v1.0.0

### Features
The first version of Kick Miner: Kick Drops, channel points and level challenges on as many accounts as you want, with no browser open.

- A desktop app for Linux, Windows and macOS, or the same dashboard on Docker, a NAS or a Raspberry Pi.
- Add an account in one click with the Miner Connect extension, or paste its token.
- "What to farm, in order": drag the rows into your order, pin or exclude campaigns.
- Channel points: your channel list, its watch order and a goal per channel.
- Level, XP, Daily Reward and challenges, opened by themselves.
- Inventory, Journal and stats, in 29 languages.
- Notifications to Discord, Telegram and webhooks.
- Home Assistant integration, local API and remote access from your phone.

It needs a kick-alerts.com account: the Drops campaigns come from there. Your stats are sent only if you turn them on.
