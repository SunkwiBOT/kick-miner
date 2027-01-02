# Kick Miner's local API (for app version 0.0.0)

This is the same API the app's own dashboard uses, documented for scripts
and other apps. It has no version header: a new release may add fields or
routes, never remove or repurpose one without saying so in its release
notes. The version above is the release this page comes with, written when
it is published.

Base URL: wherever the dashboard answers (`http://127.0.0.1:8080` by
default for the Docker/NAS image). The desktop app answers on a port of its
own (`http://127.0.0.1:8091` by default, the addresses shown in
**App settings › Security & proxy › Local API**), and on the
**Remote access** address while that is on, at a port chosen fresh each time
it starts. Read it from the Settings page; don't hardcode it.

On the desktop app's own port, only a token signs in (below): the dashboard's
password and its session cookie are refused there. It listens on
`127.0.0.1` for **This computer**, on every network address of the computer
for **The local network**, where it answers only a device of the local
network (a private, link-local or Tailscale address): any other address is
refused with `403 PROXY_NOT_LOCAL`.

The local API answers only while its switch, **App settings › Security & proxy › Local API ›
Local API**, is on, as it is by default. Off, every token is refused as an
unknown route would be (`404 NOT_FOUND`, on every route), its open streams
end and the desktop app closes its port; the dashboard's own sign-in keeps
working. A server's dashboard switches it with
[`POST /api/local-api/switch`](#post-apilocal-apiswitch), the desktop app's
window with its own port controls.

## Authentication

Every request needs either:

- The dashboard's own session (its password, chosen at the first visit or set in
  `MINER_PASSWORD`, as a cookie after signing in,
  or as `Authorization: Bearer <password>`): counts as **admin**, every
  permission below.
- A local API token: `Authorization: Bearer mkt_…`, created in Settings →
  Local API. Unlimited tokens, each with its own name, permissions, expiry
  (never, 30 days, 90 days, 1 year) and optional IP allowlist (addresses or
  CIDR ranges; empty allows any address). A token's secret is shown once,
  at creation; losing it means creating a new one.

