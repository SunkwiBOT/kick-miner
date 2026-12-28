# Local API & remote access

Scripts and other apps that read and control Kick Miner, and the desktop app's dashboard on your
phone.

- **Local API**: tokens per permission and webhooks, documented in
  [`docs/LOCAL-API.md`](../LOCAL-API.md). On the desktop it answers on a port of its own, reachable
  from this computer only or from the local network; on a server, at the dashboard's address.
- **Remote access**: the desktop app's dashboard on your phone through a Cloudflare Quick Tunnel
  or Tailscale, in **App settings › Security & proxy**: see
  [Open the dashboard on your phone](phone.md).

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/local-api.avif"><img src="../media/en/local-api.avif" alt="The dashboard password, the proxies, then the local API"></a>
