from __future__ import annotations

from collections.abc import Callable, Coroutine, Iterable
from dataclasses import dataclass
from functools import partial
from typing import Any

from homeassistant.components.button import ButtonEntity, ButtonEntityDescription
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .api import AccountSnapshot
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator
from .entity import KickMinerAccountEntity, add_account_entities

PARALLEL_UPDATES = 1


@dataclass(frozen=True, kw_only=True)
class AccountButtonDescription(ButtonEntityDescription):
    press_fn: Callable[[KickMinerCoordinator, str], Coroutine[Any, Any, Any]]
    exists_fn: Callable[[KickMinerCoordinator], bool] = lambda _: True


ACCOUNT_BUTTONS: tuple[AccountButtonDescription, ...] = (
    AccountButtonDescription(
        key="refresh",
        translation_key="refresh",
        press_fn=lambda coordinator, account_id: coordinator.async_refresh_account(account_id),
    ),
    AccountButtonDescription(
        key="claim_drops",
        translation_key="claim_drops",
        press_fn=lambda coordinator, account_id: coordinator.async_claim_drops(account_id),
    ),
)


async def async_setup_entry(
    hass: HomeAssistant,
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    coordinator = entry.runtime_data

    if not coordinator.can_control:
        return

    descriptions = [
        description for description in ACCOUNT_BUTTONS if description.exists_fn(coordinator)
    ]

    def build(account: AccountSnapshot) -> Iterable[tuple[str, Callable[[], Entity]]]:
        for description in descriptions:
            yield description.key, partial(AccountButton, coordinator, account, description)

    add_account_entities(entry, async_add_entities, build)


class AccountButton(KickMinerAccountEntity, ButtonEntity):
    entity_description: AccountButtonDescription

    def __init__(
        self,
        coordinator: KickMinerCoordinator,
        account: AccountSnapshot,
        description: AccountButtonDescription,
    ) -> None:
        super().__init__(coordinator, account, description.key)
        self.entity_description = description

    async def async_press(self) -> None:
        await self.entity_description.press_fn(self.coordinator, self.account_id)
