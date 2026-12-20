from datetime import timedelta
import logging
from typing import Final

DOMAIN: Final = "kick_miner"
LOGGER = logging.getLogger(__package__)

MANUFACTURER: Final = "Kick Miner"
RELEASES_URL: Final = "https://github.com/SunkwiBOT/kick-miner/releases"

INSTALL_KIND_HOME_ASSISTANT: Final = "home-assistant"

CONF_EXCLUDED_ACCOUNTS: Final = "excluded_accounts"
CONF_POINTS_CHANNELS: Final = "points_channels"

TOKEN_PREFIX: Final = "mkt_"

RECONCILE_INTERVAL: Final = timedelta(minutes=10)
STREAM_BACKOFF_MIN: Final = 1.0
STREAM_BACKOFF_MAX: Final = 300.0

EVENT_KICK_MINER: Final = f"{DOMAIN}_event"
ATTR_TYPE: Final = "type"
ATTR_ACCOUNT_ID: Final = "account_id"
ATTR_ACCOUNT: Final = "account"
ATTR_DURATION: Final = "duration"

# ! Every `EventKind` Kick Miner's local API can send (`miner-core/src/events.rs`'s
# `EventKind::ALL`), mirrored here the same way `DEVICE_TRIGGER_TYPES` already is.
ALL_EVENT_KINDS: Final = (
    "INFO",
    "ERROR",
    "WATCH_STARTED",
    "WATCH_STOPPED",
    "DROP_PROGRESS",
    "DROP_CLAIMED",
    "CAMPAIGN_FINISHED",
    "CAMPAIGN_SET_ASIDE",
    "CAMPAIGN_RETRIED",
    "DROP_UNLINKED",
    "CAMPAIGN_UNLINKED",
    "POINTS_EARNED",
    "POINTS_SPENT",
    "STREAM_ONLINE",
    "STREAM_OFFLINE",
    "SESSION_EXPIRED",
    "LOGIN_COMPLETED",
    "LOGIN_REFRESHED",
    "UPDATE_AVAILABLE",
    "VERSION_UPDATED",
    "PAUSED",
    "RESUMED",
    "LEVEL_UP",
    "REWARD_CLAIMED",
    "MILESTONE_REACHED",
)

# ! Periodic journal entries: firing them on the event bus would fill the
# recorder with a row per account every few minutes.
SILENT_EVENT_KINDS: Final = frozenset({"INFO", "DROP_PROGRESS", "POINTS_EARNED"})

# ! What the `event` platform's entities expose: every kind the bus event
# and the device triggers already cover, lowercased to match `EventEntity`'s
# own convention.
EVENT_TYPES: Final = tuple(
    sorted(kind.lower() for kind in ALL_EVENT_KINDS if kind not in SILENT_EVENT_KINDS)
)

# ! The account whose Kick session Kick Miner could not renew: distinct
# from the integration's own token (`ConfigEntryAuthFailed`/reauth), this is
# surfaced as a per-account repair instead (`issues.login_required`).
LOGIN_REQUIRED_STATUS: Final = "LOGIN_REQUIRED"
READ_ONLY_TOKEN_ISSUE: Final = "read_only_token"
LOCAL_API_DISABLED: Final = "local_api_disabled"


def login_required_issue_id(entry_id: str, account_id: str) -> str:
    return f"login_required_{entry_id}_{account_id}"


def account_event_signal(entry_id: str, account_id: str) -> str:
    return f"{DOMAIN}_journal_{entry_id}_{account_id}"


DEVICE_TRIGGER_TYPES: Final = (
    "drop_claimed",
    "campaign_finished",
    "reward_claimed",
    "level_up",
    "session_expired",
    "stream_online",
)
