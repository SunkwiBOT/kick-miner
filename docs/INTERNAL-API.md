# Kick Miner's internal API (for developers)

What the app's own dashboard and desktop window use besides the routes of
[`LOCAL-API.md`](LOCAL-API.md), which documents every HTTP route for scripts.
Nothing here is a promise to scripts: it changes with the dashboard.

## The route table

Every HTTP route is one line of `api_routes!` in `miner-core/src/api/mod.rs`:
its name, its path and the methods it answers (`ApiRoute`, `RoutesApi` in the
bindings). A route takes these steps:

1. Its line in `api_routes!`, with its methods.
2. Its handler in `miner-server/src/routes/`, mounted with `ApiRoute::<Name>.path()` (never a
   path written out) and the same methods: its own ones find the route, every other one
   `404 NOT_FOUND`.
3. Who may call it, in `route_callers` (`miner-server/src/local_api.rs`): a permission, the app
   only, or any valid credential. The match has no catch-all, so a new route does not build
   without one.
4. Its section in `docs/LOCAL-API.md`, `#### \`METHOD /path\``, with its permission, what it
   takes, what it answers, its own errors and an example answer. The document names each
   route of the table, method by method, and nothing else.
5. When the desktop window needs it too: a Tauri command (below) and its line in `ROUTES`
   (`ui/src/lib/api/client.ts`), which names the route and the method the dashboard uses in a
   browser.

`POST /kick-login`, Miner Connect's own route, is a table of its own
(`KickLoginRoute`, same file): its router (`miner-server/src/kick_login.rs`)
answers outside the API's sign-in, and follows the same steps.

A removed route leaves all five; its handler, its response type, its Tauri
command and its tests go with it.

## The dashboard in a browser and in the desktop window

The dashboard calls the same backend two ways, through `transport`
(`ui/src/lib/api/client.ts`):

- **In a browser** (server, Docker, Home Assistant, remote access): the HTTP routes, with the
  session cookie the sign-in form sets.
- **In the desktop window**: Tauri commands (`TauriCommand`,
  [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `ui/src/lib/api/api.constants.ts` and `ui/src/platform/api.ts`), handled in
  `src-tauri/src/commands.rs` by the same `Manager` methods as the routes, with the same
  request and answer types. `ROUTES` maps each command that has a route to it.

The window's own commands have no route, on purpose: `close_window`,
`set_window_shown`, `resend_snapshot`, `quit`, `startup_problem`, `open_logs_directory`,
`open_data_directory`, `autostart_status`, `set_autostart`,
`save_journal_file`, `found_update`, `take_failed_update`,
`download_update`, `apply_update`, `open_url`, `open_campaign_link`, the
Miner Connect ones (`arm_kick_login`, which also opens the desktop app's
temporary `127.0.0.1:48733` server for `POST /kick-login`, and
`cancel_kick_login`), the remote access ones
(`remote_access_status`, `remote_access_start`, `remote_access_stop`) and the
local API port ones (`local_api_server_status`, `local_api_server_start`,
`local_api_server_stop`). The desktop window lists log files by opening their
folder, so `GET /api/logs/files` and `GET /api/logs/file` have no command.

A server's dashboard switches the local API with
`POST /api/local-api/switch`; the desktop window opens and closes its own
port instead (`local_api_server_start`, which saves the setting only once
the port listens, and `local_api_server_stop`).

## The dashboard's live channel: `GET /api/events`

A WebSocket for the dashboard alone (`admin`, and only from the dashboard's
own origin). Each message is one `ServerMessageType` as JSON:

| `type` | Carries |
|---|---|
| `SNAPSHOT` | `snapshot`: the whole state, as `GET /api/snapshot`, and its `number`: on connecting, when an account comes or goes, and when the page asks for it by sending the text `SNAPSHOT` |
| `SNAPSHOT_PATCH` | `patch`: what changed `from` the snapshot of that number to the one numbered `number`: `{"v": …}` a whole value, `{"o": {key: patch}, "d": [removed keys]}` an object, `{"i": {index: patch}}` an array of the same length. Sent only to a page that said it understands them, by sending the text `SNAPSHOT_PATCH`; any other gets a whole `SNAPSHOT` each time. A page that has another number asks for the whole snapshot |
| `EVENT` | `event`: one journal entry as it happens |
| `NOTICE` | `notice`: a browser notification to show, per the notification settings |

The server closes it with code `1008` (`SocketClose.SESSION_ENDED`) when the
session ends (sign-out, the auto-lock, a revoked token); the dashboard then
shows its sign-in. The desktop window gets the same messages as Tauri events
(`DesktopEvent`), without this socket.

## Everything else

A path outside `/api/` is the dashboard itself: its files, and `index.html`
for any other path, so a page address opens the dashboard there. A path under
`/api/` the table does not have answers `404 NOT_FOUND` as JSON, never the
dashboard.
