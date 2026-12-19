// ! A browser never sends a `Secure` cookie over plain HTTP: the public mode
// always sets one; the local mode only when a trusted proxy or Home
// Assistant's own ingress says the browser's own connection is HTTPS.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Once;
use std::time::Duration;

use http::{header, HeaderMap, HeaderName, HeaderValue, Method};
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use url::Url;

// ! The cookie's own name is per-install (`sessions::cookie_name`): never
// read from here, only the request's `Path`, `Secure` and `SameSite` depend
// on `Access`.

pub const HTTPS: &str = "https";
// ! Traefik (and others) write `wss` instead of `https` for a WebSocket
// upgrade behind a TLS entrypoint (traefik/traefik#6388): the push channel
// must not be refused for writing the TLS-equivalent value under its own name.
pub const SECURE_WEBSOCKET_SCHEME: &str = "wss";
// ! The dashboard password's shortest length: a remote-access session refuses
// a shorter one, a server says it at start.
pub const PASSWORD_MIN_CHARS: usize = 12;
// ! Set by the Home Assistant Supervisor's ingress proxy to the base path
// the app is mounted under; scoping the cookie to it keeps it out of
// any other app's frame sharing the same ingress session, on top of the
// per-install name.
const X_INGRESS_PATH: HeaderName = HeaderName::from_static("x-ingress-path");
const INGRESS_PATH_MAX_LEN: usize = 256;

const X_FORWARDED_FOR: HeaderName = HeaderName::from_static(ForwardedHeader::For.name());
// ! The Supervisor's fixed address on the internal docker network, documented
// by Home Assistant itself (contributors.home-assistant.io/apps/guides/ingress):
// only it ever proxies an ingress request to the app, so this is never a
// configurable network like MINER_PROXY_NETWORKS, only this one address.
const INGRESS_PROXY_ADDR: IpAddr = IpAddr::V4(Ipv4Addr::new(172, 30, 32, 2));
// ! Set by the Supervisor itself on every ingress request, for the
// session's signed-in Home Assistant user; it strips any copy of this
// header a client sent itself before adding its own, the same guarantee
// MINER_AUTH_HEADER relies on for a reverse proxy.
const X_REMOTE_USER_ID: HeaderName = HeaderName::from_static("x-remote-user-id");
const X_FORWARDED_PROTO: HeaderName = HeaderName::from_static(ForwardedHeader::Proto.name());
const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");
const SAME_ORIGIN: &str = "same-origin";
// ! Values a proxy sends for a request it could not authenticate itself:
// never a real sign-in, whatever the header name.
const PLACEHOLDER_VALUES: [&str; 9] = [
    "(null)",
    "null",
    "anonymous",
    "-",
    "undefined",
    "none",
    "guest",
    "--",
    ",",
];
// ! Names nobody can register (RFC 6761, RFC 6762, RFC 8375, ICANN's
// `.internal`): a DNS-rebinding page can never be served from one of them.
const LOCAL_ONLY_SUFFIXES: [&str; 4] = [".localhost", ".local", ".home.arpa", ".internal"];
const EXTENSION_SCHEMES: [&str; 2] = ["chrome-extension://", "moz-extension://"];

static HOST_MISMATCH_WARNING: Once = Once::new();
static DOUBLED_HEADER_WARNING: Once = Once::new();
static ALLOW_LIST_REFUSAL_WARNING: Once = Once::new();

// ! The headers a reverse proxy in front of the dashboard sends, as the server reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum ForwardedHeader {
    #[serde(rename = "x-forwarded-for")]
    For,
    #[serde(rename = "x-forwarded-proto")]
    Proto,
}

impl ForwardedHeader {
    pub const fn name(self) -> &'static str {
        match self {
            Self::For => "x-forwarded-for",
            Self::Proto => "x-forwarded-proto",
        }
    }
}

// ! Why `admit` turned a request away, mapped by each miner to its own error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    HostNotAllowed,
    ProxyNotLocal,
    HttpsRequired,
    ForwardedForRequired,
    PeerNotLocal,
}

