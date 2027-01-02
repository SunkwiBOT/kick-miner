# Security & privacy

How your Kick sessions are protected, and what Kick Miner sends where.

- **No Kick password.** The session comes from your browser, through
  [Account Token](add-an-account.md) or a token copied with Cookie-Editor, and is encrypted on disk. Removing an
  account deletes it here; signing out of kick.com in that browser ends it on Kick.
- **An optional app password** on the desktop; with Docker, the dashboard's own password,
  chosen the first time you open it and kept as an Argon2id hash. Whoever opens that page first
  chooses it: open it before exposing the server to the Internet, or set `MINER_PASSWORD`. A data
  folder already in use never opens it by itself: without its password, the server refuses to
  start. A file named `choose-password`, created there, asks for a new one, and choosing it revokes
  every local API token (see [Docker](docker.md#the-password)).
- **Accounts moved in a file.** An export holds no sign-in unless you ask for it. The sign-in of your
  accounts and their proxies then leave the app in a file, so the password that opens the app is
  asked again. It is not when a proxy or Home Assistant signs you in: whoever is at a dashboard left
  open there can export the accounts. Give the file a password and nothing in it can be read without it: it is encrypted
  like the sessions on disk (AES-256-GCM, with a key made from the password by Argon2id), and a
  forgotten one cannot be recovered. Without a password, whoever has the file can use the accounts.
  If one leaks, sign out of kick.com in the browser each
  sign-in came from, or change the Kick passwords. No local API token can export or
  import a sign-in.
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
