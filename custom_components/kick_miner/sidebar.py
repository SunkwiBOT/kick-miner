from __future__ import annotations

from pathlib import Path
from typing import Any, Final

from homeassistant.components.frontend import (
    DATA_PANELS,
    add_extra_js_url,
    async_register_built_in_panel,
)
from homeassistant.components.http import StaticPathConfig
from homeassistant.const import EVENT_PANELS_UPDATED
from homeassistant.core import Event, HomeAssistant, callback

from .const import DOMAIN

SIDEBAR_ICON: Final = "kick-miner:logo"
ICON_MODULE: Final = Path(__file__).parent / "sidebar-icon.js"
ICON_MODULE_URL: Final = f"/{DOMAIN}/{ICON_MODULE.name}"
APP_SLUG: Final = "kick_miner"


# ! An app's ingress panel: the Supervisor names it `<repository>_<slug>`.
def _is_app_panel(url_path: str, config: dict[str, Any] | None) -> bool:
    slug = url_path.partition("_")[2]

    return url_path in (config or {}).values() and (
        slug == APP_SLUG or slug.startswith(f"{APP_SLUG}_")
    )


async def async_setup_sidebar_icon(hass: HomeAssistant) -> None:
    # ! A configuration without the frontend has no sidebar.
    if "frontend" not in hass.config.components:
        return

    await hass.http.async_register_static_paths(
        [StaticPathConfig(ICON_MODULE_URL, str(ICON_MODULE), False)]
    )
    add_extra_js_url(hass, ICON_MODULE_URL)

    # ! The app keeps a stock icon in its own `panel_icon`: without this integration the
    # frontend knows no `kick-miner` icon set and would draw nothing. Re-checked at every
    # panel change, as the Supervisor integration registers an app's panel again on its reload.
    @callback
    def mark_app_panels(_: Event | None = None) -> None:
        for url_path, panel in list(hass.data[DATA_PANELS].items()):
            if panel.sidebar_icon == SIDEBAR_ICON or not _is_app_panel(url_path, panel.config):
                continue

            async_register_built_in_panel(
                hass,
                panel.component_name,
                panel.sidebar_title,
                SIDEBAR_ICON,
                panel.sidebar_default_visible,
                url_path,
                panel.config,
                panel.require_admin,
                update=True,
                config_panel_domain=panel.config_panel_domain,
                show_in_sidebar=panel.show_in_sidebar,
            )

    mark_app_panels()
    hass.bus.async_listen(EVENT_PANELS_UPDATED, mark_app_panels)
