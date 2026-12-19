use url::Url;

const SELF_SOURCE: &str = "'self'";

// ! Origins allowed to show the dashboard in a frame besides its own (Home Assistant's
// ingress already frames it from the same origin), for a Home Assistant « Webpage » card
// served from another address. Exact origins only: `X-Frame-Options` is dropped as soon
// as one is listed, since it cannot name more than its own origin.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct InvalidOrigin(String);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameAncestors(Vec<String>);

impl FrameAncestors {
    pub fn parse(value: &str) -> Result<Self, InvalidOrigin> {
        let mut origins = Vec::new();

        for part in value
            .split([',', ' ', '\n', '\t'])
            .filter(|part| !part.is_empty())
        {
            let origin = parse_origin(part)?;

            if !origins.contains(&origin) {
                origins.push(origin);
            }
        }

        Ok(Self(origins))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn origins(&self) -> &[String] {
        &self.0
    }

    pub fn sources(&self) -> String {
        std::iter::once(SELF_SOURCE)
            .chain(self.0.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn parse_origin(value: &str) -> Result<String, InvalidOrigin> {
    let Ok(url) = Url::parse(value) else {
        return Err(InvalidOrigin(format!(
            "{value:?} is not an address like https://homeassistant.local:8123"
        )));
    };

    if !matches!(url.scheme(), "http" | "https") {
        return Err(InvalidOrigin(format!(
            "{value:?} must start with http:// or https://"
        )));
    }

    let origin_only = url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none();

    if !origin_only {
        return Err(InvalidOrigin(format!(
            "{value:?} must be an origin only: a scheme, a host and an optional port"
        )));
    }

    Ok(url.origin().ascii_serialization())
}