pub enum Access {
    Local {
        password: String,
        // ! Only ever true for the Home Assistant app itself: the
        // Supervisor's ingress proxy, known by its fixed peer address, is
        // then this app's front door. Anywhere else a device that happens to
        // hold that address is a visitor like any other.
        ingress: bool,
        // ! Only ever true from the app's own MINER_INGRESS_TRUST=1, set
        // by config.yaml's `options:` entry for it, and
        // only together with `ingress`: never reachable from a plain Docker
        // Compose deployment, so a stray X-Remote-User-Id a client forged
        // there still admits nothing without a matching peer address too.
        ingress_trust: bool,
        // ! Lowercase host names a browser may reach the dashboard at, on top
        // of IP literals, single-label names and `LOCAL_ONLY_SUFFIXES`.
        allowed_hosts: Vec<String>,
        // ! Only read with `auth_header`: the connections whose own address
        // may carry it, like the Home Assistant proxy app's host. Never
        // empty with a header, and never combined with `ingress_trust`
        // (env.rs refuses both).
        proxy_networks: Vec<IpNet>,
        auth_header: Option<HeaderName>,
        auth_header_display: Option<String>,
        auth_users: Option<Vec<String>>,
        // ! The desktop's local API port: « The local network » listens on
        // every interface, a public address included, yet admits only
        // loopback, private, link-local and shared addresses.
        local_peers_only: bool,
    },
    Public {
        // ! Boxed: Url itself is 88 bytes, more than three times Access::Local
        // as a whole, which would otherwise trip clippy's large_enum_variant.
        url: Box<Url>,
        password: String,
        trusted_hops: usize,
        proxy_networks: Vec<IpNet>,
        // ! Only ever `Some` with an explicit `MINER_PROXY_NETWORKS`: env.rs
        // refuses to start otherwise, so every device of the local network
        // cannot forge the header.
        auth_header: Option<HeaderName>,
        // ! The same header's spelling as typed in MINER_AUTH_HEADER:
        // HeaderName itself always lowercases, so this is kept only to show
        // the operator's own proxy header name back in the Settings card.
        auth_header_display: Option<String>,
        // ! `None` keeps every signed-in value, with a startup warning:
        // env.rs refuses an explicit but empty list.
        auth_users: Option<Vec<String>>,
    },
}

impl Access {
    pub fn password(&self) -> &str {
        match self {
            Self::Local { password, .. } | Self::Public { password, .. } => password,
        }
    }

    pub fn is_public(&self) -> bool {
        matches!(self, Self::Public { .. })
    }

    pub fn ingress_trust(&self) -> bool {
        matches!(
            self,
            Self::Local {
                ingress_trust: true,
                ..
            }
        )
    }

    // ! The configured header's own name, in the spelling MINER_AUTH_HEADER
    // was given: shown back to the signed-in user in the Settings card, so
    // they know which proxy header it reads.
    pub fn auth_header_name(&self) -> Option<&str> {
        match self {
            Self::Local {
                auth_header_display,
                ..
            }
            | Self::Public {
                auth_header_display,
                ..
            } => auth_header_display.as_deref(),
        }
    }

