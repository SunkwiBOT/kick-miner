// ! The product site the app's links point to, the one rule both the backend
// (which links it opens, which `webUrl` it keeps) and the dashboard (which
// address it builds, through the snapshot) follow: the real site, or, while
// the app talks to a test server on this machine, that server's test site.

use url::Url;

// ! The test site beside a test server on this machine (`MINER_API_URL` on
// loopback); without it, the test server's own origin.
pub const SITE_URL_VARIABLE: &str = "MINER_SITE_URL";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SiteError {
    #[error("{SITE_URL_VARIABLE} is not an http address on this machine")]
    NotOnThisMachine,
    #[error("{SITE_URL_VARIABLE} needs a test server on this machine (an http address on this machine in MINER_API_URL)")]
    NoTestServer,
}

pub fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(name)) => name.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

// ! `api` is the API the app talks to, `test_site` the value of
// `SITE_URL_VARIABLE`: the real site unless `api` is on this machine.
pub fn effective_site(real: &Url, api: &Url, test_site: Option<&str>) -> Result<Url, SiteError> {
    let test_server = is_loopback(api);

    match test_site {
        Some(value) => {
            let site = Url::parse(value)
                .ok()
                .filter(|site| matches!(site.scheme(), "http" | "https") && is_loopback(site))
                .ok_or(SiteError::NotOnThisMachine)?;

            if test_server {
                Ok(origin_of(&site))
            } else {
                Err(SiteError::NoTestServer)
            }
        }
        None if test_server => Ok(origin_of(api)),
        None => Ok(real.clone()),
    }
}

// ! A link of the site: the same scheme, host and port, whatever its path.
pub fn same_site(site: &Url, url: &Url) -> bool {
    url.username().is_empty() && url.password().is_none() && url.origin() == site.origin()
}

fn origin_of(url: &Url) -> Url {
    let mut origin = url.clone();

    origin.set_path("");
    origin.set_query(None);
    origin.set_fragment(None);
    origin
}
