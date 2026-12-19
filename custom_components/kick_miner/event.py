from __future__ import annotations

from collections.abc import Callable, Iterable
from typing import Any

from homeassistant.components.event import EventEntity
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers.dispatcher import async_dispatcher_connect
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .api import AccountSnapshot
from .const import EVENT_TYPES, account_event_signal
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator
from .entity import KickMinerAccountEntity, add_account_entities

PARALLEL_UPDATES = 0


async def async_setup_entry(
    hass: HomeAssistant,
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    coordinator = entry.runtime_data

    def build(account: AccountSnapshot) -> Iterable[tuple[str, Callable[[], Entity]]]:
        yield "events", lambda: AccountEventEntity(coordinator, account)

    add_account_entities(entry, async_add_entities, build)


class AccountEventEntity(KickMinerAccountEntity, EventEntity):
    _attr_translation_key = "events"

    def __init__(self, coordinator: KickMinerCoordinator, account: AccountSnapshot) -> None:
        super().__init__(coordinator, account, "events")
        self._attr_event_types = list(EVENT_TYPES)

    async def async_added_to_hass(self) -> None:
        await super().async_added_to_hass()
        self.async_on_remove(
            async_dispatcher_connect(
                self.hass,
                account_event_signal(self.coordinator.config_entry.entry_id, self.account_id),
                self._handle_journal_event,
            )
        )

    @callback
    def _handle_journal_event(self, event_type: str, attributes: dict[str, Any]) -> None:
        self._trigger_event(event_type, attributes)
        self.async_write_ha_state()
