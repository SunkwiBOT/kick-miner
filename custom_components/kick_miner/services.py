from __future__ import annotations

from collections.abc import Awaitable, Callable
from datetime import timedelta

import probatio

from homeassistant.config_entries import ConfigEntryState
from homeassistant.const import ATTR_DEVICE_ID
from homeassistant.core import HomeAssistant, ServiceCall, callback
from homeassistant.exceptions import ServiceValidationError
from homeassistant.helpers import config_validation as cv, device_registry as dr

from .const import ATTR_DROP_ID, ATTR_DURATION, DOMAIN
from .coordinator import KickMinerCoordinator

SERVICE_PAUSE = "pause"
SERVICE_RESUME = "resume"
SERVICE_REFRESH = "refresh"
SERVICE_CLAIM_DROPS = "claim_drops"

DEVICES_SCHEMA = probatio.Schema(
    {probatio.Required(ATTR_DEVICE_ID): probatio.All(cv.ensure_list, [cv.string])}
)
PAUSE_SCHEMA = DEVICES_SCHEMA.extend(
    {probatio.Optional(ATTR_DURATION): probatio.All(cv.time_period, cv.positive_timedelta)}
)
CLAIM_SCHEMA = DEVICES_SCHEMA.extend({probatio.Optional(ATTR_DROP_ID): cv.string})

type AccountAction = Callable[[KickMinerCoordinator, str, ServiceCall], Awaitable[object]]


def _account(hass: HomeAssistant, device_id: str) -> tuple[KickMinerCoordinator, str]:
    if (
        (device := dr.async_get(hass).async_get(device_id, include_child_devices=False))
        and (entry := hass.config_entries.async_get_entry(device.config_entry_id))
        and entry.domain == DOMAIN
        and entry.state is ConfigEntryState.LOADED
    ):
        for domain, identifier in device.identifiers:
            if domain == DOMAIN and identifier != entry.entry_id:
                return entry.runtime_data, identifier

    raise ServiceValidationError(
        translation_domain=DOMAIN,
        translation_key="not_an_account",
        translation_placeholders={"device_id": device_id},
    )


def _register(
    hass: HomeAssistant, name: str, schema: probatio.Schema, action: AccountAction
) -> None:
    async def handle(call: ServiceCall) -> None:
        targets = [_account(hass, device_id) for device_id in call.data[ATTR_DEVICE_ID]]

        for coordinator, account_id in targets:
            await action(coordinator, account_id, call)

    hass.services.async_register(DOMAIN, name, handle, schema=schema)


async def _pause(coordinator: KickMinerCoordinator, account_id: str, call: ServiceCall) -> None:
    duration: timedelta | None = call.data.get(ATTR_DURATION)
    await coordinator.async_pause(account_id, duration)


@callback
def async_setup_services(hass: HomeAssistant) -> None:
    _register(hass, SERVICE_PAUSE, PAUSE_SCHEMA, _pause)
    _register(
        hass,
        SERVICE_RESUME,
        DEVICES_SCHEMA,
        lambda coordinator, account_id, _: coordinator.async_resume(account_id),
    )
    _register(
        hass,
        SERVICE_REFRESH,
        DEVICES_SCHEMA,
        lambda coordinator, account_id, _: coordinator.async_refresh_account(account_id),
    )
    _register(
        hass,
        SERVICE_CLAIM_DROPS,
        CLAIM_SCHEMA,
        lambda coordinator, account_id, call: coordinator.async_claim_drops(
            account_id, call.data.get(ATTR_DROP_ID)
        ),
    )
