from __future__ import annotations

from collections.abc import Callable, Iterable
from dataclasses import dataclass
from functools import partial
from typing import Any

from homeassistant.components.sensor import (
    SensorDeviceClass,
    SensorEntity,
    SensorEntityDescription,
    SensorStateClass,
)
from homeassistant.const import PERCENTAGE, UnitOfTime
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback
from homeassistant.helpers.typing import StateType

from .api import AccountSnapshot, DropProgressView, QueueItem, SlotView, StreamerView
from .const import CONF_POINTS_CHANNELS
from .coordinator import (
    STATUS_MINING,
    KickMinerConfigEntry,
    KickMinerCoordinator,
)
from .entity import KickMinerAccountEntity, KickMinerEntity, add_account_entities

PARALLEL_UPDATES = 0

CHANNEL_POINTS_KEY = "points_"

ACCOUNT_STATUSES = ["starting", "mining", "idle", "paused", "login_required"]


def _first_slot(account: AccountSnapshot) -> SlotView | None:
    return account["slots"][0] if account["slots"] else None


def _drop(account: AccountSnapshot) -> DropProgressView | None:
    return next((slot["drop"] for slot in account["slots"] if "drop" in slot), None)


def _watched_channel(account: AccountSnapshot) -> str | None:
    slot = _first_slot(account)

    return slot["channel"]["display_name"] if slot else None


def _watched_avatar(account: AccountSnapshot) -> str | None:
    slot = _first_slot(account)

    return slot["channel"].get("avatar_url") if slot else None


def _watched_channels(account: AccountSnapshot) -> dict[str, Any]:
    return {
        "channels": [
            {
                "login": slot["channel"]["login"],
                "name": slot["channel"]["display_name"],
                "category": category["name"]
                if (category := slot["channel"].get("category"))
                else None,
                "viewers": slot["channel"].get("viewers"),
                "mining": slot["miner"].lower(),
            }
            for slot in account["slots"]
        ]
    }


def _category(account: AccountSnapshot) -> str | None:
    if (drop := _drop(account)) is not None:
        return drop["category"]

    slot = _first_slot(account)
    category = slot["channel"].get("category") if slot else None

    return category["name"] if category else None


def _points(account: AccountSnapshot) -> int:
    return sum(streamer["points"]["balance"] for streamer in account["streamers"])


def _drop_progress(account: AccountSnapshot) -> float | None:
    drop = _drop(account)

    if drop is None or drop["required_minutes"] <= 0:
        return None

    return round(min(drop["current_minutes"] / drop["required_minutes"], 1) * 100, 1)


def _drop_campaign(account: AccountSnapshot) -> str | None:
    drop = _drop(account)

    return drop["campaign_name"] if drop else None


def _drop_campaign_attributes(account: AccountSnapshot) -> dict[str, Any] | None:
    drop = _drop(account)

    if drop is None:
        return None

    return {
        "campaign_id": drop["campaign_id"],
        "category": drop["category"],
        "drop": drop["drop_name"],
        "image": drop.get("image_url"),
    }


def _drop_progress_attributes(account: AccountSnapshot) -> dict[str, Any] | None:
    drop = _drop(account)

    if drop is None:
        return None

    return {
        "drop": drop["drop_name"],
        "current_minutes": drop["current_minutes"],
        "required_minutes": drop["required_minutes"],
    }


def _drop_name(account: AccountSnapshot) -> str | None:
    drop = _drop(account)

    return drop["drop_name"] if drop else None


def _drop_image(account: AccountSnapshot) -> str | None:
    drop = _drop(account)

    return drop.get("image_url") if drop else None


def _drop_remaining(account: AccountSnapshot) -> int | None:
    drop = _drop(account)

    return max(drop["required_minutes"] - drop["current_minutes"], 0) if drop else None


def _level_progress(account: AccountSnapshot) -> float | None:
    gamification = account["gamification"]
    progress = gamification.get("progress_xp")
    remaining = gamification.get("xp_to_next_level")

    if progress is None or remaining is None or progress + remaining <= 0:
        return None

    return round(progress / (progress + remaining) * 100, 1)


@dataclass(frozen=True, kw_only=True)
class AccountSensorDescription(SensorEntityDescription):
    value_fn: Callable[[KickMinerCoordinator, AccountSnapshot], StateType]
    picture_fn: Callable[[AccountSnapshot], str | None] = lambda _: None
    attributes_fn: Callable[[KickMinerCoordinator, AccountSnapshot], dict[str, Any] | None] = (
        lambda _, __: None
    )
    exists_fn: Callable[[KickMinerCoordinator], bool] = lambda _: True