    // ! `header_trusted` comes from `admit`: for Public, only a request
    // inside the explicit `MINER_PROXY_NETWORKS` (loopback alone is not
    // enough, unlike for the password path) with a `Host` matching
    // `MINER_PUBLIC_URL` earns it; for Local with ingress_trust, only a
    // request whose peer address is exactly the Supervisor's own earns it;
    // for Local with a header, only a connection from `MINER_PROXY_NETWORKS`.
    // Either way a weaker admission path can never smuggle a forged header in.
    pub fn trusted_header_value<'h>(
        &self,
        headers: &'h HeaderMap,
        header_trusted: bool,
    ) -> Option<&'h str> {
        if !header_trusted {
            return None;
        }

        let (name, auth_users): (&HeaderName, Option<&Vec<String>>) = match self {
            Self::Local {
                ingress_trust: true,
                ..
            } => (&X_REMOTE_USER_ID, None),
            Self::Local {
                auth_header: Some(name),
                auth_users,
                ..
            }
            | Self::Public {
                auth_header: Some(name),
                auth_users,
                ..
            } => (name, auth_users.as_ref()),
            _ => return None,
        };
        let mut values = headers.get_all(name).iter();
        let raw = values.next()?;

        // ! More than one line is ambiguous: a proxy that adds its own
        // alongside a client-sent one, instead of replacing it, must not let
        // either win.
        if values.next().is_some() {
            DOUBLED_HEADER_WARNING.call_once(|| {
                tracing::warn!(
                    target: "miner_server",
                    "a request carried {name} more than once: neither line was trusted"
                );
            });

            return None;
        }

        let value = raw.to_str().ok()?.trim();

        // ! `to_str` already refuses a value that is not valid UTF-8, but a
        // horizontal tab or another control character survives it (and
        // `trim` only strips the ends): neither is a name a human typed.
        if value.is_empty() || is_placeholder(value) || value.chars().any(char::is_control) {
            return None;
        }

        match auth_users {
            Some(allowed) => {
                let found = allowed.iter().any(|user| user == value);

                if !found {
                    ALLOW_LIST_REFUSAL_WARNING.call_once(|| {
                        tracing::warn!(
                            target: "miner_server",
                            "a request's {name} value is not in MINER_AUTH_USERS: refused"
                        );
                    });
                }

                found.then_some(value)
            }
            None => Some(value),
        }
    }

    // ! With a trusted header only: the networks it is read from, and the
    // values it may carry (`None`: every value).
    pub fn trusted_header_sources(&self) -> Option<(&[IpNet], Option<&[String]>)> {
        match self {
            Self::Local {
                auth_header: Some(_),
                proxy_networks,
                auth_users,
                ..
            }
            | Self::Public {
                auth_header: Some(_),
                proxy_networks,
                auth_users,
                ..
            } => Some((proxy_networks, auth_users.as_deref())),
            _ => None,
        }
    }

    // ! The Supervisor's own ingress proxy, for the Home Assistant app only:
    // a real TCP peer address, never a header a client could set itself.
    fn is_ingress_peer(&self, peer: IpAddr) -> bool {
        matches!(self, Self::Local { ingress: true, .. })
            && peer.to_canonical() == INGRESS_PROXY_ADDR
    }

    // ! Trusted to say the connection was HTTPS only when `peer` is one
    // `admit()` already verifies for this mode (the Supervisor's own
    // ingress proxy, or an explicit `MINER_PROXY_NETWORKS` reverse proxy):
    // a client cannot forge its way into the cross-site cookie relief below
    // by sending `X-Forwarded-Proto: https` from an untrusted peer.
    pub fn forwarded_https(&self, headers: &HeaderMap, peer: IpAddr) -> bool {
        let Self::Local { proxy_networks, .. } = self else {
            // ! `admit()` already refuses Public over plain HTTP.
            return true;
        };
        let canonical = peer.to_canonical();
        let trusted_peer = self.is_ingress_peer(peer)
            || proxy_networks
                .iter()
                .any(|network| network.contains(&canonical));

        trusted_peer && over_https(headers, 1)
    }

    // ! The browser's own hop to this server cannot be read on: HTTPS (the
    // public mode, or a proxy `admit()` trusts saying so), or a `Host` only
    // the machine itself answers to (`localhost`, a loopback address), as
    // the W3C's potentially trustworthy origins. A browser never writes a
    // loopback `Host` toward another machine, and what it sends there leaves
    // no network.
    pub fn secure_transport(&self, headers: &HeaderMap, peer: IpAddr) -> bool {
        self.forwarded_https(headers, peer)
            || headers
                .get(header::HOST)
                .and_then(|value| value.to_str().ok())
                .is_some_and(loopback_host)
    }

    // ! The Home Assistant user the Supervisor signed in for this ingress
    // request, from its own peer only: it replaces any copy a client sent.
    pub fn ingress_user<'h>(&self, headers: &'h HeaderMap, peer: IpAddr) -> Option<&'h str> {
        if !self.is_ingress_peer(peer) {
            return None;
        }

        let value = headers.get(&X_REMOTE_USER_ID)?.to_str().ok()?.trim();

        (!value.is_empty() && !value.chars().any(char::is_control)).then_some(value)
    }

    // ! Read from the Supervisor's own peer only, and refused outright
    // rather than sanitized: a malformed value keeps the cookie on `Path=/`
    // instead of risking a crafted one in the `Set-Cookie` header.
    pub fn ingress_cookie_path<'h>(&self, headers: &'h HeaderMap, peer: IpAddr) -> Option<&'h str> {
        if !self.is_ingress_peer(peer) {
            return None;
        }

        let raw = headers.get(&X_INGRESS_PATH)?.to_str().ok()?;
        let valid = raw.starts_with('/')
            && raw.len() <= INGRESS_PATH_MAX_LEN
            && raw.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~')
            });

        valid.then_some(raw)
    }

    // ! `name` is per-install (`sessions::cookie_name`), computed once
    // outside `Access`. `cross_site_allowed`: `MINER_FRAME_ANCESTORS` lists
    // at least one origin, the only case `SameSite=Strict` is ever relaxed,
    // and only together with `Secure`: never a silent weakening for a
    // plain same-site install. `Partitioned` keeps such a cookie out of the
    // embedding site's own storage (CHIPS).
    pub fn session_cookie(
        &self,
        name: &str,
        value: &str,
        max_age: Duration,
        headers: &HeaderMap,
        peer: IpAddr,
        cross_site_allowed: bool,
    ) -> HeaderValue {
        let secure = self.forwarded_https(headers, peer);
        // ! Scoped to the ingress base path so the cookie never reaches a
        // request from a page Home Assistant serves outside this app's
        // own ingress frame; every other mode keeps the broadest `Path=/`.
        let path = self.ingress_cookie_path(headers, peer).unwrap_or("/");
        let same_site = if cross_site_allowed && secure {
            "SameSite=None; Partitioned"
        } else {
            "SameSite=Strict"
        };
        let secure_attr = if secure { "; Secure" } else { "" };
        let cookie = format!(
            "{name}={value}; Path={path}; HttpOnly; {same_site}; Max-Age={}{secure_attr}",
            max_age.as_secs()
        );

        HeaderValue::from_str(&cookie).expect("the session value and ingress path are valid")
    }

    // ! A request without `Origin` does not come from a browser page.
    pub fn allows_origin(&self, headers: &HeaderMap) -> bool {
        let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
            return true;
        };

        match self {
            Self::Local { .. } => origin_matches_host(origin, headers),
            // ! The proxy may rewrite `Host` to an internal name; the public
            // address is the one the browser shows.
            Self::Public { url, .. } => {
                Url::parse(origin).is_ok_and(|origin| origin.origin() == url.origin())
            }
        }
    }

    // ! Another port of this host is the same site to the browser, so
    // `SameSite=Strict` still sends the cookie: only reads are let through from
    // another site or port. An older browser names the source in `Origin` only, not
    // in `Sec-Fetch-Site`.
    pub fn allows_write(&self, method: &Method, headers: &HeaderMap) -> bool {
        if method.is_safe() {
            return true;
        }

        match headers.get(SEC_FETCH_SITE).and_then(|v| v.to_str().ok()) {
            Some(site) => site.eq_ignore_ascii_case(SAME_ORIGIN),
            None => self.allows_origin(headers),
        }
    }

    // ! Without MINER_PUBLIC_URL every visitor of a proxy shares the proxy's
    // address: one person's wrong passwords lock the sign-in for all.
    // Skipped for a proxy the server already knows by peer address: the
    // Supervisor's own ingress proxy and a configured trusted header's own
    // network both always add these headers, and `MINER_PUBLIC_URL` is never
    // the fix for either.
    pub fn behind_unknown_proxy(&self, headers: &HeaderMap, peer: IpAddr) -> bool {
        let Self::Local {
            proxy_networks,
            auth_header,
            ..
        } = self
        else {
            return false;
        };
        let canonical = peer.to_canonical();
        let known = self.is_ingress_peer(peer)
            || (auth_header.is_some()
                && proxy_networks
                    .iter()
                    .any(|network| network.contains(&canonical)));

        !known && (headers.contains_key(X_FORWARDED_FOR) || headers.contains_key(X_FORWARDED_PROTO))
    }

    // ! Behind the proxy every connection comes from the proxy itself: a request
    // without what the proxy adds reached the published port directly, or the proxy
    // is set up wrong, and the password and the cookie must not travel over it.
    // ! The second element is whether the header may be trusted: loopback
    // alone admits the password path (unless it is itself listed), but never
    // the header, and a `Host` not matching `MINER_PUBLIC_URL` never does
    // either (a DNS-rebound page, another container on the same network).
    pub fn admit(&self, headers: &HeaderMap, socket: IpAddr) -> Result<(IpAddr, bool), Refusal> {
        match self {
            // ! Only a real TCP peer address earns the header trust, never a
            // header a client could set itself: the Supervisor is the only
            // process that ever connects from INGRESS_PROXY_ADDR, since the
            // app never publishes a port a LAN client could reach.
            Self::Local {
                ingress_trust,
                allowed_hosts,
                proxy_networks,
                auth_header,
                local_peers_only,
                ..
            } => {
                if *local_peers_only && !from_local_network(socket) {
                    return Err(Refusal::PeerNotLocal);
                }

                let peer = socket.to_canonical();
                let from_ingress = self.is_ingress_peer(socket);

                // ! The Supervisor forwards the browser's own `Host` (Home
                // Assistant's address, a public one included) for a visitor
                // it already signed in: no rebinding page connects from it.
                if !from_ingress && !host_allowed(headers, allowed_hosts) {
                    return Err(Refusal::HostNotAllowed);
                }

                // ! Locally the visitor is the connection itself: a header
                // is trusted from the address it comes from, never from an
                // `X-Forwarded-For` the client wrote.
                let header_trusted = if *ingress_trust {
                    from_ingress && headers.contains_key(&X_REMOTE_USER_ID)
                } else {
                    auth_header.is_some()
                        && proxy_networks.iter().any(|network| network.contains(&peer))
                };

                Ok((socket, header_trusted))
            }
            Self::Public {
                trusted_hops,
                proxy_networks,
                auth_header,
                url,
                ..
            } => {
                let proxy = socket.to_canonical();
                let in_networks = proxy_networks
                    .iter()
                    .any(|network| network.contains(&proxy));
                let trusted = if proxy_networks.is_empty() {
                    from_local_network(proxy)
                } else {
                    proxy.is_loopback() || in_networks
                };

                if !trusted {
                    return Err(Refusal::ProxyNotLocal);
                }

                if !over_https(headers, *trusted_hops) {
                    return Err(Refusal::HttpsRequired);
                }

                let visitor =
                    forwarded_for(headers, *trusted_hops).ok_or(Refusal::ForwardedForRequired)?;
                let host_ok = host_matches(headers, url);

                if let Some(name) = auth_header {
                    if in_networks && headers.contains_key(name) && !host_ok {
                        HOST_MISMATCH_WARNING.call_once(|| {
                            tracing::warn!(
                                target: "miner_server",
                                "a request from the trusted proxy network carried {name} with a Host that does not match MINER_PUBLIC_URL: keep the proxy's original Host (nginx: proxy_set_header Host $host;, Apache: ProxyPreserveHost On)"
                            );
                        });
                    }
                }

                let header_trusted = auth_header.is_some() && in_networks && host_ok;

                Ok((visitor, header_trusted))
            }
        }
    }
}

