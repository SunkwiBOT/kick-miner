from __future__ import annotations

from collections.abc import Mapping
from typing import Any

import probatio
from yarl import URL

from homeassistant.config_entries import (
    ConfigEntryState,
    ConfigFlow,
    ConfigFlowResult,
    OptionsFlowWithReload,
)
from homeassistant.const import CONF_API_TOKEN, CONF_HOST, CONF_PORT, CONF_TOKEN, CONF_URL
from homeassistant.core import callback
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.selector import (
    SelectOptionDict,
    SelectSelector,
    SelectSelectorConfig,
    TextSelector,
    TextSelectorConfig,
    TextSelectorType,
)
from homeassistant.helpers.service_info.hassio import HassioServiceInfo

from .api import (
    KickMinerApiDisabledError,
    KickMinerAuthError,
    KickMinerClient,
    KickMinerConnectionError,
    KickMinerError,
    KickMinerPermissionError,
    KickMinerResponseError,
    NotKickMinerError,
)
from .const import (
    CONF_DISCOVERY_TOKEN,
    CONF_EXCLUDED_ACCOUNTS,
    CONF_POINTS_CHANNELS,
    DOMAIN,
    LOGGER,
    MINER_MODEL,
    TOKEN_PREFIX,
    uses_discovery_token,
)
from .coordinator import KickMinerConfigEntry

HOST_NOT_ALLOWED = "HOST_NOT_ALLOWED"
FIELD_ACCOUNTS = "accounts"
DESCRIPTION_PLACEHOLDERS = {"token_prefix": TOKEN_PREFIX}

URL_SELECTOR = TextSelector(TextSelectorConfig(type=TextSelectorType.URL))
TOKEN_SELECTOR = TextSelector(TextSelectorConfig(type=TextSelectorType.PASSWORD))
USER_SCHEMA = probatio.Schema(
    {
        probatio.Required(CONF_URL): URL_SELECTOR,
        probatio.Required(CONF_API_TOKEN): TOKEN_SELECTOR,
    }
)
REAUTH_SCHEMA = probatio.Schema({probatio.Required(CONF_API_TOKEN): TOKEN_SELECTOR})


class InvalidUrl(Exception):
    pass


def _title(url: str) -> str:
    return f"{MINER_MODEL} ({URL(url).host})"


def normalize_url(value: str) -> str:
    url = URL(value.strip())

    if url.scheme not in ("http", "https") or not url.host:
        raise InvalidUrl

    return str(url.with_query(None).with_fragment(None)).rstrip("/")