def _next_item(account: AccountSnapshot) -> QueueItem | None:
    current = {slot["drop"]["campaign_id"] for slot in account["slots"] if "drop" in slot}

    return next((item for item in account["queue"] if item["campaign_id"] not in current), None)


def _next_campaign(coordinator: KickMinerCoordinator, account: AccountSnapshot) -> str | None:
    if (item := _next_item(account)) is None:
        return None

    campaign = (coordinator.campaigns or {}).get(item["campaign_id"])

    return item.get("name") or (campaign["name"] if campaign else item["campaign_id"])


def _next_campaign_attributes(
    coordinator: KickMinerCoordinator, account: AccountSnapshot
) -> dict[str, Any] | None:
    if (item := _next_item(account)) is None:
        return None

    campaign = (coordinator.campaigns or {}).get(item["campaign_id"])

    return {
        "campaign_id": item["campaign_id"],
        "category": (category["name"] if (category := item.get("category")) else None)
        or (campaign["category"] if campaign else None),
        "reason": item["reason"].lower(),
        "remaining_minutes": item["remaining_minutes"],
        "live_channels": item["live_channels"],
        "starts_at": campaign["starts_at"] if campaign else None,
        "ends_at": item["ends_at"],
        "expected_start": item.get("expected_start"),
    }


def _drops_today(coordinator: KickMinerCoordinator, account: AccountSnapshot) -> int | None:
    return (coordinator.drops_today or {}).get(account["id"])


ACCOUNT_SENSORS: tuple[AccountSensorDescription, ...] = (
    AccountSensorDescription(
        key="status",
        translation_key="status",
        device_class=SensorDeviceClass.ENUM,
        options=ACCOUNT_STATUSES,
        value_fn=lambda _, account: account["status"].lower(),
    ),
    AccountSensorDescription(
        key="watched_channel",
        translation_key="watched_channel",
        value_fn=lambda _, account: _watched_channel(account),
        picture_fn=_watched_avatar,
        attributes_fn=lambda _, account: _watched_channels(account),
    ),
    AccountSensorDescription(
        key="category",
        translation_key="category",
        value_fn=lambda _, account: _category(account),
    ),
    AccountSensorDescription(
        key="points",
        translation_key="points",
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda _, account: _points(account),
    ),
    AccountSensorDescription(
        key="drop_campaign",
        translation_key="drop_campaign",
        value_fn=lambda _, account: _drop_campaign(account),
        picture_fn=_drop_image,
        attributes_fn=lambda _, account: _drop_campaign_attributes(account),
    ),
    AccountSensorDescription(
        key="drop",
        translation_key="drop",
        value_fn=lambda _, account: _drop_name(account),
    ),
    AccountSensorDescription(
        key="drop_progress",
        translation_key="drop_progress",
        native_unit_of_measurement=PERCENTAGE,
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda _, account: _drop_progress(account),
        attributes_fn=lambda _, account: _drop_progress_attributes(account),
    ),
    AccountSensorDescription(
        key="drop_remaining",
        translation_key="drop_remaining",
        device_class=SensorDeviceClass.DURATION,
        native_unit_of_measurement=UnitOfTime.MINUTES,
        value_fn=lambda _, account: _drop_remaining(account),
    ),
    AccountSensorDescription(
        key="next_campaign",
        translation_key="next_campaign",
        value_fn=_next_campaign,
        attributes_fn=_next_campaign_attributes,
    ),
    AccountSensorDescription(
        key="drops_claimed_today",
        translation_key="drops_claimed_today",
        state_class=SensorStateClass.TOTAL_INCREASING,
        value_fn=_drops_today,
        exists_fn=lambda coordinator: coordinator.drops_today is not None,
    ),
    AccountSensorDescription(
        key="claimable_drops",
        translation_key="claimable_drops",
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda coordinator, account: len(coordinator.claimable_drops(account)),
        attributes_fn=lambda coordinator, account: {"drops": coordinator.claimable_drops(account)},
    ),
    AccountSensorDescription(
        key="drops_needing_link",
        translation_key="drops_needing_link",
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda coordinator, account: len(coordinator.drops_needing_link(account)),
        attributes_fn=lambda coordinator, account: {
            "drops": coordinator.drops_needing_link(account)
        },
    ),
    AccountSensorDescription(
        key="streak",
        translation_key="streak",
        native_unit_of_measurement=UnitOfTime.DAYS,
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda _, account: account["gamification"].get("streak_days"),
    ),
    AccountSensorDescription(
        key="level",
        translation_key="level",
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda _, account: account["gamification"].get("level"),
        picture_fn=lambda account: account["gamification"].get("badge_image_url"),
    ),
    AccountSensorDescription(
        key="level_progress",
        translation_key="level_progress",
        native_unit_of_measurement=PERCENTAGE,
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda _, account: _level_progress(account),
    ),
)