fn is_placeholder(value: &str) -> bool {
    PLACEHOLDER_VALUES
        .iter()
        .any(|placeholder| value.eq_ignore_ascii_case(placeholder))
}

// ! A page of another site that rebinds its own name to this address (DNS
// rebinding) is same-origin to the browser, cookie and `Origin` check
// included: locally, only a `Host` that cannot be such a name is admitted.
// A request without `Host` does not come from a browser.
fn host_allowed(headers: &HeaderMap, allowed_hosts: &[String]) -> bool {
    let Some(host) = headers.get(header::HOST) else {
        return true;
    };
    let Ok(host) = host.to_str() else {
        return false;
    };

    if let Some(bracketed) = host.strip_prefix('[') {
        return bracketed
            .split_once(']')
            .is_some_and(|(address, _)| address.parse::<Ipv6Addr>().is_ok());
    }

    let name = host
        .rsplit_once(':')
        .map_or(host, |(name, _)| name)
        .trim_end_matches('.')
        .to_ascii_lowercase();

    name.parse::<Ipv4Addr>().is_ok()
        || (!name.is_empty() && !name.contains('.'))
        || LOCAL_ONLY_SUFFIXES
            .iter()
            .any(|suffix| name.ends_with(suffix))
        || allowed_hosts.contains(&name)
}

