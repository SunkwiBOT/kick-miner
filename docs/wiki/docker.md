# Docker

Run the web dashboard on a server with Docker: the compose file and every variable.

The server shows the same dashboard in a browser. The image is
`ghcr.io/sunkwibot/kick-miner`, for `amd64` and `arm64`. When a new
version is out, the dashboard says so: `docker compose pull`, then
`docker compose up -d`.

```yaml
services:
  miner:
    image: ghcr.io/sunkwibot/kick-miner:latest
    pull_policy: always   # take the newest image at every start
    restart: unless-stopped
    ports: ["8080:8080"]   # behind an HTTPS reverse proxy: remove, or "127.0.0.1:8080:8080"
    # environment:
    #   MINER_PUBLIC_URL: "https://miner.example.com"   # only behind an HTTPS reverse proxy
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

```bash
docker compose up -d
```

Open <http://localhost:8080> (or the machine's address on your network) at once and choose
the password.

## <a name="the-password"></a>The password

The first time, the dashboard asks for a password of your own, 12 characters or more, typed
twice. **The first person who opens the page chooses it**, so open it at once, before
exposing the server to the Internet. Until then nothing else answers, the API included; a
second visitor reads that the password is already chosen.

It is kept hashed (Argon2id) in the file `dashboard-password` of the data folder, which only the
server's user can read. **App settings › Security & proxy** changes it: it asks for the
present one, and every other device has to sign in again. The local API tokens stay as they are.

The page opens by itself on a data folder nobody has used yet, and on no other. When a folder
already in use has neither `MINER_PASSWORD` nor its `dashboard-password` (a variable forgotten, a
file deleted or left out of a restored backup), the server refuses to start: the first visitor would
get what the folder holds. Set the variable again, or choose a new password as below.

### <a name="choose-again"></a>Choose a new password

**Forgotten or lost, one gesture:** create an empty file named `choose-password` in the data
folder, start the server again without `MINER_PASSWORD`, then open the page and choose at once. The
new password replaces the former one, and **every local API token is revoked**: create new ones for
your scripts and Home Assistant. Your accounts and settings are not touched. The server deletes the
file once the password is chosen. With Docker (`docker volume ls` lists the volume's name):

```bash
docker compose down
docker run --rm -v <volume>:/data busybox touch /data/choose-password
docker compose up -d
```

### <a name="not-you"></a>Someone else chose it

A new password is not enough: whoever was in could leave a token, a webhook or a proxy behind.

- **New server:** stop it, delete its **whole data folder** (`docker compose down -v` deletes the
  volume), start it again and choose the password at once.
- **Server with accounts in it:** [choose a new password](#choose-again), which revokes every local
  API token. Then check the webhooks, the proxies, the notifications and the Kick Alerts sign-in in
  **App settings**. If in doubt, sign your accounts out of every device on Kick, then sign them in
  again here.

### Set it on the server instead

To choose it before the first start, set `MINER_PASSWORD` (or `MINER_PASSWORD_FILE`):
nothing is asked then. Set later, it wins over the password chosen on the page, and
**App settings** says so; without it, the chosen one applies again. Just after a start, a flood of
wrong passwords can make a chosen one wait and try again; the variable's always signs in at once.
Behind single sign-on (`MINER_AUTH_HEADER`) and in Home Assistant, the variable stays required.

## Variables

| Variable | Default | Purpose |
|---|---|---|
| `MINER_PASSWORD` | none | Dashboard password. Without it, the first person who opens the dashboard [chooses it](#the-password), on a new data folder. 12 characters or more (a shorter one shows a warning at start). Required with `MINER_AUTH_HEADER`. A value that starts with `change-me`, as the examples used to, is refused. |
| `MINER_PASSWORD_FILE` | none | Reads `MINER_PASSWORD` from a file, such as a Docker secret. One or the other, not both. |
| `MINER_PUBLIC_URL` | none | Only behind an HTTPS reverse proxy (Caddy, nginx, Traefik, Cloudflare Tunnel…): the dashboard's `https://` address, without a path, like `https://miner.example.com`. The proxy must forward `X-Forwarded-Proto`, `X-Forwarded-For` and websockets, which common proxies do by default, and the container's port must not be reachable directly. The dashboard then refuses anything that does not come through the proxy over HTTPS, and locks out an address for 30 seconds after 5 wrong passwords. The proxy must run on the same machine or its local network: a connection from a public address is refused. The notification webhook or ntfy server then reaches an address of the local network (Home Assistant, n8n…) only with “Allow local network addresses”, under it in App settings › Notifications, on. |
| `MINER_TRUSTED_HOPS` | `1` | With `MINER_PUBLIC_URL` only: how many proxies add an entry to `X-Forwarded-For`, from 1 to 10. `2` with two proxies one behind the other, like Cloudflare in front of Traefik. |
| `MINER_PROXY_NETWORKS` | none | With `MINER_PUBLIC_URL` or `MINER_AUTH_HEADER`: the networks the proxy connects from, separated by commas, spaces or newlines: a single address or a network like `192.168.1.0/24` or `2001:db8:1::/64`. Once it is set, the proxy is accepted only from the loopback address and these networks, no longer from the whole private local network. A blank value, `/0` or a network with host bits set stop the start only when `MINER_AUTH_HEADER` is also set; without it, they are accepted with a warning. |
| `MINER_AUTH_HEADER` | none | Forward auth / SSO: the name of a header the proxy sets to the signed-in user: `Remote-User` for Authelia, `X-authentik-username` for Authentik, `X-Auth-Request-User` for oauth2-proxy (with `--set-xauthrequest`). A request admitted through the proxy (from an address in `MINER_PROXY_NETWORKS`, with a `Host` matching `MINER_PUBLIC_URL`) with one non-empty line in that header signs in without `MINER_PASSWORD`. Without `MINER_PUBLIC_URL` (a proxy on the local network, like the Home Assistant proxy app), only a connection whose own address is in `MINER_PROXY_NETWORKS` may carry it, never through `X-Forwarded-For`, and every other visitor keeps the password page. Needs an explicit `MINER_PROXY_NETWORKS`; loopback alone is never enough for it. Refuses a header the proxy, a browser or a client already writes (`X-Forwarded-*`, `Host`, `Cookie`, `Authorization`, `X-Real-IP`, `Forwarded`, `Via`, `User-Agent`, `Accept*`, `Sec-Fetch-*`, `Cache-Control`, `CF-Connecting-IP`, `Priority`, `Connection`, `Origin`, `Referer`, `X-Request-Id`, `Content-Type`…). |
| `MINER_AUTH_USERS` | none | With `MINER_AUTH_HEADER` only: the header values allowed to sign in, separated by commas, spaces or newlines, like `MINER_PROXY_NETWORKS`. Matching is case-sensitive. A value that is set but names none is refused, like a blank `MINER_PROXY_NETWORKS` with the header set. Without it, any value the proxy sets signs in (every signed-in SSO user is an admin), and the server warns about this at start; with it, the server logs the parsed count at start. |
| `MINER_ALLOWED_HOSTS` | none | Without `MINER_PUBLIC_URL`: the host names the dashboard is opened at, separated by commas, spaces or newlines, without the port, like `miner.example.com`. An IP address, `localhost`, a name without a dot (`nas`) and a name ending in `.local`, `.home.arpa` or `.internal` are always accepted; any other name is refused unless listed here, so a page of another site cannot reach the dashboard through your browser (DNS rebinding). |
| `MINER_FRAME_ANCESTORS` | none | The pages allowed to show the dashboard in a frame, besides its own address: origins only (a scheme, a host and an optional port), separated by commas, spaces or newlines, like `http://homeassistant.local:8123`. For a Home Assistant “Webpage” card, see [Home Assistant](home-assistant.md). Once it is set, the `X-Frame-Options` header is no longer sent, since it cannot name another site. A value that is not an origin stops the start. |
| `MINER_VAULT_PASSPHRASE` | none | Only for a data folder copied from the desktop app with an app password: unlocks it at start. A server set up from scratch never needs it. |
| `MINER_VAULT_PASSPHRASE_FILE` | none | Reads `MINER_VAULT_PASSPHRASE` from a file. One or the other, not both. |
| `DATA_DIR` | `/data` in the image, otherwise `data` in the working directory | Database, key file and logs. One miner at a time: a second one started on the same folder stops at once, so stop the old container before the new one starts. |
| `LOG_DIR` | `$DATA_DIR/logs` | Log files: one a day, the last 14 kept. |
| `HOST` / `PORT` | `0.0.0.0` / `8080` | Listen address: an IP address and a port from 1 to 65535. |
| `RUST_LOG` | `info,hyper=warn,reqwest=warn` | Log level. |

The server reads and checks the variables once, at start. An invalid value or an
example password stops the server instead of a silent fallback: what was refused,
what to set and where are the first lines of its log (`docker compose logs miner`, the
container's log on a NAS, the **Log** tab of the Home Assistant app,
`journalctl -u kick-miner` without Docker), written again at each restart its container
or service tries.

Behind a reverse proxy, set `MINER_PUBLIC_URL`: without it, the first request that comes
through a proxy writes a warning in the logs, because sign-in tries are then counted on
the proxy's address and one visitor's wrong passwords would lock everyone out. The live
connection sends a ping every 30 seconds, so a proxy does not close it while nothing
happens. When Kick or the network fails, the server answers `424`, never `502` or
`504`: behind Cloudflare, you see the real error instead of Cloudflare's page.
