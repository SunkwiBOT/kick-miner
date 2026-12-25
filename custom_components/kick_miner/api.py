from __future__ import annotations

from collections.abc import AsyncIterator
from dataclasses import dataclass
from datetime import UTC, datetime
from typing import Any, NotRequired, TypedDict

import aiohttp

SNAPSHOT_PATH = "/api/snapshot"
COMMAND_PATH = "/api/command"
AUTH_PATH = "/api/auth"
CATALOG_PATH = "/api/catalog"
HISTORY_STATS_PATH = "/api/history/stats"
EVENTS_PATH = "/api/local-api/events"

SNAPSHOT_EVENT = "snapshot"
MISSING_PERMISSION = "MISSING_PERMISSION"
VAULT_LOCKED = "VAULT_LOCKED"
NOT_FOUND = "NOT_FOUND"
# ! The permissions that let a token send commands (`COMMAND_PATH`).
WRITE_PERMISSIONS = frozenset({"ACCOUNTS_WRITE", "ADMIN"})

REQUEST_TIMEOUT = aiohttp.ClientTimeout(total=30)
# ! The stream sends an SSE comment every 15 s (axum's default keep-alive):
# a minute of silence is a dead connection.
STREAM_TIMEOUT = aiohttp.ClientTimeout(total=None, sock_connect=15, sock_read=60)
STREAM_EVENT_MAX_BYTES = 16 * 1024 * 1024


class Category(TypedDict):
    id: str
    name: str
    slug: NotRequired[str]


class Channel(TypedDict):
    id: str
    login: str
    display_name: str
    avatar_url: NotRequired[str]
    live: bool
    viewers: NotRequired[int]
    category: NotRequired[Category]


class PointsState(TypedDict):
    balance: int
    enabled: bool
    earned_session: int
    subscribed: bool


class DropProgressView(TypedDict):
    campaign_id: str
    campaign_name: str
    category: str
    drop_id: str
    drop_name: str
    current_minutes: int
    required_minutes: int
    image_url: NotRequired[str]


class SlotView(TypedDict):
    channel: Channel
    miner: str
    since: str
    drop: NotRequired[DropProgressView]
    points: NotRequired[PointsState]


class StreamerView(TypedDict):
    login: str
    channel: NotRequired[Channel]
    points: PointsState
    watching: bool
    paused: NotRequired[str]


class QueueItem(TypedDict):
    campaign_id: str
    name: NotRequired[str]
    category: NotRequired[Category]
    reason: str
    live_channels: int
    remaining_minutes: int
    ends_at: str
    linked: bool | None
    blocked: NotRequired[str]
    expected_start: NotRequired[str]


class DropState(TypedDict):
    id: str
    current_minutes: int
    instance_id: NotRequired[str]
    claimed: bool
    claimable: bool


class CampaignProgress(TypedDict):
    id: str
    linked: NotRequired[bool]
    in_inventory: bool
    drops: list[DropState]


class Gamification(TypedDict):
    level: NotRequired[int]
    progress_xp: NotRequired[int]
    xp_to_next_level: NotRequired[int]
    total_xp: NotRequired[int]
    badge_image_url: NotRequired[str]
    streak_days: NotRequired[int]


class AccountSettings(TypedDict):
    enabled: bool
    paused_until: NotRequired[str]


class FailingRead(TypedDict):
    read: str
    since: str
    tried_at: str
    next_try_at: str


class AccountSnapshot(TypedDict):
    id: str
    login: str
    display_name: str
    avatar_url: NotRequired[str]
    settings: AccountSettings
    status: str
    problem: NotRequired[str]
    failing_read: NotRequired[FailingRead]
    slots: list[SlotView]
    queue: list[QueueItem]
    streamers: list[StreamerView]
    progress: list[CampaignProgress]
    refused_claims: list[str]
    gamification: Gamification


class VersionNotes(TypedDict):
    version: str
    notes: str


class AvailableUpdate(TypedDict):
    version: str
    notes: list[VersionNotes]


class VaultStatus(TypedDict):
    mode: str
    unlocked: bool


class CatalogView(TypedDict):
    updated_at: NotRequired[str]


class Snapshot(TypedDict):
    version: str
    update_available: NotRequired[AvailableUpdate]
    accounts: list[AccountSnapshot]
    catalog: CatalogView
    vault: VaultStatus
    recent_events: list[MinerEvent]
    kick_login: dict[str, Any]


class MinerEvent(TypedDict):
    id: int
    at: str
    account_id: str
    account_login: str
    kind: str
    category: str
    title: str
    detail: NotRequired[str]
    context: dict[str, Any]


class CampaignSummary(TypedDict):
    name: str
    category: str
    required_minutes: dict[str, int]
    drop_names: dict[str, str]
    link_url: str | None
    starts_at: str | None


class KickMinerError(Exception):
    pass


class KickMinerConnectionError(KickMinerError):
    pass


class KickMinerAuthError(KickMinerError):
    pass


class KickMinerPermissionError(KickMinerError):
    pass


class KickMinerLockedError(KickMinerError):
    pass


class KickMinerApiDisabledError(KickMinerError):
    """The miner's local API is turned off: no route answers a token."""


class KickMinerResponseError(KickMinerError):
    def __init__(self, status: int, code: str | None) -> None:
        super().__init__(f"HTTP {status} {code or ''}".strip())
        self.status = status
        self.code = code


