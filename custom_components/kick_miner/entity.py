from __future__ import annotations

from collections.abc import Callable, Iterable

from homeassistant.core import callback
from homeassistant.helpers.device_registry import DeviceInfo
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback
from homeassistant.helpers.update_coordinator import CoordinatorEntity

from .api import AccountSnapshot
from .const import ACCOUNT_MANUFACTURER, ACCOUNT_MODEL, DOMAIN
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator


class KickMinerEntity(CoordinatorEntity[KickMinerCoordinator]):
    _attr_has_entity_name = True

    def __init__(self, coordinator: KickMinerCoordinator, key: str) -> None:
        super().__init__(coordinator)
        entry = coordinator.config_entry
        self._attr_unique_id = f"{entry.entry_id}_{key}"
        self._attr_device_info = DeviceInfo(identifiers={(DOMAIN, entry.entry_id)})


class KickMinerAccountEntity(CoordinatorEntity[KickMinerCoordinator]):
    _attr_has_entity_name = True

    def __init__(
        self, coordinator: KickMinerCoordinator, account: AccountSnapshot, key: str
    ) -> None:
        super().__init__(coordinator)
        entry_id = coordinator.config_entry.entry_id
        self.account_id = account["id"]
        self._attr_unique_id = f"{entry_id}_{self.account_id}_{key}"
        self._attr_device_info = DeviceInfo(
            identifiers={(DOMAIN, self.account_id)},
            name=account["display_name"],
            manufacturer=ACCOUNT_MANUFACTURER,
            model=ACCOUNT_MODEL,
            configuration_url=f"https://kick.com/{account['login']}",
            via_device_id=coordinator.miner_device_id,
        )

    @property
    def account(self) -> AccountSnapshot:
        return self.coordinator.accounts[self.account_id]

    @property
    def available(self) -> bool:
        return super().available and self.account_id in self.coordinator.accounts


def add_account_entities(
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
    build: Callable[[AccountSnapshot], Iterable[tuple[str, Callable[[], Entity]]]],
) -> None:
    # ! Accounts added to the miner after setup get their entities as they
    # appear in a snapshot, without a reload.
    coordinator = entry.runtime_data
    known: set[tuple[str, str]] = set()

    @callback
    def add_new() -> None:
        entities = []

        for account in coordinator.exposed_accounts():
            for key, create in build(account):
                if (account["id"], key) not in known:
                    known.add((account["id"], key))
                    entities.append(create())

        if entities:
            async_add_entities(entities)

    add_new()
    entry.async_on_unload(coordinator.async_add_listener(add_new))
