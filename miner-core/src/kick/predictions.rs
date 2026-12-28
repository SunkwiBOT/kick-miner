use jiff::Timestamp;
use miner_kit::predictions::event::{ACTIVE, CANCELED, LOCKED, RESOLVED};
use miner_kit::predictions::{PredictionEvent, PredictionOutcome};
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};

use super::http::KickHttp;
use super::types::{decode_html_entities, parse_time, text, unwrap_data, values};
use super::KICK_ORIGIN;
use crate::error::{Error, Result};
use crate::requests::RequestKind;

// ! The account's own bet on a prediction, as Kick's web client reads it
// beside the prediction (`data.user_vote`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserVote {
    pub outcome_id: Option<String>,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LatestPrediction {
    pub event: PredictionEvent,
    pub vote: Option<UserVote>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoteOutcome {
    Placed,
    // ! Kick turned the bet down (400), told apart by its own `message`.
    Refused(RefusalReason),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    // ! `message: "INVALID_ARGUMENT"`: the stake no longer fits the balance.
    NotEnoughPoints,
    // ! `message: "Invalid request"`: already voted on this prediction, or it locked first.
    AlreadyVotedOrLocked,
    Unknown,
}

fn refusal_reason(body: &str) -> RefusalReason {
    let message = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value["message"].as_str().map(str::to_owned));

    match message.as_deref() {
        Some("INVALID_ARGUMENT") => RefusalReason::NotEnoughPoints,
        Some("Invalid request") => RefusalReason::AlreadyVotedOrLocked,
        _ => RefusalReason::Unknown,
    }
}

// ! `GET kick.com/api/v2/channels/{slug}/predictions/latest` (Kick's web
// client): the channel's last prediction, open or not, `null`
// when it never ran one; 404 for a channel without channel points.
pub async fn latest(
    http: &KickHttp,
    token: &str,
    slug: &str,
    account_id: Option<&str>,
) -> Result<Option<LatestPrediction>> {
    let address = format!("{KICK_ORIGIN}/api/v2/channels/{slug}/predictions/latest");

    match http
        .send(
            Method::GET,
            &address,
            Some(token),
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await
    {
        Ok(body) => Ok(parse_latest(&body)),
        Err(Error::Status(status)) if status == StatusCode::NOT_FOUND => Ok(None),
        Err(error) => Err(error),
    }
}

// ! `POST kick.com/api/v2/channels/{slug}/predictions/vote` with
// `{ outcome_id, amount }`, as Kick's own vote form sends it.
pub async fn vote(
    http: &KickHttp,
    token: &str,
    slug: &str,
    outcome_id: &str,
    amount: i64,
    account_id: Option<&str>,
) -> Result<VoteOutcome> {
    let address = format!("{KICK_ORIGIN}/api/v2/channels/{slug}/predictions/vote");
    let body = json!({ "outcome_id": outcome_id, "amount": amount });

    match http
        .send(
            Method::POST,
            &address,
            Some(token),
            Some(&body),
            true,
            RequestKind::Api,
            account_id,
        )
        .await
    {
        Ok(_) => Ok(VoteOutcome::Placed),
        Err(Error::Rejected(status, body)) if status == StatusCode::BAD_REQUEST => {
            Ok(VoteOutcome::Refused(refusal_reason(&body)))
        }
        Err(Error::Status(status)) if status == StatusCode::BAD_REQUEST => {
            Ok(VoteOutcome::Refused(RefusalReason::Unknown))
        }
        Err(error) => Err(error),
    }
}

pub fn parse_latest(body: &Value) -> Option<LatestPrediction> {
    let data = unwrap_data(body);
    let event = parse_prediction(&data["prediction"])?;
    let vote = &data["user_vote"];
    let vote = vote.is_object().then(|| UserVote {
        outcome_id: text(&vote["outcome_id"]),
        amount: vote["total_vote_amount"].as_i64().unwrap_or(0),
    });

    Some(LatestPrediction { event, vote })
}

// ! Kick spells the cancelled state with two L; the shared history keeps one name per state.
fn status(state: &str) -> Option<&'static str> {
    match state {
        "ACTIVE" => Some(ACTIVE),
        "LOCKED" => Some(LOCKED),
        "RESOLVED" => Some(RESOLVED),
        "CANCELLED" | "CANCELED" => Some(CANCELED),
        _ => None,
    }
}

pub fn parse_prediction(value: &Value) -> Option<PredictionEvent> {
    let id = text(&value["id"])?;
    let created_at: Timestamp = parse_time(&value["created_at"])?;
    let status = status(value["state"].as_str()?)?;
    let outcomes: Vec<PredictionOutcome> = values(&value["outcomes"])
        .filter_map(parse_outcome)
        .collect();

    if outcomes.is_empty() {
        return None;
    }

    let mut event = PredictionEvent {
        id,
        channel_id: value["channel_id"].as_u64()?.to_string(),
        title: decode_html_entities(text(&value["title"]).unwrap_or_default().trim()).into_owned(),
        status: status.to_owned(),
        created_at,
        window_seconds: value["duration"].as_i64().unwrap_or(0),
        outcomes,
        locked_at: parse_time(&value["locked_at"]),
        ended_at: None,
        winning_outcome_id: text(&value["winning_outcome_id"]),
    };

    if event.ended() {
        event.ended_at = parse_time(&value["updated_at"]);
    }

    event.update_outcomes();

    Some(event)
}

fn parse_outcome(value: &Value) -> Option<PredictionOutcome> {
    let top_bets = || values(&value["top_users"]).filter_map(|user| user["amount"].as_i64());

    Some(PredictionOutcome {
        id: text(&value["id"])?,
        title: decode_html_entities(&text(&value["title"]).unwrap_or_default()).into_owned(),
        color: String::new(),
        total_users: value["vote_count"].as_i64().unwrap_or(0),
        total_points: value["total_vote_amount"].as_i64().unwrap_or(0),
        top_points: top_bets().max().unwrap_or(0),
        top_sum: top_bets().sum(),
        percentage_users: 0.0,
        odds: 0.0,
        odds_percentage: 0.0,
    })
}
