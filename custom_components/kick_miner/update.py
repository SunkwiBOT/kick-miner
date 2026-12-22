from __future__ import annotations

from homeassistant.components.update import UpdateEntity, UpdateEntityFeature
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .const import INSTALL_KIND_HOME_ASSISTANT, MINER_MODEL, RELEASES_URL
from .coordinator import KickMinerConfigEntry, KickMinerCoordinator
from .entity import KickMinerEntity

PARALLEL_UPDATES = 0

SUMMARY_MAX_CHARS = 255


async def async_setup_entry(
    hass: HomeAssistant,
    entry: KickMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up the update entity, unless Home Assistant updates the miner as its app."""
    coordinator = entry.runtime_data

    # ! The Supervisor already shows and installs the app's updates.
    if coordinator.data.get("install_kind") == INSTALL_KIND_HOME_ASSISTANT:
        return

    async_add_entities([MinerUpdate(coordinator)])


class MinerUpdate(KickMinerEntity, UpdateEntity):
    # ! No install: the miner updates itself only from its own window or
    # image, never through its API.
    _attr_supported_features = UpdateEntityFeature.RELEASE_NOTES
    _attr_name = None
    _attr_title = MINER_MODEL

    def __init__(self, coordinator: KickMinerCoordinator) -> None:
        super().__init__(coordinator, "update")

    @property
    def installed_version(self) -> str:
        return self.coordinator.data["version"]

    @property
    def latest_version(self) -> str:
        update = self.coordinator.data.get("update_available")

        return update["version"] if update else self.installed_version

    @property
    def release_url(self) -> str:
        return f"{RELEASES_URL}/tag/v{self.latest_version}"

    @property
    def release_summary(self) -> str | None:
        update = self.coordinator.data.get("update_available")

        if not update or not update["notes"]:
            return None

        return update["notes"][0]["notes"][:SUMMARY_MAX_CHARS]

    async def async_release_notes(self) -> str | None:
        update = self.coordinator.data.get("update_available")

        if not update:
            return None

        return "\n\n".join(
            f"## {notes['version']}\n\n{notes['notes']}" for notes in update["notes"]
        )
