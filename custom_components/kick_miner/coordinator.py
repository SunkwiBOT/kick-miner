from __future__ import annotations

import asyncio
from collections.abc import Iterable
from datetime import datetime, timedelta
import json
from typing import Any

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant, callback
from homeassistant.exceptions import (
    ConfigEntryAuthFailed,
    HomeAssistantError,
    ServiceValidationError,
)
from homeassistant.helpers import device_registry as dr, issue_registry as ir
from homeassistant.helpers.dispatcher import async_dispatcher_send
from homeassistant.helpers.event import async_track_time_change
from homeassistant.helpers.update_coordinator import DataUpdateCoordinator, UpdateFailed
from homeassistant.util import dt as dt_util

from .api import (
    SNAPSHOT_EVENT,
    AccountSnapshot,
    CampaignSummary,
    KickMinerApiDisabledError,
    KickMinerAuthError,
    KickMinerClient,
    KickMinerError,
    KickMinerLockedError,
    KickMinerPermissionError,
    KickMinerResponseError,
    MinerEvent,
    Snapshot,
    api_timestamp,
    snapshot_of,
)
from .const import (
    ATTR_ACCOUNT,
    ATTR_ACCOUNT_ID,
    ATTR_TYPE,
    CONF_EXCLUDED_ACCOUNTS,
    DOMAIN,
    EVENT_KICK_MINER,
    LOCAL_API_DISABLED,
    LOGGER,
    RECONCILE_INTERVAL,
    STREAM_BACKOFF_MAX,
    STREAM_BACKOFF_MIN,
    account_event_signal,
    event_type,
)

type KickMinerConfigEntry = ConfigEntry[KickMinerCoordinator]

STATUS_MINING = "MINING"
EVENT_DROP_CLAIMED = "DROP_CLAIMED"