// ! `localhost`, a name under `.localhost` (RFC 6761), `127.0.0.0/8` or
// `[::1]`, with or without a port.
fn loopback_host(host: &str) -> bool {
    if let Some(bracketed) = host.strip_prefix('[') {
        return bracketed
            .split_once(']')
            .and_then(|(address, _)| address.parse::<Ipv6Addr>().ok())
            .is_some_and(|address| address.is_loopback());
    }

    let name = host
        .rsplit_once(':')
        .map_or(host, |(name, _)| name)
        .trim_end_matches('.')
        .to_ascii_lowercase();

    name == "localhost"
        || name.ends_with(".localhost")
        || name
            .parse::<Ipv4Addr>()
            .is_ok_and(|address| address.is_loopback())
}

// ! A browser cannot forge `Host`: a visitor whose page runs on the server
// itself (DNS rebinding) or on another container of the same proxy network
// still names its own origin there, never the dashboard's public one.
// ! No `String` built per request: the port (if any) is compared on its
// own instead of formatting "{host}:{port}" to match against.
fn host_matches(headers: &HeaderMap, url: &Url) -> bool {
    let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(expected_host) = url.host_str() else {
        return false;
    };

    match url.port() {
        Some(port) => host.rsplit_once(':').is_some_and(|(name, given_port)| {
            name.eq_ignore_ascii_case(expected_host) && given_port.parse() == Ok(port)
        }),
        None => host.eq_ignore_ascii_case(expected_host),
    }
}