class KickMinerConfigFlow(ConfigFlow, domain=DOMAIN):
    VERSION = 1

    _discovery_url: str
    _discovery_token: str

    async def _check(self, url: str, token: str) -> str | None:
        if not token.startswith(TOKEN_PREFIX):
            return "token_format"

        client = KickMinerClient(async_get_clientsession(self.hass), url, token)

        try:
            await client.snapshot()
        except KickMinerAuthError:
            return "invalid_auth"
        except KickMinerPermissionError:
            return "missing_permission"
        except KickMinerApiDisabledError:
            return "local_api_disabled"
        except NotKickMinerError:
            return "not_kick_miner"
        except KickMinerConnectionError:
            return "cannot_connect"
        except KickMinerResponseError as error:
            return "host_not_allowed" if error.code == HOST_NOT_ALLOWED else "cannot_connect"
        except KickMinerError:
            LOGGER.exception("Unexpected answer from the Kick Miner at %s", url)
            return "unknown"

        return None

    async def _validate(self, user_input: dict[str, Any]) -> tuple[dict[str, str], dict[str, str]]:
        try:
            url = normalize_url(user_input[CONF_URL])
        except InvalidUrl:
            return {}, {CONF_URL: "invalid_url"}

        token = user_input[CONF_API_TOKEN].strip()

        if error := await self._check(url, token):
            return {}, {"base": error}

        return {CONF_URL: url, CONF_API_TOKEN: token}, {}

    async def async_step_user(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        errors: dict[str, str] = {}

        if user_input is not None:
            data, errors = await self._validate(user_input)

            if not errors:
                await self.async_set_unique_id(data[CONF_URL], raise_on_progress=False)
                self._async_abort_entries_match({CONF_URL: data[CONF_URL]})

                return self.async_create_entry(title=_title(data[CONF_URL]), data=data)

        return self.async_show_form(
            step_id="user",
            data_schema=self.add_suggested_values_to_schema(USER_SCHEMA, user_input),
            errors=errors,
            description_placeholders=DESCRIPTION_PLACEHOLDERS,
        )

    async def async_step_hassio(self, discovery_info: HassioServiceInfo) -> ConfigFlowResult:
        config = discovery_info.config
        self._discovery_url = normalize_url(f"http://{config[CONF_HOST]}:{config[CONF_PORT]}")
        self._discovery_token = config[CONF_TOKEN]

        await self.async_set_unique_id(self._discovery_url, raise_on_progress=False)

        # ! The entry still on its discovery's token takes the new one and
        # reloads in place: the Supervisor discovery token the app just
        # announced may be a fresh one, and a plain restart must never force a
        # hand-typed reauthentication. A token the user typed (added by hand,
        # or through reconfigure or reauthentication) is never replaced.
        entry = self.hass.config_entries.async_entry_for_domain_unique_id(
            DOMAIN, self._discovery_url
        )
        follows = entry is not None and uses_discovery_token(entry.data, entry.source)
        self._abort_if_unique_id_configured(
            updates={
                CONF_API_TOKEN: self._discovery_token,
                CONF_DISCOVERY_TOKEN: self._discovery_token,
            }
            if follows
            else None
        )

        # ! Only then: each app start posts a new discovery message, and while one for this
        # address still waits for the user, the new one aborts instead of showing a second card.
        # Checked after the entry's update, so a discovery card left open never keeps a fresh
        # token from an entry added by hand for the same address.
        await self.async_set_unique_id(self._discovery_url)

        return await self.async_step_hassio_confirm()

    async def async_step_hassio_confirm(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        errors: dict[str, str] = {}

        if user_input is not None:
            data, errors = await self._validate(
                {CONF_URL: self._discovery_url, CONF_API_TOKEN: self._discovery_token}
            )

            if not errors:
                self._async_abort_entries_match({CONF_URL: data[CONF_URL]})

                return self.async_create_entry(
                    title=_title(data[CONF_URL]),
                    data={**data, CONF_DISCOVERY_TOKEN: self._discovery_token},
                )

        return self.async_show_form(
            step_id="hassio_confirm",
            errors=errors,
            description_placeholders={**DESCRIPTION_PLACEHOLDERS, "url": self._discovery_url},
        )

    async def async_step_reauth(self, entry_data: Mapping[str, Any]) -> ConfigFlowResult:
        return await self.async_step_reauth_confirm()

    async def async_step_reauth_confirm(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        entry = self._get_reauth_entry()
        errors: dict[str, str] = {}

        if user_input is not None:
            data, errors = await self._validate(
                {CONF_URL: entry.data[CONF_URL], CONF_API_TOKEN: user_input[CONF_API_TOKEN]}
            )

            if not errors:
                return self.async_update_reload_and_abort(entry, data_updates=data)

        return self.async_show_form(
            step_id="reauth_confirm",
            data_schema=REAUTH_SCHEMA,
            errors=errors,
            description_placeholders={**DESCRIPTION_PLACEHOLDERS, "url": entry.data[CONF_URL]},
        )

    async def async_step_reconfigure(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        entry = self._get_reconfigure_entry()
        errors: dict[str, str] = {}

        if user_input is not None:
            data, errors = await self._validate(user_input)

            if not errors:
                if data[CONF_URL] != entry.data[CONF_URL]:
                    await self.async_set_unique_id(data[CONF_URL], raise_on_progress=False)
                    self._async_abort_entries_match({CONF_URL: data[CONF_URL]})

                return self.async_update_reload_and_abort(
                    entry, title=_title(data[CONF_URL]), unique_id=data[CONF_URL], data_updates=data
                )

        return self.async_show_form(
            step_id="reconfigure",
            data_schema=self.add_suggested_values_to_schema(
                USER_SCHEMA, user_input or {CONF_URL: entry.data[CONF_URL]}
            ),
            errors=errors,
            description_placeholders=DESCRIPTION_PLACEHOLDERS,
        )

    @staticmethod
    @callback
    def async_get_options_flow(config_entry: KickMinerConfigEntry) -> KickMinerOptionsFlow:
        return KickMinerOptionsFlow()


class KickMinerOptionsFlow(OptionsFlowWithReload):
    async def async_step_init(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        entry: KickMinerConfigEntry = self.config_entry

        if entry.state is not ConfigEntryState.LOADED:
            return self.async_abort(reason="not_loaded")

        accounts = entry.runtime_data.accounts
        excluded = set(entry.options.get(CONF_EXCLUDED_ACCOUNTS, []))
        selected_channels: list[str] = entry.options.get(CONF_POINTS_CHANNELS, [])

        if user_input is not None:
            exposed = set(user_input[FIELD_ACCOUNTS])

            # ! An account the miner does not show right now keeps its choice.
            return self.async_create_entry(
                data={
                    CONF_EXCLUDED_ACCOUNTS: sorted(
                        (excluded - accounts.keys()) | (accounts.keys() - exposed)
                    ),
                    CONF_POINTS_CHANNELS: user_input[CONF_POINTS_CHANNELS],
                }
            )

        channels = {login: login for login in selected_channels}

        for account in accounts.values():
            for streamer in account["streamers"]:
                channel = streamer.get("channel")
                channels[streamer["login"]] = (
                    channel["display_name"] if channel else streamer["login"]
                )

        schema = probatio.Schema(
            {
                probatio.Required(
                    FIELD_ACCOUNTS,
                    default=[account_id for account_id in accounts if account_id not in excluded],
                ): SelectSelector(
                    SelectSelectorConfig(
                        options=[
                            SelectOptionDict(value=account_id, label=account["display_name"])
                            for account_id, account in accounts.items()
                        ],
                        multiple=True,
                    )
                ),
                probatio.Required(CONF_POINTS_CHANNELS, default=selected_channels): SelectSelector(
                    SelectSelectorConfig(
                        options=[
                            SelectOptionDict(value=login, label=label)
                            for login, label in sorted(
                                channels.items(), key=lambda item: item[1].casefold()
                            )
                        ],
                        multiple=True,
                    )
                ),
            }
        )

        return self.async_show_form(step_id="init", data_schema=schema)