class NotKickMinerError(KickMinerError):
    pass


@dataclass(slots=True)
class StreamMessage:
    event: str
    data: str


def snapshot_of(payload: Any) -> Snapshot:
    snapshot = payload.get("snapshot") if isinstance(payload, dict) else None

    # ! The Twitch miner answers the same route with the same envelope:
    # the Kick sign-in state is what only a Kick Miner snapshot carries.
    if not isinstance(snapshot, dict) or "kick_login" not in snapshot:
        raise NotKickMinerError

    return snapshot  # type: ignore[return-value]


async def _error_code(response: aiohttp.ClientResponse) -> str | None:
    try:
        body = await response.json(content_type=None)
    except aiohttp.ClientError, ValueError:
        return None

    code = body.get("code") if isinstance(body, dict) else None

    return code if isinstance(code, str) else None


async def _raise_for_status(response: aiohttp.ClientResponse) -> None:
    if response.status < 400:
        return

    code = await _error_code(response)

    if response.status == 401:
        raise KickMinerAuthError
    if response.status == 403 and code == MISSING_PERMISSION:
        raise KickMinerPermissionError
    if response.status == 423 or code == VAULT_LOCKED:
        raise KickMinerLockedError
    # ! Every route the integration calls exists: not found means the local API is off.
    if response.status == 404 and code == NOT_FOUND:
        raise KickMinerApiDisabledError

    raise KickMinerResponseError(response.status, code)


class KickMinerClient:
    def __init__(self, session: aiohttp.ClientSession, url: str, token: str) -> None:
        self._session = session
        self._url = url.rstrip("/")
        self._headers = {"Authorization": f"Bearer {token}"}

    @property
    def url(self) -> str:
        return self._url

    async def _request(
        self,
        method: str,
        path: str,
        *,
        params: dict[str, str] | None = None,
        body: dict[str, Any] | None = None,
    ) -> Any:
        try:
            async with self._session.request(
                method,
                f"{self._url}{path}",
                headers=self._headers,
                params=params,
                json=body,
                timeout=REQUEST_TIMEOUT,
                allow_redirects=False,
            ) as response:
                await _raise_for_status(response)

                if response.status == 204:
                    return None

                return await response.json(content_type=None)
        except (aiohttp.ClientError, TimeoutError) as error:
            raise KickMinerConnectionError(str(error)) from error
        except ValueError as error:
            raise NotKickMinerError from error

    async def snapshot(self) -> Snapshot:
        return snapshot_of(await self._request("GET", SNAPSHOT_PATH))

    async def command(self, command: str, **fields: Any) -> None:
        await self._request("POST", COMMAND_PATH, body={"command": command, **fields})

    async def can_control(self) -> bool:
        auth = await self._request("GET", AUTH_PATH)

        return bool(WRITE_PERMISSIONS & set(auth["auth"].get("permissions", [])))

    async def campaigns(self) -> dict[str, CampaignSummary]:
        payload = await self._request("GET", CATALOG_PATH)

        return {
            campaign["id"]: CampaignSummary(
                name=campaign["name"],
                category=campaign["category"]["name"],
                required_minutes={
                    drop["id"]: drop["required_minutes"] for drop in campaign["drops"]
                },
                drop_names={
                    drop["id"]: drop["name"] for drop in campaign["drops"] if "name" in drop
                },
                link_url=campaign.get("connect_url"),
                starts_at=campaign.get("starts_at"),
            )
            for campaign in payload["campaigns"]
        }

    async def drops_claimed(self, account_id: str, since: datetime, until: datetime) -> int:
        start = api_timestamp(since)
        payload = await self._request(
            "GET",
            HISTORY_STATS_PATH,
            params={
                "account_ids": account_id,
                "since": start,
                "until": api_timestamp(until),
                "day_boundaries": start,
            },
        )

        return int(payload["drops_claimed_total"])

    async def stream(self) -> AsyncIterator[StreamMessage]:
        try:
            async with self._session.get(
                f"{self._url}{EVENTS_PATH}",
                headers={**self._headers, "Accept": "text/event-stream"},
                timeout=STREAM_TIMEOUT,
                allow_redirects=False,
            ) as response:
                await _raise_for_status(response)

                async for message in _messages(response.content):
                    yield message
        except (aiohttp.ClientError, TimeoutError) as error:
            raise KickMinerConnectionError(str(error)) from error


def api_timestamp(moment: datetime) -> str:
    return moment.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


async def _messages(content: aiohttp.StreamReader) -> AsyncIterator[StreamMessage]:
    # ! Lines are split by hand: a snapshot is one `data:` line that can
    # outgrow aiohttp's `readline` limit.
    buffer = bytearray()
    event = ""
    data: list[str] = []

    async for chunk in content.iter_any():
        buffer.extend(chunk)

        if len(buffer) > STREAM_EVENT_MAX_BYTES:
            raise KickMinerConnectionError("stream event too large")

        while (end := buffer.find(b"\n")) != -1:
            line = bytes(buffer[:end]).rstrip(b"\r").decode()
            del buffer[: end + 1]

            if not line:
                if data:
                    yield StreamMessage(event or "message", "\n".join(data))
                event = ""
                data = []
                continue

            if line.startswith(":"):
                continue

            field, _, value = line.partition(":")
            value = value.removeprefix(" ")

            if field == "event":
                event = value
            elif field == "data":
                data.append(value)
