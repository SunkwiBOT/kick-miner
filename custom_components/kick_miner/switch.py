from __future__ import annotations

from collections.abc import Callable, Iterable
from functools import partial
from typing import Any

from homeassistant.components.switch import SwitchEntity
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .api import AccountSnapshot
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator
from .entity import KickMinerAccountEntity, add_account_entities

PARALLEL_UPDATES = 1


async def async_setup_entry(
    hass: HomeAssistant,
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    coordinator = entry.runtime_data

    if not coordinator.can_control:
        return

    def build(account: AccountSnapshot) -> Iterable[tuple[str, Callable[[], Entity]]]:
        yield "mining", partial(MiningSwitch, coordinator, account)

    add_account_entities(entry, async_add_entities, build)


class MiningSwitch(KickMinerAccountEntity, SwitchEntity):
    _attr_translation_key = "mining"

    def __init__(self, coordinator: KickMinerCoordinator, account: AccountSnapshot) -> None:
        super().__init__(coordinator, account, "mining")

    @property
    def is_on(self) -> bool:
        settings = self.account["settings"]

        return settings["enabled"] and "paused_until" not in settings

    async def async_turn_on(self, **kwargs: Any) -> None:
        await self.coordinator.async_resume(self.account_id)

    async def async_turn_off(self, **kwargs: Any) -> None:
        await self.coordinator.async_pause(self.account_id, None)
