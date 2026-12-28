from __future__ import annotations

from typing import Any

from homeassistant.components.diagnostics import REDACTED, async_redact_data
from homeassistant.const import CONF_API_TOKEN, CONF_URL
from homeassistant.core import HomeAssistant

from .const import CONF_DISCOVERY_TOKEN, CONF_EXCLUDED_ACCOUNTS, CONF_POINTS_CHANNELS
from .coordinator import KickMinerConfigEntry

TO_REDACT = {
    CONF_API_TOKEN,
    CONF_DISCOVERY_TOKEN,
    CONF_URL,
    CONF_EXCLUDED_ACCOUNTS,
    CONF_POINTS_CHANNELS,
    "account_id",
    "own_channel",
    "instance_id",
    "refused_claims",
    "login",
    "display_name",
    "avatar_url",
    "account_login",
    "account_name",
    "nickname",
    "account_nickname",
    "chosen_avatar",
    "account_chosen_avatar",
    "account_avatar",
    "proxy",
    "default_proxy",
    "account_proxy",
    "notifications",
    "site_account",
    "kick_login",
    "import",
    "import_default_patch",
    "chatter",
}

# ! A journal line's sentences name the account, channels and chat text; its channel may be the
# account's own.
EVENT_TEXT = {"title", "detail", "channel", "channel_name", "avatar"}


async def async_get_config_entry_diagnostics(
    hass: HomeAssistant, entry: KickMinerConfigEntry
) -> dict[str, Any]:
    coordinator = entry.runtime_data
    snapshot = async_redact_data(coordinator.data, TO_REDACT)
    snapshot["recent_events"] = [
        async_redact_data(event, EVENT_TEXT) for event in snapshot["recent_events"]
    ]
    snapshot["accounts"] = [{**account, "id": REDACTED} for account in snapshot["accounts"]]

    return {
        "entry": async_redact_data(
            {"data": dict(entry.data), "options": dict(entry.options)}, TO_REDACT
        ),
        "can_control": coordinator.can_control,
        "reads_catalogue": coordinator.campaigns is not None,
        "reads_stats": coordinator.drops_today is not None,
        "stream_connected": coordinator.stream_connected,
        "stream_failures": coordinator.stream_failures,
        "snapshot": snapshot,
    }
