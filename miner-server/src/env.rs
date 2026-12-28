use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use axum::http::HeaderName;
use ipnet::IpNet;
use miner_core::account;
use miner_core::api::{InstallKind, Installation};
use miner_core::Manager;
use url::Url;

use miner_kit::server::access::{Access, HTTPS, PASSWORD_MIN_CHARS};
use miner_kit::server::framing::FrameAncestors;
use miner_kit::server::password::{
    is_example, ChosenPassword, DashboardPassword, PasswordOrigin, PASSWORD_EXAMPLE,
};
use miner_kit::server::supervisor::SupervisorAccess;

const DEFAULT_DATA_DIR: &str = "data";
const DEFAULT_HOST: &str = "0.0.0.0";
const DEFAULT_PORT: u16 = 8080;
const FILE_SUFFIX: &str = "_FILE";
const PASSWORD: &str = "MINER_PASSWORD";
const PUBLIC_URL: &str = "MINER_PUBLIC_URL";
const VAULT_PASSPHRASE: &str = "MINER_VAULT_PASSPHRASE";
const TRUSTED_HOPS: &str = "MINER_TRUSTED_HOPS";
const TRUSTED_HOPS_DEFAULT: usize = 1;
const TRUSTED_HOPS_MAX: usize = 10;
const PROXY_NETWORKS: &str = "MINER_PROXY_NETWORKS";
const ALLOWED_HOSTS: &str = "MINER_ALLOWED_HOSTS";
const AUTH_HEADER: &str = "MINER_AUTH_HEADER";
const AUTH_USERS: &str = "MINER_AUTH_USERS";
// ! Set by the app's `MINER_INGRESS_TRUST` option only, never by a plain
// Docker Compose deployment: never offered as a documented Docker Compose
// variable, so nobody mistakes it for a general-purpose proxy trust switch
// the way MINER_AUTH_HEADER is.
const INGRESS_TRUST: &str = "MINER_INGRESS_TRUST";
// ! Set by the Docker image (`docker`) and by the Home Assistant app's own Dockerfile
// (`home-assistant`) only: the same server run by hand is the bare binary.
const CONTAINER: &str = "MINER_CONTAINER";
const CONTAINER_KINDS: [InstallKind; 2] = [InstallKind::Docker, InstallKind::HomeAssistant];
// ! The Supervisor names an app's container after its slug with each `_` turned into a
// `-` (`local_kick_miner` → `local-kick-miner`) and Docker sets HOSTNAME to it; the apps'
// slugs (a repository prefix, `_`, then `kick_miner`) hold no `-` of their own.
const HOSTNAME: &str = "HOSTNAME";
// ! The app's own Supervisor API socket, then its token as the fallback of a Supervisor that
// mounts no socket (`SupervisorAccess::choose`); neither is ever required outside the Home
// Assistant app.
const SUPERVISOR_SOCKET: &str = "SUPERVISOR_SOCKET";
const SUPERVISOR_TOKEN: &str = "SUPERVISOR_TOKEN";
// ! The user's only way to stop the app from minting a Home Assistant token
// for itself again once they revoked it on purpose: on unless explicitly
// turned off, read like `INGRESS_TRUST` (the app passes every boolean option
// through whatever its state).
const SUPERVISOR_DISCOVERY: &str = "MINER_SUPERVISOR_DISCOVERY";
const FRAME_ANCESTORS: &str = "MINER_FRAME_ANCESTORS";

pub struct ServerEnv {
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
    pub address: SocketAddr,
    pub access: Access,
    pub vault_passphrase: Option<String>,
    pub installation: Installation,
    // ! The app's own container hostname (unlike `installation`'s
    // `home_assistant_slug`, not turned into the Supervisor's slug form):
    // only set for `InstallKind::HomeAssistant` with a hostname that
    // validated, the address Supervisor discovery announces.
    pub home_assistant_hostname: Option<String>,
    pub supervisor_access: Option<SupervisorAccess>,
    pub supervisor_discovery: bool,
    pub frame_ancestors: FrameAncestors,
    pub api_url: Url,
    pub site_url: Url,
    // ! Computed once at start, from values already validated: main.rs only
    // logs them, so a test can assert on this list the way it asserts on
    // `short_password()`, instead of re-deriving the same condition.
    pub warnings: Vec<String>,
}

