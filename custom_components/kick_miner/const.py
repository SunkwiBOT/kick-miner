from collections.abc import Mapping
from datetime import timedelta
import logging
from typing import Any, Final

from homeassistant.config_entries import SOURCE_HASSIO
from homeassistant.const import CONF_API_TOKEN

DOMAIN: Final = "kick_miner"
LOGGER = logging.getLogger(__package__)

MINER_MANUFACTURER: Final = "Sunkwi"
MINER_MODEL: Final = "Kick Miner"
ACCOUNT_MANUFACTURER: Final = "Kick"
ACCOUNT_MODEL: Final = "Kick account"
REPOSITORY_URL: Final = "https://github.com/SunkwiBOT/kick-miner"
RELEASES_URL: Final = f"{REPOSITORY_URL}/releases"

INSTALL_KIND_HOME_ASSISTANT: Final = "home-assistant"

CONF_EXCLUDED_ACCOUNTS: Final = "excluded_accounts"
CONF_POINTS_CHANNELS: Final = "points_channels"
# ! The token the app's discovery gave this entry: the entry follows a new one only while it still
# uses that token, never once the user typed another through reconfigure or reauthentication.
CONF_DISCOVERY_TOKEN: Final = "discovery_token"


def uses_discovery_token(data: Mapping[str, Any], source: str) -> bool:
    """Whether the entry still holds the token its discovery gave it."""
    if CONF_DISCOVERY_TOKEN in data:
        return bool(data[CONF_API_TOKEN] == data[CONF_DISCOVERY_TOKEN])

    # ! An entry from before the marker: the discovery's own entries followed it.
    return source == SOURCE_HASSIO


TOKEN_PREFIX: Final = "mkt_"

RECONCILE_INTERVAL: Final = timedelta(minutes=10)
STREAM_BACKOFF_MIN: Final = 1.0
STREAM_BACKOFF_MAX: Final = 300.0

EVENT_KICK_MINER: Final = f"{DOMAIN}_event"
ATTR_TYPE: Final = "type"
ATTR_ACCOUNT_ID: Final = "account_id"
ATTR_ACCOUNT: Final = "account"
ATTR_DURATION: Final = "duration"
ATTR_DROP_ID: Final = "drop_id"

# ! Every `EventKind` Kick Miner's local API can send (`EventKind::ALL` in its
# `miner-core/src/events.rs`).
ALL_EVENT_KINDS: Final = (
    "INFO",
    "ERROR",
    "WATCH_STARTED",
    "WATCH_STOPPED",
    "DROP_PROGRESS",
    "DROP_CLAIMED",
    "CAMPAIGN_FINISHED",
    "DROP_READY",
    "CAMPAIGN_READY",
    "CAMPAIGN_SET_ASIDE",
    "CAMPAIGN_RETRIED",
    "DROP_UNLINKED",
    "CAMPAIGN_UNLINKED",
    "POINTS_EARNED",
    "POINTS_SPENT",
    "PREDICTION_PLACED",
    "PREDICTION_SKIPPED",
    "PREDICTION_RESULT",
    "BETTING_STOPPED",
    "CHAT_MENTION",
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
# recorder with a row per account every few minutes. A skipped prediction is
# a journal line only, as in the miner's own notifications.
SILENT_EVENT_KINDS: Final = frozenset(
    {"INFO", "DROP_PROGRESS", "POINTS_EARNED", "PREDICTION_SKIPPED"}
)

PREDICTION_RESULT: Final = "PREDICTION_RESULT"
# ! A prediction's result fires as its outcome, the type an automation tells apart.
PREDICTION_RESULTS: Final = {
    "WIN": "prediction_won",
    "LOSE": "prediction_lost",
    "REFUND": "prediction_refunded",
}


def event_type(kind: str, context: dict[str, Any]) -> str | None:
    if kind in SILENT_EVENT_KINDS:
        return None

    if kind == PREDICTION_RESULT:
        return PREDICTION_RESULTS.get(context.get("bet_result", ""))

    return kind.lower()


# ! What the `event` platform's entities expose: every kind the bus event
# and the device triggers already cover, lowercased to match `EventEntity`'s
# own convention.
EVENT_TYPES: Final = tuple(
    sorted(
        {
            *(
                kind.lower()
                for kind in ALL_EVENT_KINDS
                if kind not in SILENT_EVENT_KINDS and kind != PREDICTION_RESULT
            ),
            *PREDICTION_RESULTS.values(),
        }
    )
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
    "drop_ready",
    "campaign_finished",
    "reward_claimed",
    "level_up",
    "prediction_won",
    "prediction_lost",
    "betting_stopped",
    "session_expired",
    "stream_online",
)
