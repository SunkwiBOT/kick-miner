// ! A notice as the dashboard's browser shows it (the Notification API) when
// the app runs as a server: the same title and lines as a desktop
// notification, its picture by address (the platform's CDN), redacted.

use serde::{Deserialize, Serialize};

use super::{picture, Brand, Notice};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "BrowserNoticeType"))]
pub struct BrowserNotice {
    // ! One notification per event in every open dashboard: the browser
    // replaces one with the same tag rather than stacking it.
    pub tag: String,
    pub title: String,
    pub body: String,
    #[cfg_attr(feature = "ts", ts(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

impl BrowserNotice {
    pub fn of(brand: &Brand, notice: &Notice, tag: impl Into<String>) -> Self {
        let redact = brand.redact;

        Self {
            tag: tag.into(),
            title: redact(&notice.label).into_owned(),
            body: redact(&body(notice)).into_owned(),
            image: picture(brand, &notice.context).map(str::to_owned),
        }
    }
}

// ! Under a system or browser notification's fixed title (the event's kind): the event's sentence,
// naming its account, game and channel, then its fact, its detail and what another person wrote.
pub(crate) fn body(notice: &Notice) -> String {
    [
        Some(notice.title.clone()),
        notice
            .context
            .fact
            .as_ref()
            .map(|fact| format!("{} {}", fact.name, fact.value)),
        notice.detail.clone(),
        notice.quote.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|line| !line.is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}