class KickMinerCoordinator(DataUpdateCoordinator[Snapshot]):
    config_entry: KickMinerConfigEntry

    def __init__(
        self,
        hass: HomeAssistant,
        entry: KickMinerConfigEntry,
        client: KickMinerClient,
        miner_device_id: str,
    ) -> None:
        super().__init__(
            hass,
            LOGGER,
            config_entry=entry,
            name=DOMAIN,
            update_interval=RECONCILE_INTERVAL,
        )
        self.client = client
        self.miner_device_id = miner_device_id
        self.accounts: dict[str, AccountSnapshot] = {}
        self.can_control = False
        self.campaigns: dict[str, CampaignSummary] | None = {}
        self.drops_today: dict[str, int] | None = {}
        self.stream_connected = False
        self.stream_failures = 0
        self._catalog_updated_at: str | None = None

    @property
    def excluded_accounts(self) -> set[str]:
        return set(self.config_entry.options.get(CONF_EXCLUDED_ACCOUNTS, []))

    def exposed_accounts(self) -> Iterable[AccountSnapshot]:
        excluded = self.excluded_accounts

        return (account for account in self.accounts.values() if account["id"] not in excluded)

    def device_identifiers(self) -> set[tuple[str, str]]:
        entry_id = self.config_entry.entry_id

        return {(DOMAIN, entry_id)} | {
            (DOMAIN, account["id"]) for account in self.exposed_accounts()
        }

    def claimable_drops(self, account: AccountSnapshot) -> list[dict[str, Any]]:
        # ! The miner already requires progress to reach a Drop's required
        # minutes before calling it claimable (Kick gives every Drop its
        # claim id from the start, so `instance_id` alone was no proof).
        # A campaign whose game is not linked still waits for the link, as
        # on the dashboard.
        campaigns = self.campaigns or {}
        claimable: list[dict[str, Any]] = []

        for progress in account["progress"]:
            if progress.get("linked") is False:
                continue

            campaign = campaigns.get(progress["id"])
            claimable.extend(
                {
                    "drop_id": drop["id"],
                    "instance_id": drop["instance_id"],
                    "name": campaign["drop_names"].get(drop["id"]) if campaign else None,
                    "campaign": campaign["name"] if campaign else None,
                }
                for drop in progress["drops"]
                if drop["claimable"] and "instance_id" in drop
            )

        return claimable

    def drops_needing_link(self, account: AccountSnapshot) -> list[dict[str, Any]]:
        # ! Watched to the end, but Kick gives them only once the game account is linked.
        campaigns = self.campaigns or {}
        waiting: list[dict[str, Any]] = []

        for progress in account["progress"]:
            if progress.get("linked") is not False:
                continue

            campaign = campaigns.get(progress["id"])
            waiting.extend(
                {
                    "drop_id": drop["id"],
                    "name": campaign["drop_names"].get(drop["id"]) if campaign else None,
                    "campaign": campaign["name"] if campaign else None,
                    "category": campaign["category"] if campaign else None,
                    "link_url": campaign["link_url"] if campaign else None,
                }
                for drop in progress["drops"]
                if drop["claimable"]
            )

        return waiting

    @property
    def _api_disabled_issue_id(self) -> str:
        return f"{LOCAL_API_DISABLED}_{self.config_entry.entry_id}"

    # ! A repair names the switch to turn back on; it clears itself once the miner answers.
    def _api_disabled(self) -> UpdateFailed:
        ir.async_create_issue(
            self.hass,
            DOMAIN,
            self._api_disabled_issue_id,
            is_fixable=False,
            severity=ir.IssueSeverity.ERROR,
            translation_key=LOCAL_API_DISABLED,
        )

        return UpdateFailed(translation_domain=DOMAIN, translation_key=LOCAL_API_DISABLED)

    async def _async_setup(self) -> None:
        try:
            self.can_control = await self.client.can_control()
        except KickMinerAuthError as error:
            raise ConfigEntryAuthFailed(
                translation_domain=DOMAIN, translation_key="invalid_auth"
            ) from error
        except KickMinerApiDisabledError as error:
            raise self._api_disabled() from error
        except KickMinerError as error:
            raise UpdateFailed(
                translation_domain=DOMAIN,
                translation_key="cannot_connect",
                translation_placeholders={"error": str(error)},
            ) from error

    async def _async_update_data(self) -> Snapshot:
        try:
            snapshot = await self.client.snapshot()
        except KickMinerAuthError as error:
            raise ConfigEntryAuthFailed(
                translation_domain=DOMAIN, translation_key="invalid_auth"
            ) from error
        except KickMinerApiDisabledError as error:
            raise self._api_disabled() from error
        except KickMinerError as error:
            raise UpdateFailed(
                translation_domain=DOMAIN,
                translation_key="cannot_connect",
                translation_placeholders={"error": str(error)},
            ) from error

        ir.async_delete_issue(self.hass, DOMAIN, self._api_disabled_issue_id)

        await self._load_extras(*self._take(snapshot))

        return snapshot

    def _take(self, snapshot: Snapshot) -> tuple[list[str], bool]:
        known = self.accounts.keys()
        self.accounts = {account["id"]: account for account in snapshot["accounts"]}
        new = [account_id for account_id in self.accounts if account_id not in known]
        updated_at = snapshot["catalog"].get("updated_at")
        catalog_changed = self.campaigns is not None and updated_at != self._catalog_updated_at
        self._catalog_updated_at = updated_at

        return new, catalog_changed

    async def _load_extras(self, account_ids: list[str], catalog_changed: bool) -> None:
        if catalog_changed:
            await self._load_campaigns()

        await self._load_drops(account_ids)

    async def _load_campaigns(self) -> None:
        try:
            self.campaigns = await self.client.campaigns()
        except KickMinerPermissionError:
            self.campaigns = None
        except KickMinerError as error:
            LOGGER.debug("Drops catalogue not read: %s", error)
            return

        self.async_update_listeners()

    @callback
    def _refresh_drops(self, account_ids: Iterable[str]) -> None:
        self.config_entry.async_create_background_task(
            self.hass, self._load_drops(list(account_ids)), f"{DOMAIN} drops today"
        )

    async def _load_drops(self, account_ids: list[str]) -> None:
        if self.drops_today is None or not account_ids:
            return

        since = dt_util.start_of_local_day()
        now = dt_util.utcnow()

        for account_id in account_ids:
            try:
                self.drops_today[account_id] = await self.client.drops_claimed(
                    account_id, since, now
                )
            except KickMinerPermissionError:
                self.drops_today = None
                break
            except KickMinerError as error:
                LOGGER.debug("Drops claimed today not read: %s", error)
                return

        self.async_update_listeners()

    @callback
    def _midnight(self, _: datetime) -> None:
        self._refresh_drops(self.accounts)

    @callback
    def async_start(self) -> None:
        entry = self.config_entry
        entry.async_create_background_task(self.hass, self._stream(), f"{DOMAIN} event stream")
        entry.async_on_unload(
            async_track_time_change(
                self.hass,
                self._midnight,
                hour=0,
                minute=0,
                second=0,
            )
        )

    async def _stream(self) -> None:
        backoff = STREAM_BACKOFF_MIN

        while True:
            try:
                async for message in self.client.stream():
                    if message.event == SNAPSHOT_EVENT:
                        snapshot = snapshot_of(json.loads(message.data))

                        if not self.stream_connected:
                            self._stream_back()
                            backoff = STREAM_BACKOFF_MIN

                        new, catalog_changed = self._take(snapshot)

                        if new or catalog_changed:
                            self.config_entry.async_create_background_task(
                                self.hass,
                                self._load_extras(new, catalog_changed),
                                f"{DOMAIN} extras",
                            )

                        self.async_set_updated_data(snapshot)
                    else:
                        self._fire(json.loads(message.data))
            except KickMinerAuthError, KickMinerPermissionError:
                self.stream_connected = False
                self.config_entry.async_start_reauth(self.hass)
                return
            except (KickMinerError, ValueError) as error:
                self._stream_lost(str(error))
            else:
                self._stream_lost("the miner closed the stream")

            await self.async_request_refresh()
            await asyncio.sleep(backoff)
            backoff = min(backoff * 2, STREAM_BACKOFF_MAX)

    def _stream_back(self) -> None:
        if self.stream_failures:
            LOGGER.info("Kick Miner event stream at %s is back", self.client.url)
            # ! No journal entry is replayed on reconnect: a claim made while
            # the stream was down only shows in the stats.
            self._refresh_drops(self.accounts)

        self.stream_connected = True
        self.stream_failures = 0

    def _stream_lost(self, reason: str) -> None:
        if self.stream_connected:
            LOGGER.info(
                "Kick Miner event stream at %s lost (%s), reconnecting", self.client.url, reason
            )

        self.stream_connected = False
        self.stream_failures += 1

    @callback
    def _fire(self, event: MinerEvent) -> None:
        kind = event["kind"]
        account_id = event["account_id"]

        if kind == EVENT_DROP_CLAIMED and self.drops_today is not None:
            self._refresh_drops([account_id])

        fired_type = event_type(kind, event["context"])

        if fired_type is None or account_id in self.excluded_accounts:
            return

        data: dict[str, Any] = {
            **event["context"],
            ATTR_TYPE: fired_type,
            ATTR_ACCOUNT_ID: account_id,
            ATTR_ACCOUNT: event["account_login"],
            "title": event["title"],
            "at": event["at"],
        }

        if "detail" in event:
            data["detail"] = event["detail"]

        device = dr.async_get(self.hass).async_get_device_by_identifier(
            (DOMAIN, account_id), self.config_entry.entry_id
        )

        if device is not None:
            data["device_id"] = device.id

        self.hass.bus.async_fire(EVENT_KICK_MINER, data)
        async_dispatcher_send(
            self.hass,
            account_event_signal(self.config_entry.entry_id, account_id),
            fired_type,
            {
                key: value
                for key, value in data.items()
                if key not in (ATTR_TYPE, ATTR_ACCOUNT_ID, ATTR_ACCOUNT, "device_id")
            },
        )

    def account(self, account_id: str) -> AccountSnapshot:
        if (account := self.accounts.get(account_id)) is None:
            raise ServiceValidationError(
                translation_domain=DOMAIN, translation_key="unknown_account"
            )

        return account

    async def async_command(self, command: str, **fields: Any) -> None:
        if not self.can_control:
            raise ServiceValidationError(
                translation_domain=DOMAIN, translation_key="control_not_allowed"
            )

        try:
            await self.client.command(command, **fields)
        except KickMinerPermissionError as error:
            raise HomeAssistantError(
                translation_domain=DOMAIN, translation_key="missing_permission"
            ) from error
        except KickMinerLockedError as error:
            raise HomeAssistantError(
                translation_domain=DOMAIN, translation_key="vault_locked"
            ) from error
        except KickMinerAuthError as error:
            self.config_entry.async_start_reauth(self.hass)
            raise HomeAssistantError(
                translation_domain=DOMAIN, translation_key="invalid_auth"
            ) from error
        except KickMinerResponseError as error:
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key="command_failed",
                translation_placeholders={"code": error.code or str(error.status)},
            ) from error
        except KickMinerError as error:
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key="cannot_connect",
                translation_placeholders={"error": str(error)},
            ) from error

    async def async_set_enabled(self, account_id: str, enabled: bool) -> None:
        self.account(account_id)
        await self.async_command(
            "SET_ACCOUNT_MINING_ENABLED", account_id=account_id, enabled=enabled
        )

    async def async_pause(self, account_id: str, duration: timedelta | None) -> None:
        if duration is None:
            await self.async_set_enabled(account_id, False)
            return

        await self.async_command(
            "PAUSE_ACCOUNT",
            account_id=account_id,
            until=api_timestamp(dt_util.utcnow() + duration),
        )

    async def async_resume(self, account_id: str) -> None:
        settings = self.account(account_id)["settings"]

        if not settings["enabled"]:
            await self.async_set_enabled(account_id, True)

        # ! Without `until`, the command clears the account's timed pause.
        if "paused_until" in settings:
            await self.async_command("PAUSE_ACCOUNT", account_id=account_id)

    async def async_refresh_account(self, account_id: str) -> None:
        self.account(account_id)
        await self.async_command("REFRESH_ACCOUNT", account_id=account_id)

    async def async_claim_drops(self, account_id: str, drop_id: str | None = None) -> int:
        waiting = [
            drop
            for drop in self.claimable_drops(self.account(account_id))
            if drop_id is None or drop["drop_id"] == drop_id
        ]

        if not waiting:
            raise ServiceValidationError(
                translation_domain=DOMAIN, translation_key="nothing_to_claim"
            )

        for drop in waiting:
            await self.async_command(
                "CLAIM_DROP", account_id=account_id, drop_instance_id=drop["instance_id"]
            )

        return len(waiting)
