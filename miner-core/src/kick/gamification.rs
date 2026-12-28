use jiff::Timestamp;
use reqwest::Method;
use serde_json::Value;

use super::http::KickHttp;
use super::types::{decode_html_entities, parse_time, saturated, text, unwrap_data, values};
use super::WEB_ORIGIN;
use crate::domain::{StreakDay, StreakDayState};
use crate::error::{Error, Result};
use crate::requests::RequestKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserLevel {
    pub user_id: u64,
    pub level: u32,
    pub progress_xp: u32,
    pub xp_to_next_level: u32,
    pub total_xp: u64,
    pub badge_image_url: Option<String>,
}

pub async fn level(http: &KickHttp, token: &str, account_id: Option<&str>) -> Result<UserLevel> {
    let address = format!("{WEB_ORIGIN}/api/v1/gamification/user/level");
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

    parse_level(&body)
}

fn parse_level(body: &Value) -> Result<UserLevel> {
    let data = unwrap_data(body);

    Ok(UserLevel {
        user_id: data["user_id"]
            .as_u64()
            .ok_or_else(|| Error::InvalidResponse("level user_id missing".into()))?,
        level: data["level"].as_u64().unwrap_or(0) as u32,
        progress_xp: data["progress_xp"].as_u64().unwrap_or(0) as u32,
        xp_to_next_level: data["xp_to_next_level"].as_u64().unwrap_or(0) as u32,
        total_xp: data["total_xp"].as_u64().unwrap_or(0),
        badge_image_url: text(&data["badge"]["image_url"]),
    })
}

// ! The week kick.com's own streak card asks for and judges the streak by.
const STREAK_WINDOW_DAYS: u32 = 7;

// ! The endpoint is `/gamification/streak`, with no `/users/{id}/` segment.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Streak {
    // ! 0 once lost, as kick.com shows it.
    pub current_streak: u32,
    // ! The week kick.com's card shows, its days to come included; empty without a streak.
    pub week: Vec<StreakDay>,
    pub recharges: u32,
    // ! The missed days a recharge can still give back.
    pub missed_days: Option<u32>,
    // ! `None` when Kick did not say, or said it in a word not known here.
    pub today_done: Option<bool>,
}

pub async fn streak(http: &KickHttp, token: &str, account_id: Option<&str>) -> Result<Streak> {
    let address =
        format!("{WEB_ORIGIN}/api/v1/gamification/streak?window_size={STREAK_WINDOW_DAYS}");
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

    Ok(parse_streak(&body))
}

fn parse_streak(body: &Value) -> Streak {
    let data = unwrap_data(body);
    let window = &data["window"];
    let recharge = &data["recharge"];
    let recharges = count(&recharge["balance"]);
    let days: Vec<StreakDay> = values(&window["previous_cells"])
        .chain(values(&window["cells"]))
        .filter_map(parse_day)
        .collect();
    let today = days
        .iter()
        .position(|day| day.state == StreakDayState::Today);
    // ! Kick keeps the old count in `current_streak` until the next Daily Reward: like its own site,
    // a missed day right before the pending one ends the streak, unless a recharge can still save it.
    let missed = today
        .and_then(|today| days[..today].last())
        .is_some_and(|before| before.state == StreakDayState::Missed);
    let rechargeable = recharges > 0
        && recharge
            .get("unavailable_reason")
            .is_some_and(Value::is_null);
    let current_streak = if missed && !rechargeable {
        0
    } else {
        count(&data["current_streak"])
    };

    Streak {
        current_streak,
        week: if current_streak == 0 {
            Vec::new()
        } else {
            week(window)
        },
        recharges,
        missed_days: (missed && rechargeable).then(|| {
            let gap = &recharge["gap"];

            count(&gap["end"]).saturating_sub(count(&gap["start"])) + 1
        }),
        today_done: values(&window["previous_cells"])
            .chain(values(&window["cells"]))
            .filter_map(|cell| cell["status"].as_str())
            .filter(|status| *status != "future")
            .last()
            .and_then(|status| match status {
                "claimed" => Some(true),
                "pending" => Some(false),
                _ => None,
            }),
    }
}

fn count(value: &Value) -> u32 {
    value.as_u64().map_or(0, saturated)
}

fn parse_day(cell: &Value) -> Option<StreakDay> {
    Some(StreakDay {
        number: count(&cell["streak_number"]),
        state: match cell["status"].as_str()? {
            "claimed" => StreakDayState::Kept,
            "recharged" => StreakDayState::Recharged,
            "missing" => StreakDayState::Missed,
            "pending" => StreakDayState::Today,
            "future" => StreakDayState::Coming,
            _ => return None,
        },
    })
}