// ! Printed once on stderr before the server exits: the log is not set up
// yet, and whoever reads a container's output needs where to fix it.
pub fn refusal_report(error: &anyhow::Error) -> String {
    format!(
        "Kick Miner did not start: {error:#}.\n\
         Set the variables where the server is started: the `environment:` of its service in docker-compose.yml, your NAS's container settings, or `Environment=` in its systemd unit; then start it again.\n\
         Documentation: {}",
        miner_core::REPOSITORY_URL,
    )
}

impl ServerEnv {
    // ! Once the data folder is open and before anything listens: whether a server without a
    // password may ask its first visitor for one.
    pub fn settle_password(&self, manager: &Manager) -> anyhow::Result<()> {
        let password = self.access.password();

        password.settle(&self.data_dir, manager.in_use()?)?;

        if matches!(
            password.origin(),
            PasswordOrigin::Chosen | PasswordOrigin::GivenOverChosen
        ) {
            manager.note_password_kept()?;
        }

        password.log_state(manager.account_count()?);

        Ok(())
    }

    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_lookup(
            |name| std::env::var(name).ok(),
            |path| std::fs::read_to_string(path),
        )
    }

    fn from_lookup(
        lookup: impl Fn(&str) -> Option<String>,
        read: impl Fn(&Path) -> std::io::Result<String>,
    ) -> anyhow::Result<Self> {
        let set = |name: &str| lookup(name).filter(|value| !value.is_empty());
        let secret = |name: &str| read_secret(name, &set, &read);
        let data_dir = set("DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(miner_core::data_folder_name(
                DEFAULT_DATA_DIR,
                miner_core::release_build(),
            ))
        });
        let log_dir = set("LOG_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| data_dir.join("logs"));
        let host: IpAddr = set("HOST")
            .unwrap_or_else(|| DEFAULT_HOST.into())
            .parse()
            .context("HOST must be an IP address")?;

        let port = match set("PORT") {
            Some(port) => parse_port(&port)?,
            None => DEFAULT_PORT,
        };

        let password = secret(PASSWORD)?;
        let trusted_hops = match set(TRUSTED_HOPS) {
            Some(hops) => parse_trusted_hops(&hops)?,
            None => TRUSTED_HOPS_DEFAULT,
        };
        let public_url = set(PUBLIC_URL)
            .map(|url| parse_public_url(&url).context(PUBLIC_URL))
            .transpose()?;
        let auth_header_value = set(AUTH_HEADER);
        // ! Only a header server refuses a bad MINER_PROXY_NETWORKS: a
        // password-only one never reads it, so it starts anyway, with a
        // warning.
        let strict_networks = auth_header_value.is_some();
        let proxy_networks_value = set(PROXY_NETWORKS);
        let proxy_networks = match &proxy_networks_value {
            Some(networks) => parse_proxy_networks(networks, strict_networks)?,
            None => Vec::new(),
        };
        let allowed_hosts = set(ALLOWED_HOSTS)
            .map(|hosts| parse_allowed_hosts(&hosts))
            .unwrap_or_default();
        let frame_ancestors = set(FRAME_ANCESTORS)
            .map(|origins| FrameAncestors::parse(&origins).context(FRAME_ANCESTORS))
            .transpose()?
            .unwrap_or_default();
        let api_url = match set(account::API_URL_VARIABLE) {
            Some(url) => account::parse_api_url(&url)?,
            None => account::default_api_url(),
        };
        let site_url =
            account::parse_site_url(&api_url, set(account::SITE_URL_VARIABLE).as_deref())?;

        let mut warnings = Vec::new();

        if !strict_networks && proxy_networks_value.is_some() {
            warnings.extend(loose_proxy_network_warnings(&proxy_networks));
        }

        if public_url.is_some() && !allowed_hosts.is_empty() {
            warnings.push(format!(
                "{ALLOWED_HOSTS} is ignored with {PUBLIC_URL}: the dashboard then answers at that address only"
            ));
        }

        let auth_header_parsed = auth_header_value
            .map(|header| parse_auth_header(&header).context(AUTH_HEADER))
            .transpose()?;
        let (auth_header, auth_header_display) = match auth_header_parsed {
            Some((name, display)) => (Some(name), Some(display)),
            None => (None, None),
        };
        let auth_users = set(AUTH_USERS)
            .map(|users| parse_auth_users(&users))
            .transpose()?;

        if auth_header.is_some() {
            if proxy_networks_value.is_none() {
                bail!(
                    "{AUTH_HEADER} needs an explicit {PROXY_NETWORKS}: without it, every device of the local network could forge the header"
                );
            }
        } else if auth_users.is_some() {
            bail!(
                "{AUTH_USERS} needs {AUTH_HEADER}: it names the values allowed through that header"
            );
        }

        let (installation, home_assistant_hostname, installation_warning) =
            installation(set(CONTAINER).as_deref(), set(HOSTNAME).as_deref());

        warnings.extend(installation_warning);

        // ! Behind a reverse proxy's sign-in or in Home Assistant, the password stays set at start.
        let chosen_by_the_first_visitor =
            auth_header.is_none() && installation.kind != InstallKind::HomeAssistant;

        let password = match password {
            // ! Refuses every placeholder of the docs, not only the exact example.
            Some(password) if is_example(&password) => bail!(
                "{PASSWORD} starts with \"{PASSWORD_EXAMPLE}\", the placeholder of the examples, which anyone who read them knows: set {PASSWORD} (or {PASSWORD}{FILE_SUFFIX}) to your own password, {PASSWORD_MIN_CHARS} characters or more, not an example"
            ),
            Some(password) => DashboardPassword::given_to_server(password, &data_dir),
            None if chosen_by_the_first_visitor => {
                DashboardPassword::Chosen(ChosenPassword::open(&data_dir)?)
            }
            None => bail!("{PASSWORD} is required (or {PASSWORD}{FILE_SUFFIX}): the dashboard never runs without a password; set your own, {PASSWORD_MIN_CHARS} characters or more"),
        };

        // ! Read as a value, not merely set: the Home Assistant app passes every
        // boolean option through as this exact variable regardless of its state
        // (`legacy: true` in config.yaml, since the image has no shell for bashio
        // to read `/data/options.json` itself), so an env var that is present but
        // "false" or "0" must still mean off.
        let ingress_trust = set(INGRESS_TRUST)
            .is_some_and(|value| matches!(value.trim(), "1" | "true" | "True" | "TRUE"));

        if ingress_trust && public_url.is_some() {
            bail!(
                "{INGRESS_TRUST} cannot be combined with {PUBLIC_URL}: ingress trust is for the Home Assistant app's own internal network, never behind a public HTTPS reverse proxy"
            );
        }

        if ingress_trust && auth_header.is_some() {
            bail!(
                "{INGRESS_TRUST} cannot be combined with {AUTH_HEADER}: the app running inside Home Assistant signs in through ingress, a miner elsewhere through the header"
            );
        }

        let supervisor_discovery = !set(SUPERVISOR_DISCOVERY)
            .is_some_and(|value| matches!(value.trim(), "0" | "false" | "False" | "FALSE"));

        // ! Never configurable outside the app itself: ingress trust skips
        // the password for the Supervisor's fixed peer address, which must
        // stay meaningless on a network that happens to use the
        // Supervisor's own 172.30.32.0/23 range for something else.
        if ingress_trust && installation.kind != InstallKind::HomeAssistant {
            bail!(
                "{INGRESS_TRUST} is only meaningful for the Home Assistant app itself ({CONTAINER}={}); set it only there",
                InstallKind::HomeAssistant.as_str()
            );
        }

        let access = match public_url {
            // ! Without MINER_PUBLIC_URL the header is read from the
            // connection's own address only (a proxy such as the Home
            // Assistant app on the local network), never through
            // `X-Forwarded-For`.
            None => Access::Local {
                password,
                ingress: installation.kind == InstallKind::HomeAssistant,
                ingress_trust,
                allowed_hosts,
                proxy_networks,
                auth_header,
                auth_header_display,
                auth_users,
                local_peers_only: false,
            },
            Some(url) => Access::Public {
                url: Box::new(url),
                password,
                trusted_hops,
                proxy_networks,
                auth_header,
                auth_header_display,
                auth_users,
            },
        };

        let mut env = Self {
            data_dir,
            log_dir,
            address: SocketAddr::new(host, port),
            access,
            vault_passphrase: secret(VAULT_PASSPHRASE)?,
            installation,
            home_assistant_hostname,
            supervisor_access: SupervisorAccess::choose(
                set(SUPERVISOR_SOCKET).map(PathBuf::from),
                set(SUPERVISOR_TOKEN),
            ),
            supervisor_discovery,
            frame_ancestors,
            api_url,
            site_url,
            warnings,
        };

        if env.short_password() {
            let reach = if env.access.is_public() {
                format!(", and {PUBLIC_URL} puts its sign-in on the internet")
            } else {
                String::new()
            };

            env.warnings.push(format!(
                "{PASSWORD} has fewer than {PASSWORD_MIN_CHARS} characters{reach}: choose a longer one"
            ));
        }

        if let Some((proxy_networks, auth_users)) = env.access.trusted_header_sources() {
            for network in proxy_networks {
                if network.prefix_len() < network.max_prefix_len() {
                    env.warnings.push(format!(
                        "{network} is wider than a single proxy's address: every device it reaches can forge {AUTH_HEADER}"
                    ));
                }
            }

            if auth_users.is_none() {
                env.warnings.push(format!(
                    "{AUTH_HEADER} is set without {AUTH_USERS}: any value the proxy sends signs in, so every signed-in user of your SSO is an admin here"
                ));
            }
        }

        Ok(env)
    }

    pub fn short_password(&self) -> bool {
        self.access
            .password()
            .given()
            .is_some_and(|password| password.chars().count() < PASSWORD_MIN_CHARS)
    }
}

