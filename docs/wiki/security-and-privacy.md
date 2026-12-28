# Security & privacy

How your Kick sessions are protected, and what Kick Miner sends where.

- **No Kick password.** The session comes from your browser, through
  [Account Token](add-an-account.md) or a token copied with Cookie-Editor, and is encrypted on disk. Removing an
  account deletes it here; signing out of kick.com in that browser ends it on Kick.
- **An optional app password** on the desktop; with Docker, the dashboard's own password
  (`MINER_PASSWORD`, see [Docker](docker.md)).
- **Signed updates**, installed only when you say so (see [Install](install.md)).
- **A proxy** for every account or one per account, and one for all kick-alerts.com traffic.
- **Signed in to kick-alerts.com**, the app sends what [Kick Alerts account](kick-alerts-account.md)
  lists, and nothing else about you.

## Source code and licence

Kick Miner is open source, under the [AGPL-3.0](../../LICENSE) licence. The version number at the
bottom of the menu, and **Source code** in the app settings, open the source of the version you
run. If you change Kick Miner and let other people use yours, over a network included, offer them
your source too: set `repository.url` in `package.json` to your own repository before you build, and
those links open it.
