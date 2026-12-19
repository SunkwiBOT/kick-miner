from __future__ import annotations

from typing import Any

from homeassistant.components.diagnostics import async_redact_data
from homeassistant.const import CONF_API_TOKEN, CONF_URL
from homeassistant.core import HomeAssistant

from .coordinator import KickMinerConfigEntry

TO_REDACT = {
    CONF_API_TOKEN,
    CONF_URL,
    "login",
    "display_name",
    "avatar_url",
    "account_login",
    "account_name",
    "account_avatar",
    "proxy",
    "default_proxy",
    "account_proxy",
    "notifications",
    "site_account",
    "kick_login",
    "import",
    "import_default_patch",
}


async def async_get_config_entry_diagnostics(
    hass: HomeAssistant, entry: KickMinerConfigEntry
) -> dict[str, Any]:
    coordinator = entry.runtime_data

    return {
        "entry": async_redact_data(
            {"data": dict(entry.data), "options": dict(entry.options)}, TO_REDACT
        ),
        "can_control": coordinator.can_control,
        "reads_catalogue": coordinator.campaigns is not None,
        "reads_stats": coordinator.drops_today is not None,
        "stream_connected": coordinator.stream_connected,
        "stream_failures": coordinator.stream_failures,
        "snapshot": async_redact_data(coordinator.data, TO_REDACT),
    }