// ! Kick sends the days up to today: its card fills the week with the ones to come.
fn week(window: &Value) -> Vec<StreakDay> {
    let mut days: Vec<StreakDay> = values(&window["cells"]).filter_map(parse_day).collect();

    while let Some(last) = days
        .last()
        .filter(|_| days.len() < STREAK_WINDOW_DAYS as usize)
    {
        days.push(StreakDay {
            number: last.number + 1,
            state: StreakDayState::Coming,
        });
    }

    days
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Challenge {
    pub id: String,
    pub name: String,
    pub recurrence: String,
    pub progress: u64,
    pub threshold: u64,
    pub claimed_at: Option<Timestamp>,
    // ! The event's own window; absent for the standing Daily Reward.
    pub ends_at: Option<Timestamp>,
    // ! `progress` and `threshold` count watched minutes: `condition.type` is
    // `watch_time_minutes`. Any other type counts something else, shown bare.
    pub in_minutes: bool,
    // ! Claiming it is what counts the day for the streak: the Daily Reward.
    pub keeps_streak: bool,
}

impl Challenge {
    pub fn is_daily(&self) -> bool {
        self.recurrence == "daily"
    }

    // ! `claimed_at == null && progress >= threshold`, never the `status`
    // string: its values are undocumented and no reliable mapping of them
    // is known.
    pub fn eligible(&self) -> bool {
        self.claimed_at.is_none() && self.progress >= self.threshold
    }
}

pub async fn challenges(
    http: &KickHttp,
    token: &str,
    account_id: Option<&str>,
) -> Result<Vec<Challenge>> {
    let address = format!("{WEB_ORIGIN}/api/v1/gamification/challenges");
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

    Ok(list.iter().filter_map(parse_challenge).collect())
}

fn parse_challenge(record: &Value) -> Option<Challenge> {
    let recurrence = text(&record["recurrence"]).unwrap_or_default();

    Some(Challenge {
        id: text(&record["id"])?,
        name: decode_html_entities(&text(&record["name"]).unwrap_or_default()).into_owned(),
        keeps_streak: record["contributes_to_streak"]
            .as_bool()
            .unwrap_or(recurrence == "daily"),
        recurrence,
        progress: record["condition"]["progress"].as_u64().unwrap_or(0),
        threshold: record["condition"]["threshold"].as_u64().unwrap_or(0),
        claimed_at: parse_time(&record["claimed_at"]),
        ends_at: parse_time(&record["window"]["ends_at"]),
        in_minutes: record["condition"]["type"].as_str() == Some("watch_time_minutes"),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChallengeClaim {
    pub reward_name: Option<String>,
    pub rarity: Option<String>,
    pub card_url: Option<String>,
    pub thumbnail_url: Option<String>,
}

impl ChallengeClaim {
    // ! The square shield: the card is a poster whose drawing cannot be read
    // at the height of a line, where every page shows it.
    pub fn picture(&self) -> Option<String> {
        self.thumbnail_url.clone().or_else(|| self.card_url.clone())
    }
}

// ! Field names are not fixed or documented: they are read defensively from
// whichever of these the claim answer actually carries. Kick's
// `winner` object carries no `name` field at all, only
// `id`/`rarity`/`card_url`/`thumbnail_url`: the name has to come out of the
// asset filename (`GLORP_Common_card_<hash>.png` → "GLORP").
pub async fn claim_challenge(
    http: &KickHttp,
    token: &str,
    id: &str,
    account_id: Option<&str>,
) -> Result<ChallengeClaim> {
    let address = format!("{WEB_ORIGIN}/api/v1/gamification/challenges/{id}/claim");
    let body = http
        .send(
            Method::POST,
            &address,
            Some(token),
            None,
            true,
            RequestKind::Api,
            account_id,
        )
        .await?;

    Ok(parse_challenge_claim(&body))
}

// ! The asset filename's first underscore-separated segment is the item's
// name (`GLORP_Common_shield_<hash>.png` → "GLORP"): verified against every
// collectible name this account could unlock, not just the one it won.
fn name_from_asset_url(url: &str) -> Option<String> {
    let file = url.rsplit('/').next()?;
    let name = file.split('_').next()?;

    (!name.is_empty() && name != file).then(|| name.to_owned())
}

fn parse_challenge_claim(body: &Value) -> ChallengeClaim {
    let data = unwrap_data(body);

    for candidate in [&data["winner"], &data["reward"], &data["item"], data] {
        let card_url = text(&candidate["card_url"]);
        let thumbnail_url = text(&candidate["thumbnail_url"]);
        let name = text(&candidate["name"])
            .map(|name| decode_html_entities(&name).into_owned())
            .or_else(|| card_url.as_deref().and_then(name_from_asset_url))
            .or_else(|| thumbnail_url.as_deref().and_then(name_from_asset_url));
        let rarity = text(&candidate["rarity"]);

        if name.is_some() || rarity.is_some() || card_url.is_some() || thumbnail_url.is_some() {
            return ChallengeClaim {
                reward_name: name,
                rarity,
                card_url,
                thumbnail_url,
            };
        }
    }

    ChallengeClaim::default()
}
