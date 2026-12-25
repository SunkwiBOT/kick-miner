from __future__ import annotations

from collections.abc import Callable, Iterable
from typing import Any

from homeassistant.components.binary_sensor import BinarySensorDeviceClass, BinarySensorEntity
from homeassistant.const import EntityCategory
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .api import AccountSnapshot
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator
from .entity import KickMinerAccountEntity, KickMinerEntity, add_account_entities

PARALLEL_UPDATES = 0

VAULT_PASSPHRASE = "PASSPHRASE"


async def async_setup_entry(
    hass: HomeAssistant,
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    coordinator = entry.runtime_data

    def build(account: AccountSnapshot) -> Iterable[tuple[str, Callable[[], Entity]]]:
        yield "problem", lambda: ProblemSensor(coordinator, account, "problem")

    async_add_entities([VaultSensor(coordinator)])
    add_account_entities(entry, async_add_entities, build)


class VaultSensor(KickMinerEntity, BinarySensorEntity):
    _attr_translation_key = "vault"
    _attr_device_class = BinarySensorDeviceClass.LOCK

    def __init__(self, coordinator: KickMinerCoordinator) -> None:
        super().__init__(coordinator, "vault")
        # ! Only an app password can lock the miner: with the key file, it is
        # always open.
        self._attr_entity_registry_enabled_default = (
            coordinator.data["vault"]["mode"] == VAULT_PASSPHRASE
        )

    @property
    def is_on(self) -> bool:
        return self.coordinator.data["vault"]["unlocked"]


class ProblemSensor(KickMinerAccountEntity, BinarySensorEntity):
    _attr_translation_key = "problem"
    _attr_device_class = BinarySensorDeviceClass.PROBLEM
    _attr_entity_category = EntityCategory.DIAGNOSTIC

    @property
    def is_on(self) -> bool:
        return "problem" in self.account

    @property
    def extra_state_attributes(self) -> dict[str, Any]:
        problem = self.account.get("problem")

        failing = self.account.get("failing_read")

        return {
            "code": problem.lower() if problem else None,
            "reading": failing["read"].lower() if failing else None,
            "since": failing["since"] if failing else None,
            "last_try": failing["tried_at"] if failing else None,
            "next_try": failing["next_try_at"] if failing else None,
        }
