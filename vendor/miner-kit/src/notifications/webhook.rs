use reqwest::header::{HeaderValue, AUTHORIZATION};
use reqwest::StatusCode;
use serde_json::{json, Value};
use url::Url;

use super::{retry_after_header, Answer, Brand, Error, Notice, Result, Shared, WebhookSettings};
use crate::local_api::webhooks::{TargetError, WebhookTarget};
use crate::requests::RequestKind;

// ! The user's own address can name them: the requests list shows no target.
const TARGET: &str = "";

pub(super) async fn send<K: RequestKind>(
    shared: &Shared<K>,
    settings: &WebhookSettings,
    notice: &Notice,
) -> Result<Answer> {
    let allow_private = shared.private_webhooks_allowed(settings.allow_local);
    let url = target(&settings.url, allow_private)?;
    let authorization = authorization(&settings.authorization)?;
    let client = if allow_private {
        &shared.client
    } else {
        &shared.public_only
    };
    let mut request = client
        .post(url)
        .json(&body(&shared.app, shared.brand, notice));

    if let Some(authorization) = authorization {
        request = request.header(AUTHORIZATION, authorization);
    }

    let response = shared
        .requests
        .start(shared.kinds.webhook, TARGET)
        .account(notice.account())
        .send(request)
        .await?;
    let status = response.status();
    let retry_after = if status == StatusCode::TOO_MANY_REQUESTS {
        retry_after_header(&response)
    } else {
        None
    };

    Ok(Answer {
        status,
        retry_after,
        pause: None,
    })
}

pub(super) fn authorization(value: &str) -> Result<Option<HeaderValue>> {
    let value = value.trim();

    if value.is_empty() {
        return Ok(None);
    }

    let mut header = HeaderValue::from_str(value)
        .map_err(|_| Error::failed("webhook Authorization is not a valid header value"))?;

    header.set_sensitive(true);

    Ok(Some(header))
}

// ! The local API's webhook rule: http(s) only, and with `allow_private` off,
// no private, loopback or link-local address (an IP written in the URL here,
// a resolved name at connect time).
pub(super) fn target(address: &str, allow_private: bool) -> Result<Url> {
    match WebhookTarget::new(address.trim(), allow_private) {
        Ok(target) => Ok(target.url().clone()),
        Err(TargetError::PrivateAddress) => Err(Error::LocalAddress),
        Err(TargetError::Invalid | TargetError::UnsupportedScheme) => {
            Err(Error::failed("webhook URL is not a valid http(s) address"))
        }
    }
}

pub fn body(app: &crate::App, brand: &'static Brand, notice: &Notice) -> Value {
    let image_url =
        super::picture(brand, &notice.context).filter(|url| super::images::on_cdn(brand, url));
    let mut body = json!({
        "app": {
            "name": app.name,
            "version": app.version,
            "url": app.repository_url,
        },
        "event": notice.event,
        "label": notice.label,
        "lead": notice.lead,
        "context": notice.event["context"],
        "image_url": image_url,
        "category_url": super::category_url(brand, &notice.context),
        "page_url": notice.page_url,
    });

    // ! Several accounts merged into this one notice (`Notifier::notify`): the event's own account
    // only names the first of them, so every one of them is listed here too.
    if !notice.merged.is_empty() {
        let mut accounts = vec![json!({
            "id": notice.account_id,
            "login": notice.account_login,
        })];

        accounts.extend(notice.merged.iter().map(|account| {
            json!({
                "id": account.id,
                "login": account.login,
            })
        }));

        body["accounts"] = Value::Array(accounts);
    }

    body
}