fn installation(
    container: Option<&str>,
    hostname: Option<&str>,
) -> (Installation, Option<String>, Option<String>) {
    let Some(container) = container else {
        return (Installation::new(InstallKind::Server), None, None);
    };
    let Some(kind) = CONTAINER_KINDS
        .into_iter()
        .find(|kind| kind.as_str() == container.trim())
    else {
        let known = CONTAINER_KINDS.map(InstallKind::as_str).join(", ");

        return (
            Installation::new(InstallKind::Docker),
            None,
            Some(format!(
                "{CONTAINER}={container:?} is none of {known}: taken as {}",
                InstallKind::Docker.as_str()
            )),
        );
    };

    if kind != InstallKind::HomeAssistant {
        return (Installation::new(kind), None, None);
    }

    let validated = hostname
        .map(str::trim)
        .filter(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        .map(str::to_owned);
    let slug = validated.as_deref().map(|name| name.replace('-', "_"));
    let warning = validated.is_none().then(|| {
        format!("{HOSTNAME} is not the app's container name: the update steps cannot link to its page in Home Assistant")
    });

    (
        Installation {
            kind,
            home_assistant_slug: slug,
        },
        validated,
        warning,
    )
}

// ! Host names without a port, separated like MINER_PROXY_NETWORKS'
// values, and compared lowercase without a trailing dot, like the `Host`
// they are matched against.
fn parse_allowed_hosts(hosts: &str) -> Vec<String> {
    hosts
        .split([',', ' ', '\n', '\t'])
        .map(|host| host.trim().trim_end_matches('.').to_ascii_lowercase())
        .filter(|host| !host.is_empty())
        .collect()
}

fn read_secret(
    name: &str,
    set: &impl Fn(&str) -> Option<String>,
    read: &impl Fn(&Path) -> std::io::Result<String>,
) -> anyhow::Result<Option<String>> {
    let file_variable = format!("{name}{FILE_SUFFIX}");

    match (set(name), set(&file_variable)) {
        (Some(_), Some(_)) => bail!("set {name} or {file_variable}, not both"),
        (value, None) => Ok(value),
        (None, Some(path)) => {
            let content = read(Path::new(&path))
                .with_context(|| format!("{file_variable}: {path} could not be read"))?;
            let value = content.trim_end_matches(['\r', '\n']);

            if value.is_empty() {
                bail!("{file_variable}: {path} is empty");
            }

            Ok(Some(value.to_owned()))
        }
    }
}

fn parse_port(value: &str) -> anyhow::Result<u16> {
    match value.parse::<u16>() {
        Ok(port) if port > 0 => Ok(port),
        _ => bail!("PORT must be an integer from 1 to 65535, got {value:?}"),
    }
}

fn parse_trusted_hops(value: &str) -> anyhow::Result<usize> {
    match value.trim().parse::<usize>() {
        Ok(hops) if (1..=TRUSTED_HOPS_MAX).contains(&hops) => Ok(hops),
        _ => bail!(
            "{TRUSTED_HOPS} must be a whole number from 1 to {TRUSTED_HOPS_MAX}, got {value:?}"
        ),
    }
}

// ! A bare address is a network of one. `strict` (only with MINER_AUTH_HEADER
// set) refuses a blank value, a zero prefix or host bits set; a password-only
// server keeps the looser behaviour it always had, a warning instead.
fn parse_proxy_networks(value: &str, strict: bool) -> anyhow::Result<Vec<IpNet>> {
    let networks: Vec<IpNet> = value
        .split([',', ' ', '\n', '\t'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.parse::<IpNet>()
                .or_else(|_| part.parse::<IpAddr>().map(IpNet::from))
                .map_err(|_| {
                    anyhow::anyhow!(
                        "{PROXY_NETWORKS}: {part:?} is not an address or a network like 192.0.2.0/24 or 2001:db8::/64"
                    )
                })
        })
        .collect::<anyhow::Result<_>>()?;

    if !strict {
        return Ok(networks);
    }

    if networks.is_empty() {
        bail!("{PROXY_NETWORKS} is set but names no address or network");
    }

    for network in &networks {
        if network.prefix_len() == 0 {
            bail!(
                "{PROXY_NETWORKS}: {network} covers every address, name the proxy's own address or network instead"
            );
        }

        if network.addr() != network.network() {
            bail!(
                "{PROXY_NETWORKS}: {network} has host bits set, use {} instead",
                network.trunc()
            );
        }
    }

    Ok(networks)
}

// ! Same conditions `parse_proxy_networks` refuses with a header set, said as
// a warning instead: a password-only server keeps starting with them. A
// malformed entry (not an address or a network at all) already stopped the
// start above, in every mode, so only a blank value reaches the empty case.
fn loose_proxy_network_warnings(networks: &[IpNet]) -> Vec<String> {
    if networks.is_empty() {
        return vec![format!(
            "{PROXY_NETWORKS} is set but names no address or network"
        )];
    }

    networks
        .iter()
        .filter_map(|network| {
            if network.prefix_len() == 0 {
                Some(format!(
                    "{PROXY_NETWORKS}: {network} covers every address, name the proxy's own address or network instead"
                ))
            } else if network.addr() != network.network() {
                Some(format!(
                    "{PROXY_NETWORKS}: {network} has host bits set, use {} instead",
                    network.trunc()
                ))
            } else {
                None
            }
        })
        .collect()
}

fn parse_public_url(value: &str) -> anyhow::Result<Url> {
    let url = Url::parse(value).context("not a URL")?;

    if url.scheme() != HTTPS || url.host().is_none() {
        bail!("must be an https:// address, like https://miner.example.com");
    }

    let bare = url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none();

    if !bare {
        bail!("must be the address alone, without a path, like https://miner.example.com");
    }

    Ok(url)
}

// ! Reserved: the proxy, a browser or an HTTP library writes these itself,
// so a header reusing one of their names could never be told from the real
// one. An underscore is refused too: nginx drops such a header by default
// (`underscores_in_headers off;`), so it would never reach us at all.
fn parse_auth_header(value: &str) -> anyhow::Result<(HeaderName, String)> {
    let trimmed = value.trim();

    if trimmed.contains('_') {
        bail!(
            "{trimmed:?} has an underscore: nginx drops a header like this by default (underscores_in_headers off;), use hyphens instead, like Remote-User"
        );
    }

    let name = HeaderName::from_bytes(trimmed.as_bytes())
        .map_err(|_| anyhow::anyhow!("{trimmed:?} is not a valid HTTP header name"))?;

    if is_reserved_header(name.as_str()) {
        bail!("{trimmed:?} is used by the proxy itself, pick another header name");
    }

    Ok((name, trimmed.to_owned()))
}

fn is_reserved_header(name: &str) -> bool {
    const NAMES: [&str; 15] = [
        "host",
        "cookie",
        "authorization",
        "x-real-ip",
        "forwarded",
        "via",
        "user-agent",
        "connection",
        "origin",
        "referer",
        "x-request-id",
        "content-type",
        "cache-control",
        "cf-connecting-ip",
        "priority",
    ];

    name.starts_with("x-forwarded")
        || name.starts_with("accept")
        || name.starts_with("sec-fetch")
        || NAMES.contains(&name)
}

// ! Commas, spaces and newlines all separate values, like MINER_PROXY_NETWORKS:
// "alice bob" and "alice\nbob" are two users. Matching stays case-sensitive.
fn parse_auth_users(value: &str) -> anyhow::Result<Vec<String>> {
    let users: Vec<String> = value
        .split([',', ' ', '\n', '\t'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();

    if users.is_empty() {
        bail!("{AUTH_USERS} is set but names no value");
    }

    Ok(users)
}