A request with no valid credential gets `401 UNAUTHORIZED`, whatever the
reason (unknown, revoked, expired, or sent from an address outside the
token's allowlist): the answer never tells a guess apart from a real token.
A real token lacking the permission a route or command needs gets
`403 MISSING_PERMISSION` instead. Wrong bearer values are rate-limited like
wrong passwords (five in a row lock that address out for 30 seconds, `429`
with `Retry-After`), but counted separately: a script with a stale token
never locks the owner out of the dashboard.

Tokens and webhooks are the app's own: only the desktop app's window and the
dashboard's own session (above) list, create, change, test or revoke them. A
token gets `403 APP_ONLY` on every route of [Tokens](#get-apilocal-apitokens) and
[Webhooks](#get-apilocal-apiwebhooks), whatever its permissions, `admin` included,
so a stolen token can neither mint itself a successor, revoke yours, nor
send the events to an address of its own. The one exception: a token may
revoke itself (`POST /api/local-api/tokens/revoke-self`). [Moving accounts](#post-apiaccounts-fileexport)
through a file is the app's own too: no token reads or writes an account's sign-in that way.

Revoking a token, or its expiry, also ends the live streams it opened
(`/api/local-api/events`, `/api/events`); signing out ends the ones a
dashboard session opened.

A write from another site's page is refused (`403 CROSS_SITE_REQUEST`), a
browser extension's page included.

The app password itself (`SET_PASSPHRASE`) and locking the app (`LOCK`) are
never available through this API (`501 NOT_SUPPORTED`): only the desktop
app's own window manages them. While the desktop app's password locks it,
only `GET /api/snapshot` (the lock screen's reduced state), the live streams
and the `UNLOCK` command answer; everything else gets `423 VAULT_LOCKED`.

## Errors

Every refusal is JSON (`Content-Type: application/json`) with exactly one
field, a stable code, the same on every route:

```json
{ "code": "MISSING_PERMISSION" }
```

Build on the code and the HTTP status, never on a message: there is none, and
no other field is ever added. What a client needs beyond the code comes in
headers: `Retry-After` (seconds) on a `429`. An unknown route, a known one
asked with another method, and any route asked with a token while the local
API is off, answer `404 NOT_FOUND`; a body or a query this API
cannot read (not JSON, too large, another shape, an extra key), and a
websocket route asked without its upgrade, `400 INVALID_REQUEST`. A failure
of the app itself answers its own code with a `5xx` status, never `502` or
`504` (a reverse proxy puts its own page there): an outside service that
fails answers `424`. Every code is a value of `ErrorApiMessage` in
`ui/src/lib/bindings/`.

A success is the resource itself, never wrapped (`{ data }`, `{ ok }`,
`{ status }` around it): a JSON object named by its route, or `204` without
a body when there is nothing to say, never `{}`.

## Permissions

| Permission | Allows |
|---|---|
| `accounts:read` | The whole app state (`GET /api/snapshot`), the live event stream |
| `accounts:write` | Add accounts, refresh, pause, reorder, change an account's settings (turning on or changing its bets, or channel points farming over a bet, also needs `points:write`, its auto-claim `drops:write`); needed by every `POST /api/command` |
| `accounts:delete` | Remove an account (`REMOVE_ACCOUNT`) |
| `drops:read` | The Drops catalogue, channel lookups and search |
| `drops:write` | Claim a Drop (`CLAIM_DROP`), turn an account's auto-claim on |
| `points:read` | Channel points statistics and curves |
| `points:write` | Spend channel points: turn an account's bets on or change them while on, turn channel points farming on over a bet, bet again on a channel its loss limit stopped (`RESUME_BETTING`) |
| `points:redeem` | Reserved |
| `points:delete` | Reserved |
| `settings:read` | Check for updates, preview the notifications, read how the dashboard's pages were left |
| `settings:write` | Change the global settings (`SET_GLOBAL_SETTINGS`), sign in to or out of kick-alerts.com (`CANCEL_ACCOUNT_SIGN_IN`, `SIGN_OUT_ACCOUNT`), keep how the dashboard's pages were left |
| `logs:read` | Journal, technical logs, request log |
| `admin` | Everything above, plus unlocking the desktop app (`UNLOCK`), the dashboard's WebSocket, turning the auto-lock off or lengthening it, and where the miner connects or sends events (below). Never the tokens nor the webhooks: only the app itself manages them (above) |

A token without `settings:write` gets the snapshot (route and live stream)
with the credentials it holds blank: the proxies (global, per account and
for kick-alerts.com), the Discord and webhook notification addresses, the
webhook notification's `Authorization`, the Telegram bot token and chat, the
ntfy server, topic and token, and
a pending kick-alerts.com sign-in code. A token that may change the settings
may read them.

Where the miner connects or sends its events is an admin's call: a token
without `admin` may save the settings but not change a proxy (global, per
account, for imported accounts or for kick-alerts.com) or a notification
target, nor import tokens over existing accounts' settings
(`apply_existing_settings`), and the proxy and notification test buttons (`/api/proxy/test`,
`/api/notifications/test`) need `admin`. Otherwise a narrower token could
point the miner at your local network from its own position. On a server with
`MINER_PUBLIC_URL`, the notification webhook and the ntfy server reach the
local network only with their own `allow_local` on; otherwise saving or testing it
answers `WEBHOOK_LOCAL_ADDRESS`.

An account's `settings.sync_account` (“Sync with Kick Alerts”) decides
whether it sends its hourly stats and its live status (its state, every
channel it watches, the campaign farmed for Drops with each drop's progress,
its problems and the next campaigns in its queue) to
kick-alerts.com, every 15 minutes, while the app is signed in; signed out,
nothing is sent. It is on by default for new accounts; an account
switched off before stays off. Changing it is an account settings change
(`SET_ACCOUNT_SETTINGS`, `accounts:write`). The
kick-alerts.com proxy (`account_proxy` in the global
settings) carries every request to that site: catalogue, sign-in, stats and
live status.

**Presets**, offered when creating a token instead of picking permissions
one by one:

| Preset | Grants |
|---|---|
| Read only | Every `*:read` permission |
| Control | Every `*:read` and `*:write` permission |
| Admin | `admin` (every permission; never the tokens nor the webhooks) |

Token management (`/api/local-api/tokens*`, a token's own self-revoke
aside) and webhook management (`/api/local-api/webhooks*`) are the app's
own, refused to every token whatever it holds: they can create more access
or send the events elsewhere, so only the app itself gets them.

## Routes

Every route the server answers, method by method. The list is the route
table itself (`ApiRoute` in `miner-core`, `RoutesApi` in the bindings):
this section names each `METHOD /path` of the table and nothing else,
and each route answers its own methods and nothing else, so a route cannot
be added, removed or given another method without this list following.

Paths are lowercase words joined by `-`, query parameters and JSON keys are
`snake_case`, values of a fixed set are `SCREAMING_SNAKE_CASE`. A `GET` reads
and changes nothing, takes its parameters as a query string (a list is one
key, its items joined by commas: `?account_ids=1,2`) and answers `200`; a
`POST` acts, takes a JSON body (`Content-Type: application/json`) and
answers `200` with what it made, `201` with a resource it created, `202`
with work that goes on in the background, or `204` without a body. Every
shape is a TypeScript type under `ui/src/lib/bindings/`, generated from the
same Rust types the server answers with.

Every route may also answer the refusals of [Authentication](#authentication)
and [Errors](#errors), which are not repeated below: `401 UNAUTHORIZED`,
`429 TOO_MANY_ATTEMPTS`, `403 MISSING_PERMISSION` or `403 APP_ONLY`,
`404 NOT_FOUND` while the local API is off (a token), `423 VAULT_LOCKED`
while the app password locks the desktop app, `400 INVALID_REQUEST` for a
query or body it cannot read, and a `5xx` failure of the app itself
(`STORAGE_ERROR`, `UNKNOWN_ERROR`). A route that reaches Kick or
kick-alerts.com may answer `424` with what failed there (`NETWORK_ERROR`,
`INVALID_RESPONSE`, `ACCOUNT_UNREACHABLE`, `ACCOUNT_REFUSED`). **Errors** below lists what a route
answers beyond those.

The examples use `curl` and `jq`, with `$TOKEN` holding a token's secret and
the server at `http://127.0.0.1:8080`.

Not in this API, on purpose: what only the desktop window does on its own
computer (closing or hiding the window, quitting, opening a folder, a link or
a file save dialog, starting with the computer, opening its own local API
port, downloading and installing an update, Remote access itself) and the
app password (above). The desktop window reaches the same actions as these
routes through its own commands, listed for developers in
[`INTERNAL-API.md`](INTERNAL-API.md).

### Signing in and the app

#### `GET /api/health`

- **Permission:** none; answered outside the sign-in, for Docker's health check
- **Takes:** nothing
- **Answers:** `204` while the server runs
- **Errors:** none

#### `GET /api/auth`

- **Permission:** none: it tells whether this request is signed in
- **Takes:** nothing
- **Answers:** `200` `AuthResponseType`: how the request signed in and what it may do
  - `permissions`: `ADMIN` for the dashboard's own sign-in, a token's own list
  - `password.origin`: where the password comes from: `TO_CHOOSE` until the first visitor chooses it,
    `CHOSEN`, `GIVEN` by `MINER_PASSWORD`, `GIVEN_OVER_CHOSEN` when that replaces a chosen one
  - `password.min_chars`: the shortest password it takes
  - `password.file`: the file that asks for a new password, once created in the data folder
  - `password.resets`: whether that file is there; choosing a password then revokes every token
- **Errors:** `404 NOT_FOUND` for a token while the local API is off

```json
{ "auth": { "authorized": true, "public": false, "via_header": false, "header_user": null, "header_name": null, "ingress_trust": false, "permissions": ["ACCOUNTS_READ", "DROPS_READ"], "password": { "origin": "CHOSEN", "min_chars": 12, "file": "choose-password", "resets": false } } }
```

#### `POST /api/auth`

- **Permission:** none: the dashboard's sign-in form
- **Body:** `DashboardLoginRequestType`: `{ "password": "…" }`
- **Answers:** `204`, with the session cookie
- **Errors:** `401 WRONG_PASSWORD`; a token's server (the desktop app's own port) answers
  `401 UNAUTHORIZED`

#### `POST /api/auth/choose-password`

- **Permission:** none: the page a server without a password opens on. Until it is chosen, every
  other route but `GET /api/health` and `GET /api/auth` answers `403 PASSWORD_NOT_CHOSEN`,
  whatever the credential
- **Body:** `DashboardLoginRequestType`: `{ "password": "…" }`
- **Answers:** `204`, with the session cookie, to the first one only. Asked for by the file
  `choose-password`, the choice also revokes every token
- **Errors:** `409 PASSWORD_ALREADY_CHOSEN`, also when `MINER_PASSWORD` sets it;
  `422 PASSWORD_TOO_WEAK` under 12 characters or for an example value

#### `POST /api/auth/change-password`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token)
- **Body:** `ChangePasswordRequestType`: `{ "current": "…", "next": "…" }`
- **Answers:** `204`: every other dashboard session ends, the tokens stay
- **Errors:** `401 WRONG_PASSWORD`, `422 PASSWORD_TOO_WEAK`, `501 NOT_SUPPORTED` when
  `MINER_PASSWORD` sets it

#### `DELETE /api/auth`

- **Permission:** any valid credential
- **Takes:** nothing
- **Answers:** `204`: a cookie session ends and its cookie is cleared; a token ends only its own
  open streams, the token itself staying valid
- **Errors:** none of its own

#### `POST /api/activity`

- **Permission:** `admin`
- **Takes:** nothing
- **Answers:** `204`: counts as activity for the auto-lock's idle limit, as the dashboard does
  while it is in use
- **Errors:** none of its own

#### `GET /api/app`

- **Permission:** `admin`
- **Takes:** nothing
- **Answers:** `200` `AppInfoResponseType`: the app's name, version and system, with its data and
  log folders on the machine it runs on
- **Errors:** none of its own

```json
{ "app": { "name": "Kick Miner", "version": "2.0.0", "platform": "linux x86_64", "data_dir": "/data", "logs_dir": "/data/logs" } }
```

### State and commands

#### `GET /api/snapshot`

- **Permission:** `accounts:read`
- **Takes:** nothing
- **Answers:** `200` `SnapshotResponseType`: the whole app state, accounts, campaigns, settings,
  the kick-alerts.com connection (`site_account`) and the vault status; what a token may not
  see is blank (see [Permissions](#permissions))
- **Errors:** none of its own

```json
{ "snapshot": { "version": "2.0.0", "accounts": [{ "id": "12345678", "login": "someone", "status": "MINING", "…": "…" }], "settings": { "…": "…" }, "site_account": { "…": "…" }, "…": "…" } }
```

#### `POST /api/command`

- **Permission:** `accounts:write`, plus the command's own ([Commands](#commands-post-apicommand))
- **Body:** `CommandType`: one command, `{ "command": "<NAME>", …its fields }`
- **Answers:** `204` once done
- **Errors:** each command's own, listed with it: `404 UNKNOWN_ACCOUNT` for an account id the
  app does not have, `422` for a value it refuses, `501 NOT_SUPPORTED` for what only the
  desktop window does

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"command":"REFRESH_ACCOUNT","account_id":"12345678"}' http://127.0.0.1:8080/api/command
```

#### `GET /api/local-api/events`

- **Permission:** `accounts:read`
- **Takes:** nothing
- **Answers:** `200`, a [Server-Sent Events](https://html.spec.whatwg.org/multipage/server-sent-events.html)
  stream (`text/event-stream`): one `snapshot` event with the whole state as soon as it
  connects and again on every change, and one event per journal entry as it happens
  (`event: <EVENT_KIND>`, `data: <the event as JSON>`). It ends with the session or token
  that opened it (sign-out, revocation, expiry, the local API turned off)
- **Errors:** `404 NOT_FOUND` for every caller while the local API is off

The live journal comes with `accounts:read`, while the journal's history
(`GET /api/history`) asks for `logs:read`: a token that may watch the
accounts sees what happens to them from now on, not what happened before.
Without `logs:read`, the snapshot's `recent_events` is empty too, over HTTP
and here.

```bash
curl -N -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/local-api/events
```

```text
event: snapshot
data: {"type":"SNAPSHOT","snapshot":{"version":"2.0.0","accounts":[…]}}

event: POINTS_EARNED
data: {"id":4211,"at":"2026-12-12T10:00:00Z","account_id":"12345678","account_login":"someone","kind":"POINTS_EARNED","category":"POINTS","title":"+50 points","context":{…}}
```

#### `GET /api/events`

- **Permission:** `admin`
- **Takes:** a WebSocket upgrade
- **Answers:** `101`, the dashboard's own live channel (`ServerMessageType` messages); scripts
  use `GET /api/local-api/events` instead, whose shape does not change with the dashboard
- **Errors:** `400 INVALID_REQUEST` without the upgrade; `403 CROSS_SITE_REQUEST` from
  another site's page

### Adding accounts

A Kick account is added from its kick.com session token, pasted in the
dashboard or sent through these routes (`accounts:write`). A new account starts with its farming off, like one added
in the dashboard: turn it on with `SET_ACCOUNT_MINING_ENABLED` once it shows
up in the snapshot.

#### `POST /api/login-flow/check-token`

- **Permission:** `accounts:write`
- **Body:** `CheckPastedTokenRequestType`: `{ "token": "kat_…" }`, kick.com's `session_token`
  cookie as-is, the whole `Cookie` header that holds it, or `Bearer kat_…`
- **Answers:** `200` `CheckPastedTokenResponseType`: who it is and whether it is already added
- **Errors:** `422 INVALID_TOKEN`

```json
{ "check": { "login": "someone", "display_name": "Someone", "already_added": false } }
```

#### `POST /api/login-flow/import-tokens`

- **Permission:** `accounts:write`; a proxy for the new accounts, or `apply_existing_settings`,
  `admin`
- **Body:** `ImportTokensRequestType`: `{ "tokens": […], "settings": { "proxy": "" }, "apply_existing_settings": false }`,
  at most 50 tokens of 256 characters
- **Answers:** `202` `ImportTokensResponseType`: the import, each line `PENDING`, followed in the
  snapshot's `import` (below)
- **Errors:** `400 INVALID_REQUEST` past 50 tokens

```json
{ "import": { "flow_id": "4d0e8a71b25c96f3", "lines": [{ "status": "PENDING" }], "status": "RUNNING" } }
```

#### `POST /api/accounts-file/export`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token): no token, `admin`
  included, ever reads an account's sign-in
- **Body:** `ExportAccountsRequestType`: the `accounts` with their settings, the `account_ids` to
  export, the `password` that protects the file (`null` for none), and `current_password`, the
  dashboard's own, asked again unless a trusted header or Home Assistant signs you in
- **Answers:** `200` `ExportAccountsResponseType`: the `content` of the file
- **Errors:** `401 WRONG_PASSWORD`, `400 INVALID_REQUEST` for a file password under
  12 characters, `404 UNKNOWN_ACCOUNT`, `422 PROXY_UNREADABLE`

```json
{ "content": "{\n  \"kind\": \"kick-miner/account-settings\",\n  \"version\": 3, …" }
```

#### `POST /api/accounts-file/open`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token)
- **Body:** `OpenAccountsFileRequestType`: the `content` of the file, 8 MiB at most, and its
  `password` or `null`
- **Answers:** `200` `AccountsFileOpeningType`: `OPENED` with the accounts found, their settings and
  whether each has a proxy, never a sign-in nor a proxy's address; or `REFUSED` with its `problem`:
  `PASSWORD_REQUIRED`, `WRONG_PASSWORD`, `DAMAGED`, `NEWER`, `NOT_OURS`, `NOT_JSON`, `TOO_LARGE`
- **Errors:** none of its own

```json
{ "status": "REFUSED", "problem": "PASSWORD_REQUIRED" }
```

#### `POST /api/accounts-file/import`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token)
- **Body:** `ImportAccountsRequestType`: the same `content` and `password`, and the `accounts` to
  take from it, each with its `id` and, for one that is new, its `settings`
- **Answers:** `202` `ImportTokensResponseType`: the import, followed in the snapshot's `import` as
  for a list of tokens (below). A new account whose sign-in has ended is added all the same, and its
  line reads `SIGN_IN_AGAIN`
- **Errors:** `400 INVALID_REQUEST` for a file that cannot be opened, `404 UNKNOWN_ACCOUNT` for an
  account the file does not hold

```json
{ "import": { "flow_id": "4d0e8a71b25c96f3", "lines": [{ "status": "PENDING" }], "status": "RUNNING" } }
```

#### Step by step

The session is kick.com's `session_token` cookie: its `kat_…` value as-is,
the whole `Cookie` header that holds it, or `Bearer kat_…`. Check one first,
if you like: who it is and whether it is already added.

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"token":"kat_AbCdEf0123456789-_xyz"}' \
  http://127.0.0.1:8080/api/login-flow/check-token
```

```json
{ "check": { "login": "someone", "display_name": "Someone", "avatar_url": "https://…", "already_added": false } }
```

Then import one or more: `settings.proxy` is the proxy for the new accounts
(empty for none, `admin` to set one), and `apply_existing_settings` also
applies it to accounts already added (`admin`):

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"tokens":["kat_AbCdEf0123456789-_xyz"],"settings":{"proxy":""},"apply_existing_settings":false}' \
  http://127.0.0.1:8080/api/login-flow/import-tokens
```

```json
{ "import": { "flow_id": "4d0e8a71b25c96f3", "lines": [{ "status": "PENDING" }], "status": "RUNNING" } }
```

The import runs in the background, one line per session in the order given:
follow `import` in the snapshot (`GET /api/snapshot`, or each `snapshot`
event of `GET /api/local-api/events`) until its `status` is `COMPLETED` (or
`CANCELLED` after `CANCEL_IMPORT_TOKENS`), each line then `IMPORTED` with
its `account_id` (and `refreshed`, `true` for an account already listed whose
sign-in it refreshed) or `FAILED` with its `problem` (an error code, such as
`INVALID_TOKEN` for a session Kick refuses). `DISMISS_IMPORT_TOKENS` clears
it from the snapshot.

```bash
until [ "$(curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/snapshot | jq -r '.snapshot.import.status')" != RUNNING ]; do sleep 2; done
curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/snapshot | jq -c '.snapshot.import.lines'
# [{"status":"IMPORTED","account_id":"12345678","refreshed":false}]
```

### Drops and channels

#### `GET /api/catalog`

- **Permission:** `drops:read`
- **Takes:** nothing
- **Answers:** `200` `CatalogResponseType`: every Drops campaign the app knows, as last read
- **Errors:** none of its own

```json
{ "campaigns": [{ "id": "a1b2c3", "name": "Spring campaign", "category": { "id": "13", "name": "Rust", "slug": "rust" }, "…": "…" }] }
```

#### `GET /api/channel`

- **Permission:** `drops:read`
- **Query:** `ChannelQueryType`: `login`
- **Answers:** `200` `ChannelResponseType`: the channel as Kick shows it now
- **Errors:** `404 UNKNOWN_CHANNEL`

```json
{ "channel": { "id": "668", "login": "xqc", "display_name": "xQc", "live": true, "viewers": 51000, "title": "Rust day" } }
```

#### `POST /api/channels/lookup`

- **Permission:** `drops:read`
- **Body:** `ChannelsLookupRequestType`: `{ "logins": […] }`, at most 500
- **Answers:** `200` `ChannelsLookupResponseType`: the channels found, the logins Kick does not
  know (`missing`) and those it could not check this time (`unchecked`). A channel's `login` is
  its address on Kick: `better_voice` can answer `better-voice`
- **Errors:** `400 INVALID_REQUEST` past 500 logins

```json
{ "channels": [{ "id": "668", "login": "xqc", "display_name": "xQc", "live": false }], "missing": ["nobody_here"], "unchecked": [] }
```

#### `GET /api/search`

- **Permission:** `drops:read`
- **Query:** `SearchQueryType`: `query`; one letter suggests nothing
- **Answers:** `200` `SearchResponseType`: matching categories and channels
- **Errors:** none of its own

```json
{ "categories": [{ "id": "13", "name": "Rust", "slug": "rust" }], "channels": [{ "login": "xqc", "display_name": "xQc", "live": true }] }
```

#### `GET /api/follows`

- **Permission:** `drops:read`
- **Query:** `FollowsQueryType`: `account_id`
- **Answers:** `200` `FollowsResponseType`: the channels the account follows, at most 1,000
- **Errors:** `404 UNKNOWN_ACCOUNT`

```json
{ "channels": [{ "id": "668", "login": "xqc", "display_name": "xQc", "live": false }] }
```

### Journal, statistics and logs

#### `GET /api/history`

- **Permission:** `logs:read`
- **Query:** `HistoryQueryType`: `account_ids`, `category` (`EventCategory`), `kinds`
  (`EventKind`s), `before_id` (the page before this id), `limit` (1 to 500, 100 by default)
- **Answers:** `200` `HistoryResponseType`: the journal, newest first, and the next page's
  `next_before_id` while there is one
- **Errors:** none of its own

```json
{ "events": [{ "id": 4211, "at": "2026-12-12T10:00:00Z", "account_id": "12345678", "account_login": "someone", "kind": "POINTS_EARNED", "category": "POINTS", "title": "+50 points", "context": { "channel": "xqc" } }], "next_before_id": 4211 }
```

#### `GET /api/history/predictions`

- **Permission:** `logs:read`
- **Query:** `HistoryPredictionsQueryType`: `account_ids`, `before_at` and `before_row` (the page
  after the one whose `next` gave them, always both), `limit` (1 to 500, 100 by default)
- **Answers:** `200` `HistoryPredictionsResponseType`: the predictions recorded without a bet from
  the account, newest first by their end, or by the close of their vote while their result is not
  known (`awaiting`), with each side's channel points and bettors, the winner,
  and why no bet was placed (`skip`) when the miner had to decide, with that reason's numbers when
  it has any (`balance`, `count` of bettors, `required`); then `next` while there is another page.
  Only accounts with “Prediction history” on have any, for every channel but those whose
  `record_predictions` is off. The “no bet” event of the same prediction
  names it (`context.prediction_id` in `GET /api/history`)
- **Errors:** `400` `INVALID_REQUEST` when `before_at` comes without `before_row`, or the reverse

```json
{ "predictions": [{ "id": "4f1c", "row": 812, "account_id": "123456789", "account_login": "someone", "channel": "xqc", "title": "Will they win?", "created_at": "2026-12-12T09:54:00Z", "ended_at": "2026-12-12T10:00:00Z", "canceled": false, "awaiting": false, "skip": "PREDICTIONS_OFF", "outcomes": [{ "title": "Yes", "points": 42300, "users": 210, "winner": true }, { "title": "No", "points": 14100, "users": 96, "winner": false }] }], "next": { "before_at": "2026-12-12T10:00:00Z", "before_row": 812 } }
```

#### `GET /api/history/export`

- **Permission:** `logs:read`
- **Query:** `HistoryExportQueryType`: `account_ids`
- **Answers:** `200` `HistoryExportResponseType`: the journal as CSV (UTF-8 with a BOM, CRLF line
  ends), its count per mining type, and whether it stopped at 10,000 rows
- **Errors:** none of its own

```json
{ "csv": "\ufeffid,date,…\r\n4211,2026-12-12T10:00:00Z,…\r\n", "counts": [{ "category": "POINTS", "count": 1 }], "truncated": false }
```

#### `GET /api/bets`

- **Permission:** `logs:read`
- **Query:** `StrategyHistoryQueryType`: `account_id`, `real` (the bets with real channel points, or
  those with virtual ones: never both), `strategy_id`, `channel`, `since`, `shown` (`ALL`, `WON`,
  `LOST`, `REFUNDED`, or `UNBET` for the predictions let go), `before_at`, `before_strategy` and
  `before_prediction` (the `at`, `strategy_id` and `prediction_id` of the last bet of the page before,
  always all three), `limit` (1 to 500, 100 by default)
- **Answers:** `200` `StrategyHistoryResponseType`: the bets, newest first, the `totals` of the whole
  choice whatever `shown` says, its `skips` (how many predictions each strategy let go for each
  reason, the most frequent first), the `channels` bet on, and whether there are `more`. A bet paid back
  is in `refunded` alone, never in `won`, `lost`, `staked` nor `net`. `state` is `OPEN`, `WON`, `LOST`,
  `REFUNDED`, `UNKNOWN` (its result never came) or `UNBET`, with `no_bet` saying why. `settings_version` says which
  of its strategy's settings decided it: the JSON of `GET /api/bets/export` holds them
- **Errors:** `400` `INVALID_REQUEST` when only some of the three `before_…` are given

```json
{ "bets": [{ "strategy_id": "5f0c", "prediction_id": "4f1c", "channel": "someone", "at": "2026-12-12T10:00:00Z", "title": "Will they win?", "pick": "Yes", "odds": 1.62, "stake": 500, "state": "WON", "net": 310, "settings_version": 1 }], "totals": { "bets": 1, "won": 1, "lost": 0, "refunded": 0, "unbet": 0, "staked": 500, "net": 310 }, "skips": [], "channels": ["someone"], "more": false }
```

#### `GET /api/bets/export`

- **Permission:** `points:read`
- **Query:** `BetsExportQueryType`: `format` (`CSV` or `JSON`), then the choices of `GET /api/bets`
- **Answers:** `200` `BetsExportResponseType`: the file's `content`, how many `bets` it holds, and
  whether it stopped at its limit (`truncated`). The CSV starts with a byte order mark. The JSON is
  `{ "strategies": […], "bets": […] }`. Each strategy has its `strategy_id`, its name (`strategy`), its
  `starting_balance` (virtual ones only), its `skips` by reason, whatever `shown` says, and its
  `settings` by `version`: `since` is when that version first decided, to bet or not. A bet names its
  version in `settings_version`. A bet of before 1.4.0 has no `settings_version`
- **Errors:** `404 UNKNOWN_ACCOUNT`

```json
{ "content": "\ufeffDate,Account,Channel,Strategy,Strategy ID,…\r\n", "bets": 1, "truncated": false }
```

#### `GET /api/predictions/export`

- **Permission:** `points:read`
- **Query:** `PredictionExportQueryType`: `account_ids`, `channels`, `since`, `until`, `format`
  (`CSV` or `JSON`)
- **Answers:** `200` `PredictionExportResponseType`: the prediction history of the accounts
  whose `prediction_history` is on, one CSV row per side (or a JSON array), its count, and
  whether it stopped at 10,000 predictions
- **Errors:** none of its own

With `prediction_details` on, each prediction of the JSON holds `details`: `category`, `planned_at`,
`decided_at`, `closes_at`, `settings` (the `PredictionSettingsType` it was decided with), `checks`
(`check`: `BALANCE`, `BETTORS`, `FILTER` or `ODDS_AFTER_BET`, with `value`, `wanted` and `passed`),
`balance_before`, `balance_after` and `snapshots` (`at`, and for each outcome its `points`, `users`,
`largest_bet` and `odds`). The CSV then has seven more columns: Category, Planned bet time, Decision
time, Planned closing, Balance before, Balance after, Largest bet.

```json
{ "content": "\ufeffPrediction ID,Account,…\r\n", "predictions": 1, "truncated": false }
```

#### `GET /api/history/stats`

- **Permission:** `points:read`
- **Query:** `HistoryStatsQueryType`: `since`, `until` (RFC 3339, at most 400 days apart),
  `day_boundaries` (the viewer's midnights in that span), `account_ids`
- **Answers:** `200` `HistoryStatsResponseType`: the statistics page's tiles and charts
- **Errors:** `400 INVALID_REQUEST` for a span past 400 days or unordered boundaries

```json
{ "points_by_day": [{ "day_start": "2026-12-12T00:00:00Z", "reason": "WATCH", "points": 1200, "channels": [], "channel_count": 3 }], "drops_by_category": [], "top_streamers_by_points": [], "points_total": 1200, "drops_claimed_total": 0, "minutes_watched_total": 240 }
```

#### `GET /api/history/curve`

- **Permission:** `points:read`
- **Query:** `HistoryCurveQueryType`: `account_id`, `channel`, `since`, `until`
- **Answers:** `200` `HistoryCurveResponseType`: the channel's points events in that span, for its
  balance curve
- **Errors:** none of its own

```json
{ "events": [], "since": "2026-12-01T00:00:00Z", "until": "2026-12-12T00:00:00Z" }
```

#### `GET /api/logs`

- **Permission:** `logs:read`
- **Query:** `LogsQueryType`: `account_ids`, `levels` (`LogLevel`s), `before_id`, `limit`
  (1 to 100)
- **Answers:** `200` `LogsResponseType`: the technical log lines kept in memory, newest first
- **Errors:** none of its own

```json
{ "lines": [{ "id": 981, "at": "2026-12-12T10:00:00Z", "level": "INFO", "target": "miner_core::miner", "account": "someone", "text": "watching xqc" }], "next_before_id": 981 }
```

#### `GET /api/logs/files`

- **Permission:** app only
- **Takes:** nothing
- **Answers:** `200` `LogFilesResponseType`: the log files on the machine the server runs on,
  newest first
- **Errors:** none of its own

```json
{ "files": [{ "name": "kick-miner.2026-12-12.log", "size": 48213, "modified": "2026-12-12T10:00:00Z" }] }
```

#### `GET /api/logs/file`

- **Permission:** app only
- **Query:** `LogFileQueryType`: `name`, one the list holds
- **Answers:** `200`, the file itself as a download (`text/plain`)
- **Errors:** `404 NOT_FOUND` for a name the list does not hold

```text
2026-12-12T10:00:00Z  INFO miner_core::miner: watching xqc
```

#### `GET /api/requests`

- **Permission:** `logs:read`
- **Query:** `RequestsQueryType`: `account_ids`, `kinds` (`RequestKind`s), `errors_only`,
  `before_live_id`, `before_stored_id`, `limit` (1 to 500)
- **Answers:** `200` `RequestsResponseType`: the requests the app sent, newest first, those of this
  run and those stored before it
- **Errors:** none of its own

```json
{ "requests": [{ "id": 77, "source": "LIVE", "at": "2026-12-12T10:00:00Z", "kind": "API", "method": "GET", "target": "kick.com/api/search", "outcome": "OK", "status": 200, "duration_ms": 120 }], "next_live_id": 77 }
```

### Settings helpers

#### `POST /api/updates/check`

- **Permission:** `settings:read`
- **Takes:** nothing
- **Answers:** `200` `UpdateCheckResponseType`: the newer version and its notes, `available` absent
  when there is none
- **Errors:** none of its own

```json
{ "check": { "available": { "version": "2.0.1", "notes": [{ "version": "2.0.1", "…": "…" }] } } }
```

#### `POST /api/notifications/preview`

- **Permission:** `settings:read`
- **Body:** `NotificationPreviewRequestType`: the `format` to show (not saved), the `language`,
  `identity` (messages under each account's name), `samples` to fill them with
- **Answers:** `200` `NotificationPreviewResponseType`: every notification as Discord, Telegram
  and ntfy would show it, and what is wrong with each event's own line
- **Errors:** none of its own

```json
{ "previews": [{ "event": "drop_claimed", "variables": ["account", "reward"], "default_template": "🎁 **%account%** got [%reward%](%link%)", "previews": [{ "username": "Kick Miner", "app_name": "Kick Miner", "discord": { "…": "…" }, "telegram": { "text": "…" } }] }] }
```

#### `POST /api/notifications/test`

- **Permission:** `admin`
- **Body:** `NotificationTestRequestType`: the target to try, as the settings page holds it
  (`DISCORD`, `TELEGRAM`, `NTFY` or `WEBHOOK` with its fields), saved or not
- **Answers:** `200` `NotificationTestType`: the target, with the `problem` it met
- **Errors:** `422 WEBHOOK_LOCAL_ADDRESS` (see [Permissions](#permissions))

```json
{ "target": "DISCORD" }
```

#### `POST /api/notifications/summary/preview`

- **Permission:** app only
- **Body:** `SummaryPreviewRequestType`: the `format` and the `style` to show (not saved), the
  `language`, the `time_zone` its date is read in (an IANA zone), `per_account`, `virtual_bets` and
  `virtual_picks`, as in `SummarySettingsType`. With `per_account`, the first account with something
  to tell is shown
- **Answers:** `200` `NotificationPreviewType`: the day's summary as Discord and Telegram would show
  it, of the last 24 hours, or of a made-up day when nothing happened in them. Its picture is a
  `data:` address
- **Errors:** `400 INVALID_REQUEST` for an unknown zone

```json
{ "username": "Kick Miner", "app_name": "Kick Miner", "discord": { "title": "Summary of the day", "image": { "url": "data:image/png;base64,…" }, "…": "…" }, "telegram": { "photo": "data:image/png;base64,…", "text": "…" } }
```

#### `POST /api/notifications/summary/test`

- **Permission:** `admin`
- **Body:** `SummaryTestRequestType`: the `summary` to send, as above, and the `target` to try, as
  `POST /api/notifications/test` takes it
- **Answers:** `200` `NotificationTestType`: the target, with the `problem` it met
- **Errors:** as `POST /api/notifications/test`

```json
{ "target": "TELEGRAM" }
```

#### `POST /api/proxy/test`

- **Permission:** `admin`
- **Body:** `ProxyTestRequestType`: `url`, `target` (`KICK` for a Kick proxy, `ACCOUNT` for
  the kick-alerts.com one)
- **Answers:** `200` `ProxyTestResponseType`: the time a request through it took
- **Errors:** `422 INVALID_PROXY`; `424` when the proxy does not reach the target

```json
{ "latency_ms": 180 }
```

#### `POST /api/site-account/sign-in`

- **Permission:** `settings:write`
- **Takes:** nothing
- **Answers:** `200` `AccountSignInResponseType`: a device code to approve on kick-alerts.com,
  followed in the snapshot's `site_account`; `CANCEL_ACCOUNT_SIGN_IN` drops it
- **Errors:** none of its own

```json
{ "sign_in": { "status": "WAITING", "user_code": "BCDF-GHJK", "verification_uri": "https://kick-alerts.com/activate", "expires_at": "2026-12-12T10:10:00Z" } }
```

#### `GET /api/view-state`

- **Permission:** `settings:read`
- **Takes:** nothing
- **Answers:** `200` `ViewStateType`: how each page of the dashboard was left, once for the whole
  app, whichever browser or computer left it. `views` names each page (`CATALOGUE`,
  `ACCOUNT_DROPS`…) or a page for one account (`ACCOUNT_DROPS/<account id>`), each with the
  address parameters it showed (its tabs, view, sort and filters, as in its own address) and, for a
  settings page, its last `section`. The search text is never kept
- **Errors:** none of its own

```json
{ "views": { "CATALOGUE": { "view": ["cards"], "status": ["upcoming"] }, "ACCOUNT_DROPS/12345": { "claimed-sort": ["category"] }, "SETTINGS": { "section": ["notifications"] } } }
```

#### `POST /api/view-state/update`

- **Permission:** `settings:write`
- **Body:** `ViewStateUpdateType`: `views`, each page named replaced whole by its new parameters,
  `null` or `{}` to forget it; the pages not named stay as they are
- **Answers:** `204` once kept
- **Errors:** `400 INVALID_REQUEST` for a page or parameter name empty or over 96 characters, a
  value over 160, more than 24 parameters on a page, 128 values on a parameter or 512 pages in all

```json
{ "views": { "CATALOGUE": { "view": ["timeline"] }, "STATS": null } }
```

### Commands (`POST /api/command`)

The body is one command: `{ "command": "<NAME>", …its fields }`, every field
required unless marked optional (an unknown or missing field is refused with
`INVALID_REQUEST`). Answers `204` once done. The type is `CommandType` in
the bindings.

| Command | Fields | Permission | Does |
|---|---|---|---|
| `CANCEL_IMPORT_TOKENS` | — | `accounts:write` | Stop a token import still checking its lines |
| `DISMISS_IMPORT_TOKENS` | — | `accounts:write` | Clear the token import from the snapshot, running or done |
| `REMOVE_ACCOUNT` | `account_id` | `accounts:delete` | Remove an account and its stored Kick session. Unlike Twitch, there is no `revoke_token`: Kick revokes only the OAuth tokens it issues to registered apps (`id.kick.com/oauth/revoke`), never the kick.com web session the miner holds, so nothing can be revoked on Kick's side (sign out on kick.com to end it there) |
| `SET_ACCOUNT_SETTINGS` | `account_id`, `settings` (`AccountSettingsType`, below) | `accounts:write`; changing `proxy`: `admin` | Replace an account's settings, every field given: `422 OWN_CHANNEL` when `channel_points.streamers` adds the account's own channel |
| `SET_ACCOUNT_NICKNAME` | `account_id`, `nickname` (30 characters at most; empty or `null`: none) | `accounts:write` | The name the app and its notifications give an account instead of its Kick one. The snapshot, the journal's events and the webhooks keep Kick's name (`display_name`, `account_name`) and give the nickname beside it (`nickname`, `account_nickname`), absent when there is none |
| `SET_ACCOUNT_AVATAR` | `account_id`, `seed` (32 lowercase hexadecimal characters, drawn at random by the app; `null`: none) | `accounts:write` | The picture the app and its notifications show for an account instead of its Kick one, drawn from that seed. The snapshot, the journal's events and the webhooks keep Kick's picture (`avatar_url`, `account_avatar`) and give the chosen one beside it (`chosen_avatar`, `account_chosen_avatar`): its `seed` and its `image`, an SVG in a `data:` address. Absent when there is none |
| `REORDER_ACCOUNTS` | `account_ids` (every account id, in the new order) | `accounts:write` | Reorder the accounts |
| `SET_GLOBAL_SETTINGS` | `settings` (`GlobalSettingsType`, below) | `settings:write`; some fields `admin` (below) | Replace the global settings, every field given |
| `REFRESH_ACCOUNT` | `account_id` | `accounts:write` | Read the account again now, as at start: its name and picture, its inventory while it farms Drops, and its channels |
| `REFRESH_INVENTORY` | `account_id` | `accounts:write` | Read the account's inventory now and answer once read: `429 ACTION_RATE_LIMITED` until the account's `next_inventory_refresh_at`, a minute after the last read |
| `SYNC_FOLLOWS` | `account_id` | `accounts:write` | Read the followed channels now for `channel_points.follow_sync`, and answer once read: what came of it is the account's `follow_sync` in the snapshot. `429 ACTION_RATE_LIMITED` within 10 seconds of the last read |
| `CLAIM_DROP` | `account_id`, `drop_instance_id` | `drops:write` | Claim a finished Drop |
| `SET_PASSPHRASE` | `current`, `next` (string or `null`) | — | `501 NOT_SUPPORTED`: the desktop window's own |
| `UNLOCK` | `passphrase` | `admin` | Unlock the desktop app with its password; allowed while locked |
| `LOCK` | — | — | `501 NOT_SUPPORTED`: the desktop window's own |
| `DISMISS_STAR_PROMPT` | — | `accounts:write` | Hide the “star the project” prompt |
| `DISMISS_WHATS_NEW` | — | `accounts:write` | Hide the “what's new” notice of this version |
| `DISMISS_WELCOME` | — | `accounts:write` | Hide the welcome screen |
| `PAUSE_ACCOUNT` | `account_id`, `until` (optional RFC 3339 time) | `accounts:write` | Pause the account until that time; without `until`, end its timed pause |
| `PAUSE_ALL_ACCOUNTS` | `until` (optional RFC 3339 time) | `accounts:write` | The same for every account |
| `SET_ACCOUNT_MINING_ENABLED` | `account_id`, `enabled` (boolean) | `accounts:write` | Turn the account's farming on or off, nothing else of its settings |
| `DISMISS_NOTICE` | `account_id`, `notice` (`NoticeKey`) | `accounts:write` | Close one of the dashboard's tips for that account for good: it joins its `dismissed_notices` |
| `RESUME_BETTING` | `account_id`, `login` | `points:write` | Bet again on a channel its loss limit stopped: what it lost counts from 0 |
| `CHANGE_CHANNEL` | `account_id`, `channel_id` | `accounts:write` | Leave a channel being watched for `limits.channel_break_minutes` (30): another one takes its place. Answers `409 NO_OTHER_CHANNEL` when none can (`slots[].replaceable` is `false`). Asked again for a channel already left, it changes nothing |
| `RESTART_VIRTUAL_STRATEGY` | `account_id`, `strategy_id` | `accounts:write` | Bring a strategy back to its starting balance on every channel and forget its virtual bets; the real ones stay |
| `CANCEL_ACCOUNT_SIGN_IN` | — | `settings:write` | Cancel the pending kick-alerts.com sign-in |
| `SIGN_OUT_ACCOUNT` | — | `settings:write` | Sign out of kick-alerts.com, revoking the sign-in there too |
| `SET_MINER_NAME` | `name` (`string` or `null`) | `settings:write` | This installation's name on kick-alerts.com: 1 to 40 characters once trimmed, no control character; `null` or blank goes back to the default kick-alerts.com gives it. Sent with the next live status |

### The local API itself (app only)

Only the desktop app's window and the dashboard's own sign-in switch the
local API, and list, create, change, test or revoke its tokens and webhooks:
a token gets `403 APP_ONLY` on every route below, whatever it holds, `admin`
included, so a stolen token can neither mint itself a successor, revoke
yours, nor send the events to an address of its own. The one exception: a
token may revoke itself (`POST /api/local-api/tokens/revoke-self`).

#### `POST /api/local-api/switch`

- **Permission:** app only
- **Body:** `LocalApiSwitchRequestType`: `{ "enabled": false }`
- **Answers:** `204` once saved in the global settings' `local_api.enabled`. Off, every token is
  refused at once as an unknown route would be, `404 NOT_FOUND` on every route `GET /api/auth`
  included, and its open streams end; the dashboard's own sign-in keeps working, but for
  `GET /api/local-api/events`, gone for every caller. The tokens themselves stay, and work again
  once it is back on
- **Errors:** `501 NOT_SUPPORTED` on the desktop app, whose window opens and closes its own port
  instead

#### `GET /api/local-api/tokens`

- **Permission:** app only
- **Takes:** nothing
- **Answers:** `200` `LocalApiTokensResponseType`: every token, never its secret
- **Errors:** none of its own

```json
{ "tokens": [{ "id": "b7e2c4f09a13d685", "name": "home automation", "permissions": ["ACCOUNTS_READ", "DROPS_READ", "POINTS_READ", "SETTINGS_READ", "LOGS_READ"], "preset": "READ_ONLY", "allowlist": [], "created_at": "2026-12-01T09:00:00Z", "last_used_at": "2026-12-12T10:00:00Z" }] }
```

#### `POST /api/local-api/tokens`

- **Permission:** app only
- **Body:** `CreateLocalApiTokenRequestType`: `name`, a `preset` or at least one entry in
  `permissions`, `allowlist` (addresses or CIDR ranges, empty for any), `expiry` (`NEVER`,
  `THIRTY_DAYS`, `NINETY_DAYS` or `ONE_YEAR`)
- **Answers:** `201` `CreateLocalApiTokenResponseType`: the token and its secret, shown this once
- **Errors:** none of its own

```json
{ "secret": "mkt_3f9a…", "token": { "id": "b7e2c4f09a13d685", "name": "home automation", "permissions": ["ACCOUNTS_READ"], "preset": "READ_ONLY", "allowlist": [], "created_at": "2026-12-12T10:00:00Z" } }
```

#### `POST /api/local-api/tokens/revoke`

- **Permission:** app only
- **Body:** `LocalApiTokenIdRequestType`: `{ "id": "…" }`
- **Answers:** `204`; the token's open streams end at once
- **Errors:** `400 INVALID_REQUEST` for an unknown id

#### `POST /api/local-api/tokens/revoke-self`

- **Permission:** the token itself, whatever its permissions
- **Takes:** nothing
- **Answers:** `200` `RevokedLocalApiTokenResponseType`: the token revoked, as the list shows it;
  its open streams end, and its next call gets `401 UNAUTHORIZED`
- **Errors:** `400 INVALID_REQUEST` for the dashboard's own sign-in, which has no token

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/local-api/tokens/revoke-self
```

```json
{ "revoked": { "id": "b7e2c4f09a13d685", "name": "home automation", "permissions": ["ACCOUNTS_READ", "DROPS_READ", "POINTS_READ", "SETTINGS_READ", "LOGS_READ"], "preset": "READ_ONLY", "allowlist": [], "created_at": "2026-12-01T09:00:00Z", "last_used_at": "2026-12-12T10:00:00Z" } }
```

#### `GET /api/local-api/webhooks`

- **Permission:** app only
- **Takes:** nothing
- **Answers:** `200` `WebhooksResponseType`: every webhook, never its secret
- **Errors:** none of its own

```json
{ "webhooks": [{ "id": "c41d9e02b7a6f358", "url": "https://example.com/hooks/miner", "events": ["DROP_CLAIMED"], "enabled": true, "allow_private": false, "created_at": "2026-12-12T10:00:00Z" }] }
```

#### `POST /api/local-api/webhooks`

- **Permission:** app only
- **Body:** `CreateWebhookRequestType`: `url`, `events` (empty for every event, otherwise event
  names such as `DROP_CLAIMED`; an unknown name is refused), `allow_private`
- **Answers:** `201` `CreateWebhookResponseType`: the webhook and its `whsec_…` signing secret,
  shown this once
- **Errors:** `400 INVALID_REQUEST` for an address or an event name it refuses

```json
{ "secret": "whsec_Zm9v…", "webhook": { "id": "c41d9e02b7a6f358", "url": "https://example.com/hooks/miner", "events": ["DROP_CLAIMED"], "enabled": true, "allow_private": false, "created_at": "2026-12-12T10:00:00Z" } }
```

#### `POST /api/local-api/webhooks/update`

- **Permission:** app only
- **Body:** `UpdateWebhookRequestType`: `id`, then any of `url`, `events`, `enabled`
- **Answers:** `204`; its retries stop and what it still had queued is dropped
- **Errors:** `400 INVALID_REQUEST` for an unknown id

#### `POST /api/local-api/webhooks/delete`

- **Permission:** app only
- **Body:** `WebhookIdRequestType`: `{ "id": "…" }`
- **Answers:** `204`
- **Errors:** `400 INVALID_REQUEST` for an unknown id

#### `POST /api/local-api/webhooks/regenerate-secret`

- **Permission:** app only
- **Body:** `WebhookIdRequestType`: `{ "id": "…" }`
- **Answers:** `200` `RegenerateWebhookSecretResponseType`: a fresh secret, shown this once; the
  old one stops matching at once
- **Errors:** `400 INVALID_REQUEST` for an unknown id

```json
{ "secret": "whsec_YmFy…" }
```

#### `POST /api/local-api/webhooks/test`

- **Permission:** app only
- **Body:** `WebhookIdRequestType`: `{ "id": "…" }`
- **Answers:** `200` `WebhookDeliveryType`: a `TEST` event sent now, once and without retrying,
  and how it went
- **Errors:** `400 INVALID_REQUEST` for an unknown id

```json
{ "at": "2026-12-12T10:00:00Z", "event": "TEST", "outcome": "DELIVERED", "attempts": 1 }
```

#### `GET /api/local-api/webhooks/deliveries`

- **Permission:** app only
- **Query:** `WebhookIdRequestType`: `id`
- **Answers:** `200` `WebhookDeliveriesResponseType`: the last 20 deliveries of that webhook since
  the app started, newest first
- **Errors:** none of its own

```json
{ "deliveries": [{ "at": "2026-12-12T10:00:00Z", "event": "DROP_CLAIMED", "outcome": "FAILED", "attempts": 6, "detail": "HTTP 500" }] }
```

#### What a webhook receives

Outgoing events, one HTTP `POST` per delivery, signed per [Standard
Webhooks](https://www.standardwebhooks.com) (`webhook-id`,
`webhook-timestamp`, `webhook-signature` headers; the secret is a
`whsec_…` value, shown once). Retried with exponential backoff (6 attempts,
5 s to 5 min) on a timeout, a connection failure or a 5xx/429/408 answer; a
4xx answer is not retried. Never sent to a private, loopback or
link-local address unless `allow_private` is set. Secrets are sealed in the
vault like the Kick sessions: while the app password locks the app, no
webhook is sent. The address itself is sealed with the settings key, like
the notification targets: a copied database does not reveal it.

Each webhook gets its events in order, one delivery at a time, apart from
the others: a receiver that is down holds back neither another webhook nor
the app. Up to 64 events wait for it while it retries; past that, a new
event is dropped and shows in its deliveries as failed. Changing, disabling,
deleting a webhook or regenerating its secret, and locking the app, stop its
retries at once and drop what it still had queued (shown as cancelled).

A delivery's payload is `{ "type": "<EVENT_KIND>", "timestamp": "...", "data": { …the event… } }`.

`PREDICTION_RESULT` tells how a bet ended in `context.bet_result` (`WIN`,
`LOSE`, `REFUND`). Without it, no result ever came for a bet on a channel
with a loss limit: its stake (`context.staked`) counts as lost.

### The farm order (snapshot)

Each account of the snapshot carries its farm order as the dashboard shows
it, built from its `farm` settings (below):

- `queue`: the campaigns farmed, in order (`QueueItemType`). `reason` is
  `ORDERED` for a campaign placed by hand, else the `FarmRowKind` of the row
  that took it. `rescued`, present and `true` only on a campaign that would be
  missed by waiting its turn (`farm.rescue_ending`), says it goes first for that;
  `blocked` is then `RESCUE_FIRST` on the ones it passes. `followed_channel`,
  present and `true` only on the campaign farmed, says its channel was taken for
  being one the account follows (`drops.followed_first`). `blocked` says why a
  queued campaign is not watched now (`QueueBlock`): among them `NO_LIVE_CHANNEL`,
  and `EXCLUDED_CHANNELS` when its only live channels are excluded.
- `slots[].purpose`: why the channel is watched. For XP alone (`IDLE`), its `reason` is `LISTED`,
  `FOLLOWED` or `MOST_VIEWED`.
- `slots[].replaceable`: `CHANGE_CHANNEL` can leave this channel, its place would
  not stay empty: another one takes it, for a Drop or for channel points.
- `left_out`: every other campaign the account could see, in the same order. `position` is
  where it would go in `queue`: the index of the campaign it would come before, the length of
  `queue` for one after them all. Each has its `reason`
  (`LeftOutReason`): among them `NOT_PINNED` (its row takes only the pinned
  campaigns, below), `NOT_LINKED` (only the turned-off `UNLINKED` row
  would take it), `ROW_OFF` (no enabled row takes it), `MASTER_OFF` (Drops turned
  off), `IGNORED` and `FILTERED`. `row` names the row that keeps out a `NOT_PINNED`,
  `NOT_LINKED` or `ROW_OFF` one (`FarmRowKind`). An excluded one names the list and the side
  that left it out in `excluded_by` (`ExcludedByType`: `list` = `IGNORED`,
  `CATEGORY`, `WORD` or `CHANNEL`, when every channel the campaign allows is
  excluded; `side` = `DROPS` or `CHANNEL_POINTS`). A campaign
  whose publisher account is not linked, and not placed by hand, is
  `NOT_LINKED` while the `UNLINKED` row is off, and `NOT_PINNED` while that
  row takes only the pinned campaigns and it is not pinned, whatever other
  row would take it. A linked one not pinned is `NOT_PINNED` while the
  `LINKED` row takes only the pinned ones, even placed by hand, unless the
  `PRIORITY_CATEGORIES` row takes it.
- `streamers[].paused`: a live channel left unwatched for now: `DROPS_SESSION`
  while a campaign is farmed (Kick credits a Drop only on a channel watched
  alone), `EXCLUDED` when an exclusion's channel points side covers its
  stream, named in `streamers[].paused_by` (`ExcludedByType`): its category
  (`CATEGORY`), a whole word of its live title (`WORD`, the title is
  `channel.title`), a campaign it streams ignored there (`IGNORED`) or the
  channel itself, live or not (`CHANNEL`), and
  `OWN_CHANNEL` when it is the account's own channel, where Kick credits
  neither channel points nor Drops; `POINTS_OFF` when the channel has no
  channel points. The channel keeps its place and comes back once its stream
  or its channel points change. The `INFO`
  journal line telling it carries the same `context.points_pause` and
  `context.excluded_by`, with `context.category` or `context.word` for the
  category or word matched.

### Journal exports (dashboard)

The Journal's “Export” menu saves what the list shows, its filters applied, as CSV or JSON,
built by the dashboard itself (no route of its own). Both formats hold the same fields in the same
order, with English names; dates are ISO 8601 in UTC, codes are the API's own enums, and a field the
dashboard does not know is empty in the CSV and `null` in the JSON. The CSV opens as-is in a
spreadsheet: UTF-8 with a BOM, CRLF line ends, and a value starting with `=`, `+`, `-`, `@`, a tab
or a carriage return behind a `'`, so a spreadsheet never runs it as a formula.

The events view, one row per event:

| Field | Value |
|---|---|
| `id` | The event's own id in the journal (`id` in `GET /api/history`), or the prediction's id for a line of “Every prediction” |
| `date` | When it happened |
| `accountId`, `accountLogin`, `accountDisplayName` | The account |
| `type` | Its mining type, `DROPS`, `POINTS`, `LEVEL`, `OTHER` (`EventCategory`) |
| `event` | Its kind, the `EventKind` code (`POINTS_EARNED`, `DROP_CLAIMED`, `CHAT_MENTION`, …) |
| `eventText` | The sentence the Journal shows, in the dashboard's language |
| `channelId`, `channelLogin`, `channelDisplayName` | The channel (`channelLogin` is the channel's slug on Kick) |
| `categoryId`, `categorySlug`, `categoryName` | The channel's category or the campaign's |
| `accountNickname` | The account's nickname in the app, when it has one |
| `count`, `until` | How many alike the row stands for (warnings and errors an account repeats one after the other are one row), and when the last one was; `1` and empty for one alone |

The technical logs view, one row per log line or request, those an account repeats one after the other as one:

| Field | Value |
|---|---|
| `date` | When it happened (a grouped line or request: its first one) |
| `accountId`, `accountLogin` | The account, when the line has one |
| `level` | The `LogLevel` code: `ERROR`, `WARN`, `INFO` (a request: `ERROR` when it failed, otherwise `INFO`) |
| `source` | `LOG` for a log line, otherwise the request's `RequestKind` code |
| `sourceLabel` | That source as the filter names it, in the dashboard's language |
| `line` | The line as the list shows it |
| `count`, `until` | How many alike the row stands for, and when the last one was; `1` and empty for one alone |
| `raw` | JSON only: the log line or the request as `GET /api/logs` and `GET /api/requests` give it |

## Settings

`SET_GLOBAL_SETTINGS` and `SET_ACCOUNT_SETTINGS` take the whole object, as
the snapshot shows it (`snapshot.settings`, `snapshot.accounts[].settings`):
read it, change what you need, send it all back. Every field is required and
an unknown one is refused (`INVALID_REQUEST`), so a misspelt key never resets
a setting silently; a value out of the dashboard's own bounds is refused the
same way. Every field the dashboard's settings pages edit is here. The types
are the bindings' own (`number` is an integer).

### Global settings (`SET_GLOBAL_SETTINGS`)

The permission is `settings:write` unless the row says otherwise. A field
marked “desktop window” is kept as stored whatever this API sends: only the
desktop app's own window changes it, and the server has no window. `admin`
is needed to change a proxy or a notification target, and to turn the
auto-lock off or lengthen it (shortening it or turning it on needs only
`settings:write`).

#### `GlobalSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `language` | `string` | `settings:write` | The interface language: a language code, or `AUTO` for the browser's |
| `default_proxy` | `string` | `admin` | The proxy every account's Kick traffic goes through unless it has its own (`http://`, `https://`, `socks5://`, empty for none) |
| `account_proxy` | `string` | `admin` | The proxy for every request to kick-alerts.com; while it is set but cannot be read or used, nothing goes to the site rather than going direct |
| `notifications` | `NotificationSettingsType` | (below) | Discord, Telegram, ntfy, webhook and system notifications |
| `close_action` | `CloseAction` | desktop window | What closing the window does |
| `start_minimized` | `boolean` | desktop window | Start hidden in the tray |
| `keep_awake` | `KeepAwakeSettingsType` | desktop window | Keep the computer awake while an account farms |
| `interface_scale` | `number` | desktop window | The window's interface size, in percent: `80`, `90`, `100`, `110`, `125` or `150` |
| `update_interval` | `UpdateInterval` | `settings:write` | How often the app looks for a new version, on the desktop and on a server alike |
| `auto_lock` | `AutoLock` | `settings:write` to shorten or turn on, `admin` to lengthen or turn off | The idle time after which a dashboard session signed in with the password ends. A header or token sign-in has no idle limit, and the desktop app never locks by itself: its app password locks it at start and from the window's own lock button |
| `time_zone` | `string` | `settings:write` | The zone times are shown in: an IANA zone, or `AUTO` for the viewer's |
| `date_format` | `DateFormat` | `settings:write` | How dates are written |
| `clock_format` | `ClockFormat` | `settings:write` | 24-hour or 12-hour clock |
| `history_retention` | `HistoryRetention` | `settings:write` | How long the journal and statistics are kept |
| `quiet_window` | `QuietWindowSettingsType` | `settings:write` | Hours when no notification is sent |
| `local_api` | `LocalApiSettingsType` | kept as stored | The local API's switch, and the desktop app's own port: changed only by `POST /api/local-api/switch` on a server and by the desktop window |

#### `KeepAwakeSettingsType`

| Field | Type | Meaning |
|---|---|---|
| `enabled` | `boolean` | The desktop app keeps the computer awake while an account farms; the screen can still turn off |
| `not_on_battery` | `boolean` | Not while the computer runs on its battery |

#### `LocalApiSettingsType`

| Field | Type | Meaning |
|---|---|---|
| `enabled` | `boolean` | The local API answers tokens; on by default. On the desktop app, its own port opens with the app |
| `port` | `number` | From `1024` to `65535`; `8091` by default (Twitch Miner's is `8090`) |
| `reach` | `LocalApiReach` | Who can connect: this computer only, or the local network too |

#### `NotificationSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `discord` | `DiscordSettingsType` | (below) | Messages to a Discord webhook |
| `telegram` | `TelegramSettingsType` | (below) | Messages from a Telegram bot |
| `ntfy` | `NtfySettingsType` | (below) | Phone notifications through ntfy |
| `webhook` | `WebhookSettingsType` | (below) | One JSON `POST` per notification to an address of yours |
| `system` | `boolean` | `settings:write` | The desktop app's system notifications |
| `system_update` | `boolean` | `settings:write` | A system notification for a new version, even with `system` off |
| `browser` | `boolean` | `settings:write` | The web dashboard's browser notifications: every open dashboard shows the chosen events, where its browser allows it |
| `events` | `NotificationEventsType` | `settings:write` | Which events notify |
| `language` | `string` | `settings:write` | The messages' language: a language code, or `AUTO` for `language` above |
| `format` | `NotificationFormatType` | `settings:write` | How Discord, Telegram and ntfy messages look |
| `drop_ready` | `DropReadyNotice` | `settings:write` | With `events.drop_ready` on: a message for each Drop ready to claim (`EACH`), or one per campaign once nothing is left to watch in it (`CAMPAIGN`) |
| `drop_milestones` | `DropMilestonesType` | `settings:write` | The Drop progress worth a message, with `events.drop_progress` on |
| `summary` | `SummarySettingsType` | `settings:write` | One message a day: what the notified accounts earned and what needs you |
| `muted_accounts` | `Array<string>` | `settings:write` | Ids of the accounts whose notifications are off |
| `site` | `SiteNotificationSettingsType` | (below) | The events sent to kick-alerts.com, which notifies your devices |

#### `SiteNotificationSettingsType`

One switch per event sent to kick-alerts.com while signed in (Kick Miner sends no badge nor prediction).

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `badge_obtained` | `boolean` | `settings:write` | A badge obtained |
| `campaign_finished` | `boolean` | `settings:write` | A campaign finished, every Drop claimed |
| `action_needed` | `boolean` | `settings:write` | An account that needs you: its session expired, a publisher account to link, a Drop to claim by hand |
| `points_gain` | `boolean` | `settings:write` | A big points gain: a prediction won, a points goal reached |
| `prediction_started` | `boolean` | `settings:write` | A prediction the account bet on |
| `prediction_ended` | `boolean` | `settings:write` | A prediction ended with the stake back |
| `prediction_won` | `boolean` | `settings:write` | A prediction won |
| `prediction_lost` | `boolean` | `settings:write` | A prediction lost |

#### `DiscordSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to Discord |
| `webhook_url` | `string` | `admin` | The Discord webhook address |
| `identity` | `boolean` | `settings:write` | Post under the name and picture of the account each message is about |

#### `TelegramSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to Telegram |
| `bot_token` | `string` | `admin` | The bot's token |
| `chat_id` | `string` | `admin` | The chat it writes to |

#### `NtfySettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to ntfy |
| `server` | `string` | `admin` | The server's address, without a path; empty for `https://ntfy.sh` |
| `topic` | `string` | `admin` | The topic the phone subscribes to: up to 64 letters, digits, `-` and `_` |
| `token` | `string` | `admin` | The access token, empty for none |
| `allow_local` | `boolean` | `settings:write` | On a server with `MINER_PUBLIC_URL`, allow an address on the local network |

#### `WebhookSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to the webhook |
| `url` | `string` | `admin` | Its address |
| `authorization` | `string` | `admin` | The `Authorization` header sent with each request, empty for none |
| `allow_local` | `boolean` | `settings:write` | On a server with `MINER_PUBLIC_URL`, allow an address on the local network |

#### `NotificationEventsType`

Each field turns one event's notification on (`true`) or off.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `drop_claimed` | `boolean` | `settings:write` | A Drop claimed |
| `drop_ready` | `boolean` | `settings:write` | A Drop ready to claim on an account with `drops.auto_claim` off, and its reminder 24 hours before the campaign ends (`drop_ready` of the notification settings) |
| `drop_progress` | `boolean` | `settings:write` | A Drop's progress reaching a milestone (`drop_milestones`) |
| `campaign_set_aside` | `boolean` | `settings:write` | A campaign set aside |
| `drop_unlinked` | `boolean` | `settings:write` | A Drop done that waits for its publisher account to be linked |
| `campaign_unlinked` | `boolean` | `settings:write` | A campaign of a priority category not farmed until its publisher account is linked |
| `prediction_placed` | `boolean` | `settings:write` | A prediction bet placed |
| `prediction_result` | `boolean` | `settings:write` | A prediction's result |
| `betting_stopped` | `boolean` | `settings:write` | A channel's loss limit reached: betting stops there |
| `chat_mention` | `boolean` | `settings:write` | The account's own chat mentioned, read anonymously from Kick's realtime socket |
| `stream_online` | `boolean` | `settings:write` | A watched channel going live |
| `stream_offline` | `boolean` | `settings:write` | A watched channel going offline |
| `session_expired` | `boolean` | `settings:write` | An account's Kick session ended |
| `errors` | `boolean` | `settings:write` | An error |
| `update_available` | `boolean` | `settings:write` | A new version |
| `level_up` | `boolean` | `settings:write` | An account reaching a new Kick level |
| `reward_claimed` | `boolean` | `settings:write` | A Daily Reward or event case opened |

#### `NotificationFormatType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `mode` | `NotificationMode` | `settings:write` | Full messages, compact ones, or your own lines (`templates`) |
| `show_image` | `boolean` | `settings:write` | Show the event's picture |
| `templates` | `{ [key in string]: string }` | `settings:write` | Your own line per event (keyed by the event's field name in `NotificationEventsType`), used in `CUSTOM` mode; `POST /api/notifications/preview` checks them |

#### `SummarySettingsType`

Sent once a day to every target that is on, never for a day with nothing to tell; a day the computer
missed is sent once it is back. A webhook gets its text and its numbers (`context`), under the kind
`DAILY_SUMMARY`; ntfy gets the text.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send it; off by default |
| `minutes` | `number` | `settings:write` | When, in minutes since midnight in `time_zone`; `1260` (21:00) by default |
| `time_zone` | `string` | `settings:write` | An IANA zone, never `AUTO`: the server cannot see the viewer's |
| `format` | `SummaryFormat` | `settings:write` | On Discord and Telegram, a picture (`PICTURE`) or the text (`TEXT`) |
| `style` | `SummaryStyle` | `settings:write` | The picture: like the app's cards (`APP`) or a short strip (`STRIP`) |
| `per_account` | `boolean` | `settings:write` | One summary for each account, at the same hour, instead of one for all of them; off by default. An account with nothing to tell sends none |
| `virtual_bets` | `boolean` | `settings:write` | The virtual bets of `virtual_picks`, in a block of their own; off by default |
| `virtual_picks` | `Array<SummaryPickType> \| null` | `settings:write` | The virtual strategies counted, each by its `account_id` and `strategy_id`; `null`, the default, counts them all, those to come included |

#### `SummaryPickType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `account_id` | `string` | `settings:write` | The account |
| `strategy_id` | `string` | `settings:write` | The id of one of its strategies, in `channel_points.strategies` |

#### `DropMilestonesType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `step` | `MilestoneStep` | `settings:write` | Every 5 %, every 25 %, or the `custom` list |
| `custom` | `Array<number>` | `settings:write` | The percentages that notify in `CUSTOM` step |

#### `QuietWindowSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Hold notifications back during the window |
| `start_minutes` | `number` | `settings:write` | Its start, in minutes since midnight in `time_zone` |
| `end_minutes` | `number` | `settings:write` | Its end, likewise (before the start: the window spans midnight) |
| `time_zone` | `string` | `settings:write` | An IANA zone, never `AUTO`: the server cannot see the viewer's |

### Account settings (`SET_ACCOUNT_SETTINGS`)

The permission is `accounts:write`; changing `proxy` needs `admin`.

What an account farms comes from two switches alone: `farm.masters.drops` and
`channel_points.enabled`. With both off, it farms no campaign and watches no
channel for its channel points, while it stays signed in and synced
(`watch_idle_for_xp` still watches a channel for XP while it is on). An
account has no `mode`: a settings object that still sends one is refused
(`INVALID_REQUEST`), and the `mode` of an older data folder became these
switches when it was opened (Drops only: channel points off; channel points
only: Drops off).

#### `AccountSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Farming on or off |
| `farm` | `FarmSettingsType` | `accounts:write` | Whether Drops are farmed (`masters`), what is farmed for them, in which order |
| `drops` | `DropsSettingsType` | `accounts:write` | Claiming and the channel of a Drop |
| `channel_points` | `ChannelPointsSettingsType` | `accounts:write` | Whether channel points are farmed (`enabled`), the channels watched for them |
| `exclusions` | `ExclusionsType` | `accounts:write` | What is never farmed, each entry for the sides it names |
| `slots_mode` | `SlotsMode` | `accounts:write` | Next to a farmed campaign, keep one channel-points channel (`ONE_POINTS_CHANNEL`), or farm a single channel at a time (`SINGLE_CHANNEL`), by `single_priority` |
| `single_priority` | `Array<SlotPurposeKind>` | `accounts:write` | Only read while `slots_mode` is `SINGLE_CHANNEL`: the two sides, in the order the single channel tries them (each tried only while its switch lets it farm: `farm.masters` for `DROP`, `channel_points.enabled` for `POINTS`) |
| `proxy` | `string` | `admin` | This account's own proxy, empty for `default_proxy` |
| `watch_idle_for_xp` | `boolean` | `accounts:write` | “Watch a channel for XP”, on by default: with no Drop and no channel points to farm, watch a live channel of the list, else one the account follows, else one of the most viewed, so the level and the Daily Reward keep progressing. Off, no channel is watched for XP alone; Drops and channel points keep their own switches |
| `auto_open_cases` | `boolean` | `accounts:write` | Open the Daily Reward and every eligible event case. While a recharge can still save a day streak, the Daily Reward waits three hours |
| `sync_account` | `boolean` | `accounts:write` | “Sync with Kick Alerts” (above), on by default for new accounts |
| `paused_until` | `string` | read only | The end of a timed pause (RFC 3339), absent when none: set by `PAUSE_ACCOUNT`, never by this command (leave it out) |
| `dismissed_notices` | `Array<NoticeKey>` | read only | The dashboard's tips closed for this account (`FREE_PLACES`, `PREDICTION_HISTORY`, `CAMPAIGN_LINK`, `PINNED_RULES`), absent when none: added by `DISMISS_NOTICE`, never by this command (leave it out) |

#### `FarmSettingsType`

One list decides what is farmed for Drops, and in which order. A campaign
placed by hand (`campaign_order`) comes first; every other one is taken by
the first enabled row of `rows` that takes it, rows in their order, then
sorted by `sort`. A campaign no enabled row takes is not farmed (the
snapshot's `left_out`, above, says why). The `UNLINKED` row is also a
filter: off, or on with `priority_only`, it keeps a campaign whose publisher account is not linked
out of every row, unless the campaign is pinned or in `campaign_order`, or, with
`priority_only`, of a priority category; with
`pinned_only`, it keeps out such a campaign not pinned, one in
`campaign_order` included. A campaign in `pinned_campaign_ids`
that no enabled row takes is farmed all the same, in the place of its own row,
unless an exclusion or its master keeps it out.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `masters` | `FarmMastersType` | `accounts:write` | Farm Drops: off, every campaign is left out whatever the rows say |
| `rows` | `Array<FarmRowType>` | `accounts:write` | Every `FarmRowKind` exactly once, in the order they take campaigns. A list sent without `BADGES` takes it last and off |
| `sort` | `FarmSort` | `accounts:write` | Within a row: ending soonest, or fewest minutes left |
| `campaign_order` | `Array<string>` | `accounts:write` | Campaign ids placed by hand, farmed first in this order |
| `pinned_campaign_ids` | `Array<string>` | `accounts:write` | The pinned campaigns, the only ones a row with `pinned_only` takes; each is farmed even while its own row is off, never against an exclusion |
| `priority_categories` | `Array<CategoryEntryType>` | `accounts:write` | The categories the `PRIORITY_CATEGORIES` row takes, the first one first |
| `skip_unfinishable` | `boolean` | `accounts:write` | Leave out a campaign that cannot finish before it ends |
| `rescue_ending` | `boolean` | `accounts:write` | A campaign that would end before its turn goes ahead of the ones that still have time to finish after it, never of a pinned one or one of `campaign_order` (on by default) |

Up to 1,000 entries in each list; the same row kind twice, `pinned_only` on
a row other than `LINKED` or `UNLINKED`, or a missing row kind is refused
(`INVALID_REQUEST`).

#### `FarmMastersType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `drops` | `boolean` | `accounts:write` | Farm Drops |

#### `FarmRowType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `kind` | `FarmRowKind` | `accounts:write` | Which campaigns the row takes: those of a priority category, with a badge the account has not claimed yet, whose next Drop is an in-game item or an emote, of a category whose publisher account is linked, of one whose publisher account is not linked |
| `enabled` | `boolean` | `accounts:write` | Off, the row takes nothing: what it would take goes to the next enabled row that takes it |
| `pinned_only` | `boolean` | `accounts:write` | `LINKED` and `UNLINKED` only: the row takes pinned campaigns only (`pinned_campaign_ids`), and so do `BADGES`, `IN_GAME_ITEMS` and `EMOTES` for its campaigns. Turned on for `LINKED`, the same save switches `PRIORITY_CATEGORIES` off, whatever it sends for them: a later save may turn one back on. Turned off, it switches back on the ones it had switched off |
| `priority_only` | `boolean` | `accounts:write` | Optional, `UNLINKED` only: on, the row lets through the campaigns of the priority categories alone, which the `PRIORITY_CATEGORIES` row takes while it is on, and takes none of its own. Kept while `enabled` is off, and not read with `pinned_only`. `true` for a new account; left out: `false` |

#### `DropsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `auto_claim` | `boolean` | `accounts:write`, + `drops:write` to turn on | Claim finished Drops as soon as Kick allows, those waiting in the inventory included |
| `streamers_first` | `boolean` | `accounts:write` | A listed channel streaming a campaign's category comes before an unknown one |
| `followed_first` | `boolean` | `accounts:write` | Among the channels that give the Drop, one the account follows comes before the others, after a listed one while `streamers_first` is on (off by default) |

#### `ExclusionsType`

What is never farmed. Each entry but a channel names its sides
(`ExclusionSidesType`): at least one on. The same category, word (without
case), ignored id or channel never twice, up to 1,000 entries per list.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `ignored` | `Array<IgnoredEntryType>` | `accounts:write` | Single campaigns and Drops |
| `categories` | `Array<ExcludedCategoryType>` | `accounts:write` | Whole categories: their campaigns, and a channel streaming one for channel points |
| `words` | `Array<ExcludedWordType>` | `accounts:write` | Words matched in a campaign's or Drop's name, and as a whole word in a live title for channel points |
| `channels` | `Array<ExcludedChannelType>` | `accounts:write` | The channels never watched, for anything, even while they are in the channel list |

#### `IgnoredEntryType`

An ignored Drop stops itself on its Drops side: it is never followed nor
claimed. Its channel points side covers the streams of its campaign. An
ignored campaign stops that campaign on each side on.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `kind` | `IgnoredKind` | `accounts:write` | A campaign or a Drop |
| `id` | `string` | `accounts:write` | Its Kick id |
| `campaign_id` | `string` | `accounts:write` | Optional: the campaign of a Drop, filled in from the catalogue |
| `name` | `string` | `accounts:write` | Optional: its name, filled in from the catalogue |
| `category` | `CategoryEntryType` | `accounts:write` | Optional: its category, filled in from the catalogue |
| `sides` | `ExclusionSidesType` | `accounts:write` | Where it applies |

#### `ExcludedCategoryType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `category` | `CategoryEntryType` | `accounts:write` | The category |
| `sides` | `ExclusionSidesType` | `accounts:write` | Where it applies |

#### `ExcludedWordType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `word` | `string` | `accounts:write` | The word, not empty |
| `sides` | `ExclusionSidesType` | `accounts:write` | Where it applies |

#### `ExcludedChannelType`

A channel left out on every side: Drops, channel points, followed channels, a
channel watched for XP. It is kept by its address on Kick. Kick can stop knowing
an address, when the channel is closed, suspended or renamed: the app then says
the channel is gone, and an exclusion of the old address covers nothing.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `id` | `string` | `accounts:write` | Its address on Kick (`slug`), read from `login` |
| `login` | `string` | `accounts:write` | The same address |
| `display_name` | `string` | `accounts:write` | Its name as shown, or an empty text |

#### `ExclusionSidesType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `drops` | `boolean` | `accounts:write` | Drops: the campaign is not farmed, its rewards never claimed by themselves |
| `channel_points` | `boolean` | `accounts:write` | A channel watched for channel points: skipped while it streams such a category or campaign, or such a word stands in its live title |

#### `CategoryEntryType`

A Kick category.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `id` | `string` | `accounts:write` | Optional: its Kick category id, which matches it exactly |
| `name` | `string` | `accounts:write` | Its name, matched without case when there is no id |
| `box_art_url` | `string` | `accounts:write` | Optional: its picture |

#### `ChannelPointsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write`, + `points:write` to turn on while a bet is on, in `streamers` or for the channels to come (`follow_sync`) | Farm channel points: off, no channel is watched for its channel points and no bet is placed, virtual ones included, whatever `streamers` holds |
| `strategies` | `Array<BetStrategyType>` | `accounts:write`, + `points:write` to bet with real channel points where none did, or to change a real strategy at work | The account's betting strategies, each for the channels that list it |
| `streamers` | `Array<StreamerSettingsType>` | `accounts:write` | The channels watched for channel points, in priority order |
| `rule_order` | `Array<PointsRule>` | `accounts:write` | The viewing order, each rule once: the live channels of the list compare rule by rule from the first, a rule deciding only between the channels every rule above it ties (`GOAL` while `goal_priority` is on, `SUBSCRIBED` while `subscriber_priority` is on, `BALANCE` while `balance_priority` is on, `LIST_ORDER` by their place in the list, `MILESTONE_REACHED` for the channels a reached goal set to `LAST` lowers, which no other rule ranks); followed channels come after |
| `goal_priority` | `boolean` | `accounts:write` | A channel with a goal under way first (`goal_pending` in the snapshot): a channel points goal of its `milestones` not reached yet |
| `subscriber_priority` | `boolean` | `accounts:write` | Channels the account subscribes to (more channel points) first |
| `balance_priority` | `boolean` | `accounts:write` | Channels ranked by their channel points balance (off by default), compared again only when a place frees up or a stream starts; a balance not known yet comes last |
| `balance_order` | `BalanceOrder` | `accounts:write` | Which balance comes first with `balance_priority` on |
| `prediction_history` | `boolean` | `accounts:write` | Keep every prediction seen, bet on or not, for `GET /api/predictions/export` |
| `prediction_details` | `boolean` | `accounts:write` | With `prediction_history`: also keep, for each prediction, its numbers over time, the balances around the bet, the settings and the checks at decision time, the planned and real times and the category (`GET /api/predictions/export`) |
| `prediction_retention` | `HistoryRetention \| null` | `accounts:write` | Optional: how long this account's predictions are kept. Without one, as long as the Journal (`history_retention`) |
| `follows` | `FollowsSettingsType` | `accounts:write` | Followed channels filling a free slot |
| `follow_sync` | `FollowSyncSettingsType` | `accounts:write` | “Add the channels I follow”: the channels the account follows join `streamers` by themselves |

#### `StreamerSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `login` | `string` | `accounts:write` | The channel's slug |
| `enabled` | `boolean` | `accounts:write` | Watched or not |
| `strategies` | `Array<string>` | `accounts:write`, + `points:write` to add one with real channel points | The strategies that bet on its predictions, by `id`: one with real channel points at most, 5 with virtual ones. Empty: no bet goes there |
| `record_predictions` | `boolean` | `accounts:write` | Keep its predictions while `prediction_history` is on (on by default) |
| `milestones` | `Array<MilestoneType>` | `accounts:write` | Points goals that lower its priority or notify once reached |

#### `PredictionSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Bet |
| `strategy` | `Strategy` | `accounts:write` | How the side is picked |
| `percentage` | `number` | `accounts:write` | The stake, in percent of the balance, from 0.1 to 100 by tenths. The bet is rounded down to a whole point, and none is placed under 10 |
| `max_points` | `number` | `accounts:write` | The most points staked at once |
| `min_points` | `number` | `accounts:write` | The balance under which no bet is placed |
| `timing` | `BetTiming` | `accounts:write` | When the bet is placed |
| `delay_seconds` | `number` | `accounts:write` | With `BEFORE_CLOSE`: how many seconds before voting ends |
| `timing_percent` | `number` | `accounts:write` | With `PERCENT`: how much of the voting time has passed, in percent |
| `stealth` | `boolean` | `accounts:write` | Never bet more than the current top bettor |
| `skip_unopposed` | `boolean` | `accounts:write` | Optional, `true` when left out: no bet while nobody has staked on another side, as it could win nothing. `false` bets all the same. `AT_OPEN` without `RULES` always bets |
| `percentage_gap` | `number` | `accounts:write` | With `SMART`: the gap, in percent, under which it takes the best odds rather than the side with the most points |
| `min_bettors` | `number` | `accounts:write` | With `SMART` and `RULES`: the fewest bettors before it bets |
| `min_elapsed_seconds` | `number` | `accounts:write` | With `WHEN_READY`: no bet before this many seconds of voting, up to 3600 (60 by default) |
| `outcome_titles` | `Array<OutcomeTitleType>` | `accounts:write` | With `OUTCOME_TITLE`: bet on the outcome one of these titles accepts, 50 at most. If several outcomes are accepted, no bet is placed (`OUTCOME_AMBIGUOUS`). A string is read as one title, equal |
| `title_filters` | `Array<TitleFilterType>` | `accounts:write` | Bet only on predictions whose title contains one of these texts, 50 at most; empty for all. A string is read as one text |
| `rules` | `Array<BetRuleType>` | `accounts:write` | With `RULES`: the betting table, 20 lines at most, read from the first |
| `min_odds` | `number` | `accounts:write` | Optional: the odds the bet must leave once placed; the stake is cut to keep them |
| `min_odds_enabled` | `boolean` | `accounts:write` | Optional, `true` when left out: `false` keeps `min_odds` without using it |
| `loss_limit` | `number \| null` | `accounts:write` | Optional: the most channel points this app's bets may lose on the channel, from 10. A stake is cut to what is left, and betting stops there once nothing is (`bet_loss` in the snapshot), until `RESUME_BETTING`, even if the limit is raised, turned off or removed. Left out, the strategy keeps the limit it has; `null` removes it |
| `loss_limit_enabled` | `boolean` | `accounts:write` | Optional, `true` when left out with a `loss_limit`: `false` keeps the limit without using it, and what was lost counts from 0 once it is back on, unless betting is stopped there |
| `filter` | `BetFilterType` | `accounts:write` | Optional: a condition the prediction must meet |
| `filter_enabled` | `boolean` | `accounts:write` | Optional, `true` when left out: `false` keeps `filter` without using it |

#### `BetRuleType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `when` | `RuleShare` | `accounts:write` | `AT_MOST`: the side with the fewest channel points holds at most `share`; `AT_LEAST`: the side with the most holds at least `share`. The bet goes on that side |
| `share` | `number` | `accounts:write` | Its share of all the channel points staked, in percent |
| `stake` | `number` | `accounts:write` | The stake, in percent of the balance, from 0.1 to 100 by tenths |
| `max_points` | `number` | `accounts:write` | Optional: the most channel points this line stakes, from 10 |
| `chance` | `number` | `accounts:write` | Optional: how often the line bets when it fits, from 1 to 99 percent, drawn once per prediction |

#### `OutcomeTitleType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `title` | `string` | `accounts:write` | From 1 to 100 characters. An outcome with this very title comes first, case and extra spaces aside. Without one, accents, emoji and end punctuation do not count either |
| `match` | `TitleMatch` | `accounts:write` | `EQUALS` (the default): the outcome's whole title. `CONTAINS`: whole words of it, so `No` accepts “No way”, never “Nobody”. Chinese, Japanese, Thai, Lao, Khmer and Burmese have no spaces between words: there, the text is looked for as it is |
| `enabled` | `boolean` | `accounts:write` | `false` keeps the title without using it (`true` by default) |

#### `TitleFilterType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `text` | `string` | `accounts:write` | From 1 to 100 characters, looked for anywhere in the prediction's title. Case, accents and extra spaces do not count |
| `enabled` | `boolean` | `accounts:write` | `false` keeps the text without using it (`true` by default) |

#### `BetStrategyType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `id` | `string` | `accounts:write` | Its own id, 40 characters at most, the only one of the account (else `INVALID_REQUEST`), kept for its bets to follow it: a strategy left out of a write is removed with its bets |
| `name` | `string` | `accounts:write` | Its name, 40 characters at most. Empty, the dashboard names it after its settings |
| `real` | `boolean` | `accounts:write`, + `points:write` to turn on | It bets the account's real channel points; `false`: virtual ones, and no real one is ever spent |
| `balance` | `number` | `accounts:write` | The virtual channel points it starts with on each of its channels, from 100 to 100000000 |
| `predictions` | `PredictionSettingsType` | `accounts:write` | How it bets, `enabled` being its own switch. `loss_limit` counts only while `real` is on, channel by channel |

What each did is in the account's snapshot, `strategy_results`: one entry for its virtual bets and one
for its real ones, refunds apart, with its balance on each channel.

#### `BetFilterType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `by` | `FilterBy` | `accounts:write` | What is compared |
| `op` | `FilterOp` | `accounts:write` | How |
| `value` | `number` | `accounts:write` | With what (a decimal number) |

#### `MilestoneType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `kind` | `MilestoneKind` | `accounts:write` | A points balance |
| `value` | `number` | `accounts:write` | The goal |
| `action` | `MilestoneAction` | `accounts:write` | Once reached: `STOP` (not watched for its channel points, the default), `ALONE` (watched only while no other channel of the list is live), `LAST` (ranked by the `MILESTONE_REACHED` rule of `rule_order`) or `KEEP` (unchanged). The goal starts over once the balance of its live channel drops under it again |
| `notify` | `boolean` | `accounts:write` | Once reached, a notification (`KEEP` needs it) |

#### `FollowsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Watch a followed channel in a points slot no listed channel fills |

#### `FollowSyncSettingsType`

A followed channel joins the end of the list. One unfollowed on Kick leaves it with
its settings, only if it had been added this way; one removed by hand never comes back.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Add the followed channels by themselves (off by default) |
| `interval` | `FollowSyncInterval` | `accounts:write` | How often the followed channels are read |
| `options` | `FollowSyncOptionsType` | `accounts:write` | The settings of the channels added this way |
| `revision` | `number` | `accounts:write` | The changes made to the list so far, sent back as read: a save made on an older list never undoes them. `0` when `streamers` comes from elsewhere |

#### `FollowSyncOptionsType`

Given to every channel added by `follow_sync`, already in the list or to come; what was
changed on one of these channels stays.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `strategies` | `Array<string>` | `accounts:write`, + `points:write` to add one with real channel points | The strategies they take, by `id` |

### Values

| Type | Values |
|---|---|
| `BalanceOrder` | `FEWEST_FIRST`, `MOST_FIRST` |
| `CloseAction` | `ASK`, `QUIT`, `TRAY` |
| `UpdateInterval` | `AT_START`, `MINUTES30`, `HOURS1`, `HOURS3`, `HOURS6`, `HOURS12`, `HOURS24` |
| `AutoLock` | `NEVER`, `MINUTES1`, `MINUTES5`, `MINUTES10`, `MINUTES15`, `MINUTES30` |
| `DateFormat` | `AUTO`, `DAY_MONTH_YEAR`, `MONTH_DAY_YEAR`, `YEAR_MONTH_DAY` |
| `ClockFormat` | `AUTO`, `H24`, `H12` |
| `HistoryRetention` | `DAYS30`, `DAYS90`, `YEAR1`, `UNLIMITED` |
| `NotificationMode` | `NORMAL`, `COMPACT`, `CUSTOM` |
| `DropReadyNotice` | `EACH`, `CAMPAIGN` |
| `MilestoneStep` | `EVERY5`, `EVERY25`, `CUSTOM` |
| `SummaryFormat` | `PICTURE`, `TEXT` |
| `SummaryStyle` | `APP`, `STRIP` |
| `SlotsMode` | `ONE_POINTS_CHANNEL`, `SINGLE_CHANNEL` |
| `SlotPurposeKind` | `DROP`, `POINTS`, `IDLE` (`single_priority` only ever holds `DROP` and `POINTS`) |
| `NoticeKey` | `FREE_PLACES`, `PREDICTION_HISTORY`, `CAMPAIGN_LINK`, `PINNED_RULES` |
| `FarmRowKind` | `PRIORITY_CATEGORIES`, `IN_GAME_ITEMS`, `EMOTES`, `LINKED`, `UNLINKED`, `BADGES` |
| `FarmSort` | `ENDING_SOONEST`, `LOWEST_REMAINING` |
| `IgnoredKind` | `CAMPAIGN`, `DROP` |
| `PointsRule` | `GOAL`, `SUBSCRIBED`, `BALANCE`, `LIST_ORDER`, `MILESTONE_REACHED` |
| `FollowSyncInterval` | `MINUTES30`, `HOURS1`, `HOURS6`, `HOURS24` |
| `Strategy` | `SMART`, `MOST_VOTED`, `HIGH_ODDS`, `PERCENTAGE`, `SMART_MONEY`, `NUMBER1`, `NUMBER2`, `NUMBER3`, `NUMBER4`, `OUTCOME_TITLE`, `RULES` |
| `BetTiming` | `AT_OPEN`, `BEFORE_CLOSE`, `PERCENT`, `WHEN_READY` |
| `RuleShare` | `AT_MOST`, `AT_LEAST` |
| `TitleMatch` | `EQUALS`, `CONTAINS` |
| `FilterBy` | `TOTAL_USERS`, `TOTAL_POINTS`, `ODDS`, `ODDS_PERCENTAGE`, `PERCENTAGE_USERS`, `DECISION_USERS`, `DECISION_POINTS` |
| `FilterOp` | `GT`, `LT`, `GTE`, `LTE` |
| `LocalApiReach` | `THIS_COMPUTER`, `LOCAL_NETWORK` |
| `MilestoneKind` | `POINTS` |
| `MilestoneAction` | `STOP`, `ALONE`, `LAST`, `KEEP` |

## Remote access (desktop app)

**App settings › Security & proxy › Remote access** starts this same server inside the desktop app,
behind the password typed there (at least 12 characters, checked by the app
itself), and shows its address with a QR code. It is controlled from the
app's own window, never through this API, and stops when the app quits. The
address is never sent to kick-alerts.com.

- **Cloudflare Quick Tunnel** needs `cloudflared` installed. The server
  listens on `127.0.0.1` only; `cloudflared` publishes it at a random
  `https://…trycloudflare.com` address that changes at every start. The
  server runs in its public mode there: `Secure` `__Host-` cookie, HSTS, and
  each visitor's own address (sign-in lockout, token allowlists) read from
  what Cloudflare forwards, never `cloudflared`'s loopback one.
- **Tailscale** needs Tailscale running and signed in, with MagicDNS on. The
  server listens on this computer's Tailscale address only, reachable from
  your own tailnet devices at `http://<machine>.<tailnet>.ts.net:<port>`.

## What changed for scripts

What a version removed, renamed or made required, as its release notes announce it.

### 1.4.0

- **Bets are strategies.** A channel's `predictions` and `virtual_strategies` are replaced by
  `strategies`, a list of ids of the account's new `channel_points.strategies`. The options of the
  channels added automatically (`channel_points.follow_sync.options`) lose `predictions` too
  and need `strategies`.
- `SET_ACCOUNT_SETTINGS` also needs `record_predictions` on each channel.
- `SET_GLOBAL_SETTINGS` needs `per_account` and `virtual_bets` in `notifications.summary`.
- `RESTART_VIRTUAL_STRATEGY` no longer takes `login`.
- In the snapshot, each channel's `virtual_results` gives way to the account's
  `strategy_results`.
- `GET /api/history/predictions` also gives the predictions whose result is not known yet
  (`awaiting`).
- **A stake can have a decimal**: `percentage` takes `0.5` as well as `5`, so read it as a decimal
  number. A whole one is still written without a point.
- **A strategy accepts several titles**: `outcome_title` and `title_filter`, two strings, become the
  lists `outcome_titles` and `title_filters`. A write with the old names and a string still works.
- The JSON of `GET /api/bets/export` is no longer the list of the bets: it is an object, with the
  same list in `bets`. The CSV has one more column, the last one, “Settings version”.
- In the snapshot's `limits`, `bet_percentage_min` gives way to `bet_percentage_min_tenths`, which
  holds for the lines of a betting table too: `bet_rule_stake_min_tenths` and `bet_rule_stake_max`
  are gone.