// ! Every device of the local network can reach the port and write its own `X-Forwarded-*`, and Docker's userland proxy relays IPv6 visitors from its bridge gateway: MINER_PROXY_NETWORKS narrows this to the real proxy.
fn from_local_network(socket: IpAddr) -> bool {
    match socket.to_canonical() {
        IpAddr::V4(ip) => {
            ip.is_loopback() || ip.is_private() || ip.is_link_local() || shared_space(ip)
        }
        IpAddr::V6(ip) => ip.is_loopback() || unique_local(ip) || link_local(ip),
    }
}

// ! 100.64.0.0/10: carrier-grade NAT, and the addresses Tailscale hands out.
fn shared_space(ip: Ipv4Addr) -> bool {
    let [first, second, ..] = ip.octets();

    first == 100 && second & 0xc0 == 0x40
}

fn unique_local(ip: Ipv6Addr) -> bool {
    ip.segments()[0] & 0xfe00 == 0xfc00
}

fn link_local(ip: Ipv6Addr) -> bool {
    ip.segments()[0] & 0xffc0 == 0xfe80
}

fn entries<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<Vec<&'a str>> {
    let mut entries = Vec::new();

    for value in headers.get_all(name) {
        entries.extend(value.to_str().ok()?.split(',').map(str::trim));
    }

    Some(entries)
}

// ! Proxies usually replace `X-Forwarded-Proto` instead of adding to it: a list
// shorter than the trusted hops is read from its first entry.
fn over_https(headers: &HeaderMap, trusted_hops: usize) -> bool {
    entries(headers, &X_FORWARDED_PROTO).is_some_and(|protocols| {
        protocols
            .get(protocols.len().saturating_sub(trusted_hops))
            .is_some_and(|protocol| {
                protocol.eq_ignore_ascii_case(HTTPS)
                    || protocol.eq_ignore_ascii_case(SECURE_WEBSOCKET_SCHEME)
            })
    })
}

fn origin_matches_host(origin: &str, headers: &HeaderMap) -> bool {
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    let origin_host = Url::parse(origin).ok().and_then(|url| {
        let host = url.host_str()?.to_owned();

        Some(match url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host,
        })
    });

    matches!((origin_host, host), (Some(a), Some(b)) if a.eq_ignore_ascii_case(b))
}

// ! Each proxy appends the address it received the request from; whatever
// stands before the trusted hops was written by the client and can be forged.
fn forwarded_for(headers: &HeaderMap, trusted_hops: usize) -> Option<IpAddr> {
    let addresses = entries(headers, &X_FORWARDED_FOR)?;

    addresses
        .get(addresses.len().checked_sub(trusted_hops)?)?
        .parse()
        .ok()
}

// ! A browser extension's page, whatever its id: Firefox gives each profile a
// random one, and the local API token the request must carry is the real
// authentication.
pub fn extension_origin(headers: &HeaderMap) -> Option<HeaderValue> {
    let origin = headers.get(header::ORIGIN)?;
    let text = origin.to_str().ok()?;
    let id = EXTENSION_SCHEMES
        .iter()
        .find_map(|scheme| text.strip_prefix(scheme))?;

    (!id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'))
    .then(|| origin.clone())
}
