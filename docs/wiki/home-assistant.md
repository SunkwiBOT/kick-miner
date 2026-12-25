# Home Assistant

The Kick Miner app for Home Assistant OS, and the integration.

**Which one do I need?**

| App | Integration |
|---|---|
| Runs Kick Miner on your Home Assistant machine. Needs Home Assistant OS. | Shows and controls Kick Miner in Home Assistant, wherever it runs: the app, Docker, a NAS or another computer. |
| [![App Kick Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Kick Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-kick-miner&category=integration) |

They work together: the app runs Kick Miner, and the integration brings its accounts to your dashboards and automations.

- **The app** shows the dashboard in Home Assistant's sidebar:
  [home-assistant-apps](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/kick-miner).
- **The integration** puts each account in Home Assistant, with sensors, a switch, buttons and
  events, wherever Kick Miner runs. It installs from its own repository,
  [home-assistant-kick-miner](https://github.com/SunkwiBOT/home-assistant-kick-miner):
  [`docs/HOME-ASSISTANT.md`](../HOME-ASSISTANT.md#install). Once it is
  set up, the sidebar entries of the Kick Miner app and of its proxy app show Kick Miner's own mark.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" alt="Kick Miner in Home Assistant's sidebar"></a>
