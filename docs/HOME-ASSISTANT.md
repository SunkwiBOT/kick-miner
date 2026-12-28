# Home Assistant integration

Kick Miner has its own Home Assistant integration, `kick_miner`, in the repository
[home-assistant-kick-miner](https://github.com/SunkwiBOT/home-assistant-kick-miner). It reads a running Kick
Miner (desktop app, Docker image, server binary or the Home Assistant app; apps were called add-ons before) through its
[local API](LOCAL-API.md): a device per account with its status, channel, points, Drops and
level, an update entity for the miner, events for automations and actions to pause, resume,
refresh and claim Drops. It follows the miner live through the API's event stream, with no
polling.

## Install

You need Home Assistant 2026.10 or later.

[![Open your Home Assistant instance and open a repository in the Marketplace.](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-kick-miner&category=integration)

Or by hand:

1. In Home Assistant, go to **Settings › Marketplace › Add from link** (**HACS › ⋮ › Custom
   repositories** before Home Assistant 2026.11).
2. Enter `https://github.com/SunkwiBOT/home-assistant-kick-miner` and, if asked, choose the
   type **Integration**.
3. Open **Kick Miner** in the list and install it.
4. Go to **Settings › Devices & services**, select **Add integration** and pick
   **Kick Miner**.

Without the Marketplace, copy `custom_components/kick_miner` from the
[latest release](https://github.com/SunkwiBOT/home-assistant-kick-miner/releases/latest) into the
`custom_components` folder of your Home Assistant configuration, then restart Home Assistant.

It has its own version, like `2026.12.0`: update it when Home Assistant offers it, whatever
the miner's version is. An update comes out only when the integration changes.

Installed before from `SunkwiBOT/kick-miner`? It keeps working, but Home Assistant offers an
update, and asks for a restart, at every release of the miner.
[Change its repository](https://github.com/SunkwiBOT/home-assistant-kick-miner#change-from-kick-miners-repository)
once to avoid this: your devices, entities and automations stay.

The integration's own screens (setup, options, repairs) come in English and French, whatever
language the miner's dashboard uses; Home Assistant shows English for every other language.

## Connect it to Kick Miner

1. In Kick Miner, open **App settings › Security & proxy › Local API** and create a token. On the desktop app,
   set **Reachable from** to **The local network** there.
2. Pick a preset:
   - **Read only**: every sensor, the update entity and the events.
   - **Control**: the same, plus the **Farming** switch, the **Refresh** and **Claim Drops**
     buttons and the actions below.
3. Add the integration in Home Assistant and give it:
   - the address of the dashboard, for example `http://192.168.1.20:8080` (the Docker image
     and the server binary listen on port 8080 by default), or the address that the desktop
     app's **Local API** section shows, on port 8091 by default;
   - the token, which starts with `mkt_`.

The token's own limits apply: an IP allowlist must include Home Assistant's address, and an
expiring token needs a new one before it expires. When the token is revoked or expires,
Home Assistant asks for a new one (**Settings › Devices & services › Kick Miner ›
Reconfigure**, or the repair it shows).

### With the Home Assistant app

When the app sends discovery, you usually do not need this: once it has started,
**Settings › Devices & services** offers **Kick Miner** as "Discovered", already pointed
at the app and holding a read-only token it created for itself (named **Home
Assistant (discovery)** in its own **App settings › Security & proxy › Local API**, revocable there). Add it
with one click. Connect by hand only to pick a **Control** token from the start, or to
reach a Kick Miner that is not the Home Assistant app.

When connecting by hand, use the app's hostname, shown on its page under **Settings ›
Apps › Kick Miner** (for example `abcd1234-kick-miner`): `http://abcd1234-kick-miner:8080`.
Create the token from the app's own dashboard.

### Options

**Settings › Devices & services › Kick Miner › Configure**:

- **Accounts**: the accounts shown in Home Assistant. Accounts added to Kick Miner later
  are shown too, until you untick them here.
- **Channels with their own points sensor**: each account's total points is always a
  sensor; pick channels here to also get one sensor per channel, on each account that
  follows it.

## Entities

One device for the miner, and one device per account under it.

### Miner

| Entity | What it shows |
|---|---|
| Update (named after the miner) | The installed version and the latest one, with its release notes. Kick Miner installs its updates from its own window, image or app page, never through Home Assistant, so the entity has no install button. |
| Accounts farming | How many accounts are farming right now, out of `accounts` |
| App lock | Whether the desktop app's password locks the miner (on: unlocked). Disabled by default unless the miner uses an app password. |

### Each account

| Entity | What it shows |
|---|---|
| Status | Starting, farming, idle, paused or signed out |
| Problem | On while the miner reports a problem for the account; `code` names it (like `session_expired`, `watch_socket_blocked`), and when it is a read that keeps failing, `reading` says which one (`session`, `inventory` or `channels`), with `since`, `last_try` and `next_try`. A failure that passes within a few minutes is not reported |
| Watched channel | The channel the account watches (its picture is the channel's avatar); `channels` lists every channel it watches, with its category, viewers and what it is farmed for |
| Category | The category of the stream the account watches |
| Points | The account's channel points, all channels added up |
| Points on *channel* | One per channel picked in the options, with what this session earned; `paused_for_exclusion` is on while the channel is left unwatched because an exclusion covers it or its stream |
| Drop campaign, Drop | The campaign and the Drop the account is watching for, with the campaign's id, category and picture |
| Drop progress, Drop time left | How far the Drop is, in % (with its minutes) and in minutes left |
| Next campaign | The next campaign in the account's queue, with why and how many minutes it needs |
| Drops claimed today | Drops claimed since midnight, Home Assistant's time zone |
| Drops to claim | Drops watched to the end and not claimed yet; `drops` lists them with their ids |
| Drops waiting for a linked account | Drops watched to the end that Kick gives only once their publisher account is linked; `drops` lists each one with its campaign, category and link address |
| Streak | The account's day streak, in days |
| Level, Level progress | The Kick level and the progress to the next one |
| Farming (switch) | Off pauses the account until turned on again; on resumes it, timed pause included |
| Refresh, Claim Drops (buttons) | Read the account again now; claim every Drop to claim |

The switch and buttons need a **Control** token. **Drops to claim** and **Claim Drops**
need `drops:read`, and **Drops claimed today** needs `points:read` (both are in the Read
only preset).

## Events

Each account also has an **Events** entity (`event` platform), one state change per
journal entry, usable from `event.received` triggers and shown in Logbook under the
account's device; its attributes are the same ones listed below.

Every journal entry of an account also fires a `kick_miner_event` on Home Assistant's
event bus, except the periodic ones (Drop progress, points earned and plain info lines).
Its data:

| Key | Value |
|---|---|
| `type` | The entry's kind in lowercase: `drop_claimed`, `campaign_finished`, `drop_ready` (a Drop waits to be claimed, on an account that does not claim its Drops by itself, with `drop_name`, `campaign_name` and `ends_at`, or `count` alone when several are ready at once; `reminder` is `true` for the single reminder sent 24 hours before the campaign ends), `campaign_ready` (the same, once per campaign when nothing is left to watch in it, when the miner is set to tell whole campaigns), `campaign_set_aside`, `campaign_retried`, `drop_unlinked` (a drop is done but its publisher account is not linked, so it waits for the link, with `drop_name` and `campaign_name`), `campaign_unlinked` (a campaign of a priority category is not farmed until its publisher account is linked, with `campaign_name` and `category`), `reward_claimed`, `level_up`, `milestone_reached` (a channel points goal of a listed channel set to notify, with `channel`, `required` for the goal and `balance`), `points_spent`, `stream_online`, `stream_offline`, `watch_started`, `watch_stopped`, `session_expired` (the account was signed out), `login_completed` (a new account signed in), `login_refreshed` (an account already listed signed in again: its session was refreshed), `prediction_placed`, `prediction_won`, `prediction_lost`, `prediction_refunded` (a prediction's result), `betting_stopped` (a channel's loss limit is reached: betting stops there), `chat_mention` (a chatter named the account, with `channel`, `chatter` and the message as `detail`), `paused`, `resumed`, `update_available`, `version_updated`, `error` |
| `device_id` | The account's device, when it is shown in Home Assistant |
| `account_id`, `account` | The account's Kick id and login |
| `account_nickname` | The account's nickname in the app, when it has one |
| `account_chosen_avatar` | The picture chosen for the account in the app, when it has one: its `image` is a `data:` address a card can show |
| `title`, `detail` | The journal line, as in the dashboard |
| `at` | When the entry was written |
| … | The entry's context: `campaign_name`, `drop_name`, `category`, `channel`, `level`, `reward`, `challenge_name`, `version`… |

Example, a notification for each Drop claimed:

```yaml
triggers:
  - trigger: event
    event_type: kick_miner_event
    event_data:
      type: drop_claimed
actions:
  - action: notify.notify
    data:
      message: "{{ trigger.event.data.account }} got {{ trigger.event.data.drop_name }} ({{ trigger.event.data.campaign_name }})"
```

Each account device also offers device triggers for the main ones: Drop claimed, Drop
ready to claim, Drop campaign finished, challenge reward claimed, level reached, prediction
won, prediction lost, betting stopped, account signed out and followed channel went live.

The event stream does not replay what happened while Home Assistant was disconnected from
the miner: those entries are only in the miner's own journal.

## Actions

All take one or more account devices (`device_id`) and need a **Control** token.

| Action | What it does |
|---|---|
| `kick_miner.pause` | Pauses the accounts; with `duration`, until that time has passed, else until resumed |
| `kick_miner.resume` | Resumes the accounts, from a pause with or without a duration |
| `kick_miner.refresh` | Has the miner read the accounts' Drops, points and channels again now |
| `kick_miner.claim_drops` | Claims every Drop the accounts watched to the end and have not claimed; with `drop_id` (an id the **Drops to claim** sensor lists), only that one |

```yaml
action: kick_miner.pause
data:
  device_id: 0123456789abcdef0123456789abcdef
  duration: "02:00:00"
```

Pausing without a duration changes the account's settings: when the account has its own
proxy, only an **Admin** token may do it.

## Repairs

**Settings › System › Repairs** shows:

- **The token is read-only**: raised while a token typed by hand has no `*:write`
  permission, so the Farming switch, the Refresh and Claim Drops buttons and the actions
  stay hidden (the app's discovery token is read-only on purpose and raises none). Create
  a token with the **Control** preset and use **Reconfigure** to switch to it; the repair
  clears itself once the new token is in use.
- **{account} needs to sign in again on Kick**: raised while Kick Miner shows that
  account as signed out (its `Status` sensor reads "Signed out"). Sign the account back
  in from Kick Miner itself (the Home Assistant token is unaffected, only the account's
  own Kick session); the repair clears itself once the account farms again.
- **Local API turned off in App settings**: raised while Kick Miner's own
  **App settings › Security & proxy › Local API › Local API** switch is off, which refuses every token,
  Home Assistant's included. Turn it back on in Kick Miner; the repair clears itself once
  it answers again.

A token that is revoked or has expired instead starts **Reauthenticate** on the
integration (see [Connect it to Kick Miner](#connect-it-to-kick-miner) above).

## Sidebar icon

Once the integration is set up, the sidebar entries of the Kick Miner app and of the Kick
Miner Proxy app show Kick Miner's own mark instead of the app's stock icon, and the icon
picker of any dashboard card or entity offers it as `kick-miner:logo`. A browser reads the
icon when it opens Home Assistant: a page already open when the integration was added
shows the entry without an icon until it is reloaded. Without the integration, the apps
keep their stock icon.

## Troubleshooting

- **Kick Miner refused this host name**: the miner only answers an IP address, a name
  without dots (like the app's hostname), a `.local`, `.home.arpa` or `.internal` name, or a
  name listed in `MINER_ALLOWED_HOSTS`.
- **Entities unavailable**: Home Assistant lost the miner. It reconnects by itself, waiting
  longer between tries (up to 5 minutes), and checks the miner every 10 minutes meanwhile.
- **Account entities unavailable while the miner device is fine**: the desktop app is
  locked by its password; unlock it.
- **Diagnostics**: **Settings › Devices & services › Kick Miner › ⋮ › Download
  diagnostics** gives the miner's state with the token, the address, the accounts' names,
  ids and own channels and the notification settings left out.
