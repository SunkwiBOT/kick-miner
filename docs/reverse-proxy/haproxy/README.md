# HAProxy

HAProxy terminates TLS and reverse-proxies every request to `auth-gateway`,
which checks whether the visitor is signed in and sets `Remote-User` on the
request it forwards on to the miner. The miner then signs them in without
the dashboard's own password.

Tested with Podman Compose and Docker Compose, 2026-12-18, against
`ghcr.io/sunkwibot/kick-miner:latest` and `haproxy:3.5-alpine`.

## What to change before you run it

- **Domain**: replace every `miner.example.com` (in `compose.yml`,
  `haproxy.cfg`) with your real one.
- **Secrets**: `MINER_PASSWORD` in a `.env` file next to `compose.yml` (`MINER_PASSWORD=your-own-password`, 12 characters or more): `docker compose` refuses to start without it, and the miner refuses any value starting with `change-me`.
- **`auth-gateway/`**: this is a placeholder (a tiny demo cookie check);
  replace it with your real SSO-aware proxy (oauth2-proxy, Authentik's
  outpost, Authelia's proxy mode...). Stock HAProxy has no forward-auth
  subrequest primitive, so this is the common pattern for HAProxy instead
  of a subrequest. Your replacement only needs to set `Remote-User` for a
  signed-in visitor and refuse (401) otherwise, except the dashboard's own
  password login/logout call (`POST`/`DELETE /api/auth`) and any request
  carrying `Authorization: Bearer`, both of which must still go through
  unauthenticated, blanking `Remote-User` instead, so `MINER_PASSWORD`
  scripts keep working on every route, not just `/api/auth`. It is
  deliberately minimal (a demo `ThreadingTCPServer`), not hardened for
  concurrent production traffic. Your real SSO-aware proxy replacing it
  will not have this limitation.
- **TLS certificate**: this example expects a combined cert+key PEM file at
  `certs/miner.example.com.pem` (HAProxy's `bind ... ssl crt` wants them
  concatenated in one file, unlike the other proxies in this repo). For a
  quick local test:
  ```bash
  openssl req -x509 -newkey rsa:2048 -nodes \
    -keyout /tmp/key.pem -out /tmp/cert.pem \
    -days 365 -subj "/CN=miner.example.com"
  cat /tmp/key.pem /tmp/cert.pem > certs/miner.example.com.pem
  ```
  In production, use a real certificate instead.

## The static IPs, and why

`auth-gateway`, not HAProxy, is the one that connects to the miner directly
in this stack: HAProxy only talks to `auth-gateway`. So `auth-gateway`
gets the pinned address on `miner-net` (`10.90.105.2`), and the miner
trusts the header only from that one address
(`MINER_PROXY_NETWORKS: "10.90.105.2"`). The miner's own port is never
published; the only way to reach it at all is through `auth-gateway`.
`auth-gateway` also gets a pinned address on `edge` (`10.90.106.2`), which
`haproxy.cfg`'s backend `server` line references directly by IP, instead of
relying on HAProxy's own DNS resolution timing at startup (HAProxy only
resolves plain `server` hostnames once, at config load, unless a
`resolvers` section is configured). HAProxy gets a pinned address on `edge`
too (`10.90.106.3`): left to pick one itself, it can be handed `10.90.106.2`
before `auth-gateway` starts, and the stack then refuses to start.

## The environment variables

| Variable | Value here | Meaning |
|---|---|---|
| `MINER_PUBLIC_URL` | `https://miner.example.com` | The dashboard's real public address. Must match the `Host` HAProxy forwards unchanged (it does, by default, so there is nothing to add). |
| `MINER_PROXY_NETWORKS` | `10.90.105.2` | Only this address (`auth-gateway`'s) may set the trusted header or skip the password lockout's per-visitor counting. |
| `MINER_AUTH_HEADER` | `Remote-User` | The header your SSO-aware proxy sets, and that `auth-gateway` copies through. |
| `MINER_AUTH_USERS` | `alice` | Only this user signs in without the dashboard password; anyone else your SSO lets through gets refused by the miner, not silently admitted as an admin. |

## Self-test: a forged header must be refused

From the host, or from any other container on `miner-net`, hit the miner
directly and claim to be a signed-in user. This must always fail, because
the miner only trusts the header from `auth-gateway`'s own pinned address:

```bash
# temporarily, for this test only: add "18080:8080" to the miner's ports
curl -sk http://127.0.0.1:18080/api/auth -H "Remote-User: alice"
# expected: {"code":"PROXY_NOT_LOCAL"}
```

A real signed-in check, through HAProxy, must show the opposite. Swap in
whatever cookie your real `auth-gateway` recognizes:

```bash
curl -sk https://miner.example.com/api/auth --resolve miner.example.com:443:127.0.0.1 \
  -H "Cookie: <your SSO's session cookie>"
# expected: {"auth":{"authorized":true,"via_header":true,"header_user":"alice",...}}
```

A script using `MINER_PASSWORD` as a bearer token reads `/api/snapshot` the
same way, without any SSO session:

```bash
curl -sk https://miner.example.com/api/snapshot --resolve miner.example.com:443:127.0.0.1 \
  -H "Authorization: Bearer $MINER_PASSWORD"
# expected: {"snapshot":{...}}
```

## Pitfalls this exact setup avoids (proven, not assumed)

- **Nothing strips a client's own `Remote-User` by default.** HAProxy's
  `http-request del-header Remote-User` runs first, defense-in-depth,
  before the request ever reaches `auth-gateway`; `auth-gateway` itself
  also drops any `Remote-User` a client sent before setting its own. This was
  confirmed by inspecting the raw headers the miner actually receives: a
  client sending its own `Remote-User` alongside a valid session still
  signs in as the real user, never as whatever the client claimed.
- **HAProxy does not set `X-Forwarded-For` on its own.** Without
  `http-request set-header X-Forwarded-For %[src]`, a client-forged
  `X-Forwarded-For` reaches the backend unchanged. This was confirmed by testing
  without that line first, where a spoofed value passed straight through.
- **The live-events WebSocket needs its own timeout.** `timeout server`
  alone would cut the long-lived `/api/events` connection; `timeout tunnel`
  applies once a connection has switched protocols (a `101` response) and
  keeps it open.
- **`bind ... ssl crt` wants a combined PEM**, cert and key concatenated in
  one file. A separate `.crt`/`.key` pair (as used by the other proxies in
  this repo) will not load.
- **The bearer bypass forces `Remote-User` to `None`, it doesn't just skip
  the cookie check.** A request with `Authorization: Bearer` and a stray
  valid cookie must still sign in through the miner's own password check,
  never as whatever user that cookie names: `auth-gateway` checks
  `is_bearer` first and short-circuits `user` to `None` before even
  looking at `_authorized()`.
- **A gateway hands each request its own connection to the miner.** HAProxy
  reuses its connection to `auth-gateway` for the next request; a gateway
  that kept passing bytes straight on to the miner after the first request
  would let that next one through unchecked and without `Remote-User`.
  `auth-gateway` closes its miner connection after every response, and keeps
  a two-way tunnel only for a WebSocket upgrade.
