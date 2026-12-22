from __future__ import annotations

from homeassistant.const import CONF_API_TOKEN, CONF_URL, Platform
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import (
    config_validation as cv,
    device_registry as dr,
    issue_registry as ir,
)
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.typing import ConfigType

from .api import KickMinerClient
from .const import (
    DOMAIN,
    LOCAL_API_DISABLED,
    LOGIN_REQUIRED_STATUS,
    MINER_MANUFACTURER,
    MINER_MODEL,
    READ_ONLY_TOKEN_ISSUE,
    login_required_issue_id,
    uses_discovery_token,
)
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator
from .services import async_setup_services
from .sidebar import async_setup_sidebar_icon

PLATFORMS = [
    Platform.BINARY_SENSOR,
    Platform.BUTTON,
    Platform.EVENT,
    Platform.SENSOR,
    Platform.SWITCH,
    Platform.UPDATE,
]

CONFIG_SCHEMA = cv.config_entry_only_config_schema(DOMAIN)


async def async_setup(hass: HomeAssistant, config: ConfigType) -> bool:
    async_setup_services(hass)
    await async_setup_sidebar_icon(hass)

    return True


async def async_setup_entry(hass: HomeAssistant, entry: KickMinerConfigEntry) -> bool:
    client = KickMinerClient(
        async_get_clientsession(hass), entry.data[CONF_URL], entry.data[CONF_API_TOKEN]
    )
    miner = dr.async_get(hass).async_get_or_create(
        config_entry_id=entry.entry_id,
        identifiers={(DOMAIN, entry.entry_id)},
        name=entry.title,
        manufacturer=MINER_MANUFACTURER,
        model=MINER_MODEL,
        configuration_url=client.url,
    )
    coordinator = KickMinerCoordinator(hass, entry, client, miner.id)

    await coordinator.async_config_entry_first_refresh()
    _sync_read_only_issue(hass, entry, coordinator)

    entry.runtime_data = coordinator
    _sync_devices(hass, coordinator)
    entry.async_on_unload(coordinator.async_add_listener(lambda: _sync_devices(hass, coordinator)))

    await hass.config_entries.async_forward_entry_setups(entry, PLATFORMS)
    coordinator.async_start()

    return True


async def async_unload_entry(hass: HomeAssistant, entry: KickMinerConfigEntry) -> bool:
    return await hass.config_entries.async_unload_platforms(entry, PLATFORMS)


async def async_remove_entry(hass: HomeAssistant, entry: KickMinerConfigEntry) -> None:
    # ! This pinned Home Assistant version's `async_create_issue` has no
    # `config_entry_id` to link an issue to its entry (added later, see
    # `contributors.home-assistant.io/blog/2026/10/28/issue-registry-refresh/`):
    # cleared by hand instead, so a removed entry's issues do not linger.
    registry = ir.async_get(hass)
    login_required_prefix = f"login_required_{entry.entry_id}_"
    own_issue_ids = {
        f"{READ_ONLY_TOKEN_ISSUE}_{entry.entry_id}",
        f"{LOCAL_API_DISABLED}_{entry.entry_id}",
    }

    for domain, issue_id in list(registry.issues):
        if domain == DOMAIN and (
            issue_id in own_issue_ids or issue_id.startswith(login_required_prefix)
        ):
            ir.async_delete_issue(hass, DOMAIN, issue_id)


def _sync_read_only_issue(
    hass: HomeAssistant, entry: KickMinerConfigEntry, coordinator: KickMinerCoordinator
) -> None:
    issue_id = f"{READ_ONLY_TOKEN_ISSUE}_{entry.entry_id}"

    # ! The discovery token is read-only by design (the app creates it with
    # the Read only preset, and its card already says how to get a Control
    # one): only a token typed by hand warrants suggesting a wider one.
    if coordinator.can_control or uses_discovery_token(entry.data, entry.source):
        ir.async_delete_issue(hass, DOMAIN, issue_id)
        return

    ir.async_create_issue(
        hass,
        DOMAIN,
        issue_id,
        is_fixable=False,
        severity=ir.IssueSeverity.WARNING,
        translation_key=READ_ONLY_TOKEN_ISSUE,
        learn_more_url="https://github.com/SunkwiBOT/kick-miner/blob/main/docs/HOME-ASSISTANT.md#connect-it-to-kick-miner",
    )


@callback
def _sync_devices(hass: HomeAssistant, coordinator: KickMinerCoordinator) -> None:
    entry = coordinator.config_entry
    snapshot = coordinator.data
    registry = dr.async_get(hass)
    registry.async_update_device(coordinator.miner_device_id, sw_version=snapshot["version"])
    _sync_login_required_issues(hass, coordinator)

    # ! A locked miner hides its accounts: their devices are not stale then.
    if not snapshot["vault"]["unlocked"]:
        return

    expected = coordinator.device_identifiers()

    for device in dr.async_entries_for_config_entry(registry, entry.entry_id):
        if not device.identifiers & expected:
            registry.async_remove_device(device.id)


@callback
def _sync_login_required_issues(hass: HomeAssistant, coordinator: KickMinerCoordinator) -> None:
    entry = coordinator.config_entry
    prefix = f"login_required_{entry.entry_id}_"
    current: set[str] = set()

    for account in coordinator.exposed_accounts():
        if account["status"] != LOGIN_REQUIRED_STATUS:
            continue

        issue_id = login_required_issue_id(entry.entry_id, account["id"])
        current.add(issue_id)
        ir.async_create_issue(
            hass,
            DOMAIN,
            issue_id,
            is_fixable=False,
            severity=ir.IssueSeverity.WARNING,
            translation_key="login_required",
            translation_placeholders={"account": account["display_name"]},
        )

    registry = ir.async_get(hass)
    stale = [
        issue_id
        for (domain, issue_id) in registry.issues
        if domain == DOMAIN and issue_id.startswith(prefix) and issue_id not in current
    ]

    for issue_id in stale:
        ir.async_delete_issue(hass, DOMAIN, issue_id)


async def async_remove_config_entry_device(
    hass: HomeAssistant, entry: KickMinerConfigEntry, device: dr.DeviceEntry
) -> bool:
    return not device.identifiers & entry.runtime_data.device_identifiers()
