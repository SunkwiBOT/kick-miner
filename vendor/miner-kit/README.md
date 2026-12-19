# miner-kit

The parts shared by [Twitch Miner](https://github.com/SunkwiBOT/twitch-miner) and [Kick Miner](https://github.com/SunkwiBOT/kick-miner): in Rust, the client of each product's API ([https://api.twitch-alerts.com](https://api.twitch-alerts.com), [https://api.kick-alerts.com](https://api.kick-alerts.com)), the building blocks of the miners' local API, the parts of their web server and desktop app that depend on no miner; in `ui/`, the dashboard files both apps share. It holds no router; each app keeps its own routes.
