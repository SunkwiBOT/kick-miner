use reqwest::Method;
use serde_json::{json, Value};

use super::http::KickHttp;
use super::types::{saturated, text, unwrap_data};
use super::WEB_ORIGIN;
use crate::error::{Error, Result};
use crate::requests::RequestKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropProgress {
    pub campaign_id: String,
    pub reward_id: String,
    pub progress_minutes: u32,
    pub claimed: bool,
    // ! Its campaign's publisher account; none where Kick asks for no link or does not say.
    pub linked: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimOutcome {
    Claimed,
    AlreadyClaimed,
    NeedsAccountLink { connect_url: String },
    Refused(String),
}

pub async fn progress(
    http: &KickHttp,
    token: &str,
    account_id: Option<&str>,
) -> Result<Vec<DropProgress>> {
    let address = format!("{WEB_ORIGIN}/api/v1/drops/progress");
    let body = http
        .send(
            Method::GET,
            &address,
            Some(token),
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await?;
    let list = unwrap_data(&body).as_array().cloned().unwrap_or_default();

    Ok(list.iter().flat_map(parse_campaign_progress).collect())
}

// ! `GET web.kick.com/api/v1/drops/progress`: one
// record per started campaign, `progress_units` its watched minutes, and per
// reward `progress` as a 0-1 fraction of its `required_units` (a reward at
// 0.95 of 120 is at 114 minutes; a finished one is at 1).
fn parse_campaign_progress(campaign: &Value) -> Vec<DropProgress> {
    let Some(campaign_id) = text(&campaign["id"]) else {
        return Vec::new();
    };
    let linked = parse_linked(campaign);

    campaign["rewards"]
        .as_array()
        .map(|rewards| {
            rewards
                .iter()
                .filter_map(|reward| {
                    let required = reward["required_units"].as_f64()?;
                    let fraction = reward["progress"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0);

                    Some(DropProgress {
                        campaign_id: campaign_id.clone(),
                        reward_id: text(&reward["id"])?,
                        progress_minutes: saturated((fraction * required).round() as u64),
                        claimed: reward["claimed"].as_bool().unwrap_or(false),
                        linked,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

// ! `user_app_connected` is also `false` on Kick's own campaigns, which need no link: their
// `connect_url` is empty.
fn parse_linked(campaign: &Value) -> Option<bool> {
    let connected = campaign["user_app_connected"].as_bool()?;

    (connected || text(&campaign["connect_url"]).is_some()).then_some(connected)
}

// ! Sent once, win or lose: `KickHttp::send(mutate=true)` never resends it.
pub async fn claim(
    http: &KickHttp,
    token: &str,
    reward_id: &str,
    campaign_id: &str,
    account_id: Option<&str>,
) -> Result<ClaimOutcome> {
    let address = format!("{WEB_ORIGIN}/api/v1/drops/claim");
    let answer = http
        .send(
            Method::POST,
            &address,
            Some(token),
            Some(&json!({ "reward_id": reward_id, "campaign_id": campaign_id })),
            true,
            RequestKind::Api,
            account_id,
        )
        .await;

    match answer {
        Ok(body) => Ok(claim_outcome(&body)),
        Err(Error::Rejected(_, refusal)) => Ok(claim_outcome(
            &serde_json::from_str(&refusal).unwrap_or_default(),
        )),
        Err(error) => Err(error),
    }
}

// ! Success = 2xx with no `type` in `data`. A `connect_url` alongside a
// refusal means the drop's game account is not linked yet; everything else
// is a non-retryable refusal, quoted by Kick's own `type` (e.g. `INVALID_CLAIM`).
fn claim_outcome(body: &Value) -> ClaimOutcome {
    let data = unwrap_data(body);

    if let Some(connect_url) = text(&data["connect_url"]) {
        return ClaimOutcome::NeedsAccountLink { connect_url };
    }

    match text(&data["type"]) {
        None => ClaimOutcome::Claimed,
        Some(kind) if kind.to_ascii_uppercase().contains("ALREADY") => ClaimOutcome::AlreadyClaimed,
        Some(kind) => ClaimOutcome::Refused(kind),
    }
}