async def async_setup_entry(
    hass: HomeAssistant,
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    coordinator = entry.runtime_data
    channels = set(entry.options.get(CONF_POINTS_CHANNELS, []))
    _remove_unpicked_channels(hass, entry, channels)
    descriptions = [
        description for description in ACCOUNT_SENSORS if description.exists_fn(coordinator)
    ]

    def build(account: AccountSnapshot) -> Iterable[tuple[str, Callable[[], Entity]]]:
        for description in descriptions:
            yield description.key, partial(AccountSensor, coordinator, account, description)

        for streamer in account["streamers"]:
            if streamer["login"] in channels:
                login = streamer["login"]
                yield (
                    f"{CHANNEL_POINTS_KEY}{login}",
                    partial(ChannelPointsSensor, coordinator, account, login),
                )

    async_add_entities([ActiveAccountsSensor(coordinator)])
    add_account_entities(entry, async_add_entities, build)


@callback
def _remove_unpicked_channels(
    hass: HomeAssistant, entry: KickMinerConfigEntry, channels: set[str]
) -> None:
    registry = er.async_get(hass)

    for entity in er.async_entries_for_config_entry(registry, entry.entry_id):
        # ! `<entry>_<account>_<key>`: an account's id is a number, a login may hold underscores.
        _, _, key = entity.unique_id.removeprefix(f"{entry.entry_id}_").partition("_")

        if (
            key.startswith(CHANNEL_POINTS_KEY)
            and key.removeprefix(CHANNEL_POINTS_KEY) not in channels
        ):
            registry.async_remove(entity.entity_id)


class ActiveAccountsSensor(KickMinerEntity, SensorEntity):
    _attr_translation_key = "active_accounts"
    _attr_state_class = SensorStateClass.MEASUREMENT

    def __init__(self, coordinator: KickMinerCoordinator) -> None:
        super().__init__(coordinator, "active_accounts")

    @property
    def native_value(self) -> int:
        return sum(
            account["status"] == STATUS_MINING for account in self.coordinator.accounts.values()
        )

    @property
    def extra_state_attributes(self) -> dict[str, Any]:
        return {"accounts": len(self.coordinator.accounts)}


class AccountSensor(KickMinerAccountEntity, SensorEntity):
    entity_description: AccountSensorDescription

    def __init__(
        self,
        coordinator: KickMinerCoordinator,
        account: AccountSnapshot,
        description: AccountSensorDescription,
    ) -> None:
        super().__init__(coordinator, account, description.key)
        self.entity_description = description

    @property
    def native_value(self) -> StateType:
        return self.entity_description.value_fn(self.coordinator, self.account)

    @property
    def entity_picture(self) -> str | None:
        return self.entity_description.picture_fn(self.account) if self.available else None

    @property
    def extra_state_attributes(self) -> dict[str, Any] | None:
        return self.entity_description.attributes_fn(self.coordinator, self.account)


class ChannelPointsSensor(KickMinerAccountEntity, SensorEntity):
    _attr_translation_key = "channel_points"
    _attr_state_class = SensorStateClass.MEASUREMENT

    def __init__(
        self, coordinator: KickMinerCoordinator, account: AccountSnapshot, login: str
    ) -> None:
        super().__init__(coordinator, account, f"{CHANNEL_POINTS_KEY}{login}")
        self._login = login
        streamer = next(s for s in account["streamers"] if s["login"] == login)
        channel = streamer.get("channel")
        self._attr_translation_placeholders = {
            "channel": channel["display_name"] if channel else login
        }

    @property
    def available(self) -> bool:
        return super().available and any(
            streamer["login"] == self._login for streamer in self.account["streamers"]
        )

    @property
    def native_value(self) -> int:
        return self._streamer["points"]["balance"]

    @property
    def extra_state_attributes(self) -> dict[str, Any]:
        streamer = self._streamer
        points = streamer["points"]

        return {
            "channel": self._login,
            "earned_this_session": points["earned_session"],
            "subscribed": points["subscribed"],
            "watching": streamer["watching"],
            "paused_for_exclusion": streamer.get("paused") == "EXCLUDED",
            "live": channel["live"] if (channel := streamer.get("channel")) else None,
        }

    @property
    def _streamer(self) -> StreamerView:
        return next(
            streamer for streamer in self.account["streamers"] if streamer["login"] == self._login
        )
