use crate::api::{ForwardedHeader, WatchSocketHost};
use crate::config::FarmRowKind;
use crate::error::ErrorCode;
use crate::events::{EventContext, EventKind, MinerEvent, MinerKind, Notice, PauseReason};
use crate::scheduler::{IdleReason, PointsPause, PointsReason};
use jiff::Timestamp;
use miner_kit::predictions::{BetResult, Skip};

pub(crate) enum Text {
    Plain(&'static str),
    Plural {
        input: &'static str,
        variants: &'static [(&'static str, &'static str)],
    },
}

include!(concat!(env!("OUT_DIR"), "/texts.rs"));

pub const AUTO: &str = "AUTO";
pub const FALLBACK: &str = "en";
const OTHER: &str = "*";

pub fn resolve(setting: &str) -> &'static str {
    if setting != AUTO {
        if let Some(tag) = known(setting) {
            return tag;
        }
    }

    sys_locale::get_locales()
        .find_map(|candidate| matched(&candidate))
        .unwrap_or(FALLBACK)
}

pub fn is_known(tag: &str) -> bool {
    known(tag).is_some()
}

fn known(tag: &str) -> Option<&'static str> {
    TEXTS
        .iter()
        .map(|(known, _)| *known)
        .find(|known| known.eq_ignore_ascii_case(tag))
}

// ! A browser's own `Accept-Language`, in its order of preference: the
// language of a page the server renders itself, before the dashboard loads.
pub fn from_accept_language(value: &str) -> &'static str {
    value
        .split(',')
        .filter_map(|part| part.split(';').next())
        .map(str::trim)
        .find_map(matched)
        .unwrap_or(FALLBACK)
}

// ! The server's admission refusals, the only ones a browser can meet while
// opening the dashboard itself: no page asset loads past the same refusal,
// so the server renders this text in a page of its own.
pub fn refusal_text(language: &str, code: ErrorCode) -> Option<String> {
    let key = match code {
        ErrorCode::HttpsRequired => "error_https_required",
        ErrorCode::ForwardedForRequired => "error_forwarded_for_required",
        ErrorCode::ProxyNotLocal => "error_proxy_not_local",
        ErrorCode::HostNotAllowed => "error_host_not_allowed",
        _ => return None,
    };

    Some(text(
        language,
        key,
        &[("forwardedForHeader", ForwardedHeader::For.name())],
    ))
}

fn matched(candidate: &str) -> Option<&'static str> {
    let lower = candidate
        .split(['.', '@'])
        .next()?
        .replace('_', "-")
        .to_ascii_lowercase();

    if lower.is_empty() || lower == "c" || lower == "posix" {
        return None;
    }

    if let Some(tag) = known(&lower) {
        return Some(tag);
    }

    if lower.starts_with("es") {
        return known(if lower.contains("es-es") {
            "es-ES"
        } else {
            "es-419"
        });
    }

    if lower.starts_with("pt") {
        return known(if lower.contains("br") {
            "pt-BR"
        } else {
            "pt-PT"
        });
    }

    if lower.starts_with("zh") {
        let traditional = ["tw", "hant", "hk"].iter().any(|part| lower.contains(part));

        return known(if traditional { "zh-TW" } else { "zh-CN" });
    }

    if lower.starts_with("no") || lower.starts_with("nn") {
        return known("nb");
    }

    known(lower.split('-').next()?)
}

fn lookup(language: &str, key: &str) -> Option<&'static Text> {
    TEXTS
        .iter()
        .find(|(tag, _)| *tag == language)?
        .1
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, text)| text)
}

// ! The categories of `Intl.PluralRules` for a whole number, the ones the
// dashboard picks its variant with.
fn plural_category(language: &str, count: i64) -> &'static str {
    let n = count.unsigned_abs();
    let (ten, hundred) = (n % 10, n % 100);
    let few = (2..=4).contains(&ten) && !(12..=14).contains(&hundred);

    match language {
        "zh-CN" | "zh-TW" | "ja" | "ko" | "th" | "vi" | "id" => "other",
        "ru" | "uk" if ten == 1 && hundred != 11 => "one",
        "ru" | "uk" | "pl" if few => "few",
        "ru" | "uk" => "many",
        "pl" if n == 1 => "one",
        "pl" => "many",
        "cs" if n == 1 => "one",
        "cs" if (2..=4).contains(&n) => "few",
        "ro" if n == 1 => "one",
        "ro" if n == 0 || (1..=19).contains(&hundred) => "few",
        "fr" | "pt-BR" if n <= 1 => "one",
        "fr" | "pt-BR" | "pt-PT" | "es-ES" | "es-419" | "it"
            if n != 0 && n.is_multiple_of(1_000_000) =>
        {
            "many"
        }
        _ if n == 1 => "one",
        _ => "other",
    }
}

// ! Mirrors the dashboard's own relative-time rule (minutes under an hour,
// then hours, then days), from the same `time_in_*` keys.
fn relative_in(language: &str, until: Timestamp, now: Timestamp) -> String {
    let seconds = until.duration_since(now).as_secs().max(0);
    let minutes = (seconds as f64 / 60.0).round() as i64;

    if minutes < 60 {
        return text(
            language,
            "time_in_minutes",
            &[("minutesCount", &minutes.to_string())],
        );
    }

    let hours = (seconds as f64 / 3600.0).round() as i64;

    if hours < 48 {
        return text(
            language,
            "time_in_hours",
            &[("hoursCount", &hours.to_string())],
        );
    }

    let days = (seconds as f64 / 86400.0).round() as i64;

    text(
        language,
        "time_in_days",
        &[("daysCount", &days.to_string())],
    )
}

fn pattern(language: &str, text: &'static Text, args: &[(&str, &str)]) -> &'static str {
    match text {
        Text::Plain(text) => text,
        Text::Plural { input, variants } => {
            let category = args
                .iter()
                .find(|(name, _)| name == input)
                .and_then(|(_, value)| value.parse::<i64>().ok())
                .map_or(OTHER, |count| plural_category(language, count));
            let variant = |wanted: &str| {
                variants
                    .iter()
                    .find(|(category, _)| *category == wanted)
                    .map(|(_, text)| *text)
            };

            variant(category)
                .or_else(|| variant(OTHER))
                .unwrap_or_default()
        }
    }
}

// ! One pass: a value is never read as a placeholder.
pub fn text(language: &str, key: &str, args: &[(&str, &str)]) -> String {
    let template = lookup(language, key)
        .map(|text| pattern(language, text, args))
        .or_else(|| lookup(FALLBACK, key).map(|text| pattern(FALLBACK, text, args)))
        .unwrap_or(key);
    let mut out = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let value = after.find('}').and_then(|close| {
            let name = &after[..close];
            args.iter()
                .find(|(arg, _)| *arg == name)
                .map(|(_, value)| (*value, close))
        });

        match value {
            Some((value, close)) => {
                out.push_str(value);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }

    out.push_str(rest);

    out
}

fn group_separator(language: &str) -> &'static str {
    match language {
        "fr" => "\u{202f}",
        "pt-PT" | "cs" | "pl" | "ru" | "uk" | "bg" | "hu" | "sv" | "nb" | "fi" => "\u{a0}",
        "de" | "nl" | "it" | "es-ES" | "pt-BR" | "id" | "tr" | "el" | "ro" | "da" | "vi" => ".",
        _ => ",",
    }
}

// ! « 1,85 », two digits after the point as the dashboard writes them.
pub fn odds(language: &str, value: f64) -> String {
    let hundredths = (value * 100.0).round() as i64;
    let point = match group_separator(language) {
        "," => ".",
        _ => ",",
    };

    format!(
        "{}{point}{:02}",
        number(language, hundredths / 100),
        hundredths % 100
    )
}

pub fn number(language: &str, value: i64) -> String {
    let separator = group_separator(language);

    // ! "1500", not "1 500": these languages group from five digits.
    let min_grouped = match language {
        "es-ES" | "pt-PT" | "it" | "pl" | "hu" | "bg" => 5,
        _ => 4,
    };

    let minus = match language {
        "sv" | "nb" | "fi" => "\u{2212}",
        _ => "-",
    };

    let digits = value.unsigned_abs().to_string();
    let grouped = digits.len() >= min_grouped;
    let mut out = String::new();

    if value < 0 {
        out.push_str(minus);
    }

    for (index, digit) in digits.chars().enumerate() {
        if grouped && index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push_str(separator);
        }

        out.push(digit);
    }

    out
}

pub fn kind_label(language: &str, kind: EventKind) -> String {
    let key = match kind {
        EventKind::Info => "event_kind_info",
        EventKind::Error => "event_kind_error",
        EventKind::WatchStarted => "event_kind_watch_started",
        EventKind::WatchStopped => "event_kind_watch_stopped",
        EventKind::DropProgress => "event_kind_drop_progress",
        EventKind::DropClaimed => "event_kind_drop_claimed",
        EventKind::CampaignFinished => "event_kind_campaign_finished",
        EventKind::DropReady => "event_kind_drop_ready",
        EventKind::CampaignReady => "event_kind_campaign_ready",
        EventKind::CampaignSetAside => "event_kind_campaign_set_aside",
        EventKind::CampaignRetried => "event_kind_campaign_retried",
        EventKind::DropUnlinked => "event_kind_drop_unlinked",
        EventKind::CampaignUnlinked => "event_kind_campaign_unlinked",
        EventKind::PointsEarned => "event_kind_points_earned",
        EventKind::PointsSpent => "event_kind_points_spent",
        EventKind::PredictionPlaced => "event_kind_prediction_placed",
        EventKind::PredictionSkipped => "event_kind_prediction_skipped",
        EventKind::PredictionResult => "event_kind_prediction_result",
        EventKind::BettingStopped => "event_kind_betting_stopped",
        EventKind::ChatMention => "event_kind_chat_mention",
        EventKind::StreamOnline => "event_kind_stream_online",
        EventKind::StreamOffline => "event_kind_stream_offline",
        EventKind::SessionExpired => "event_kind_session_expired",
        EventKind::LoginCompleted => "event_kind_login_completed",
        EventKind::LoginRefreshed => "event_kind_login_refreshed",
        EventKind::UpdateAvailable => "event_kind_update_available",
        EventKind::VersionUpdated => "event_kind_version_updated",
        EventKind::Paused => "event_kind_paused",
        EventKind::Resumed => "event_kind_resumed",
        EventKind::LevelUp => "event_kind_level_up",
        EventKind::RewardClaimed => "event_kind_reward_claimed",
        EventKind::MilestoneReached => "event_kind_milestone_reached",
    };

    text(language, key, &[])
}

// ! No reason: an event kept from before it was told.
fn watch_idle_key(reason: Option<IdleReason>) -> &'static str {
    match reason {
        Some(IdleReason::Listed) => "ev_watch_idle_listed",
        Some(IdleReason::Followed) => "ev_watch_idle_followed",
        Some(IdleReason::MostViewed) => "ev_watch_idle_most_viewed",
        None => "ev_watch_idle",
    }
}

fn watch_points_key(reason: PointsReason) -> &'static str {
    match reason {
        PointsReason::Goal => "ev_watch_points_goal",
        PointsReason::Subscribed => "ev_watch_points_subscribed",
        PointsReason::Balance => "ev_watch_points_balance",
        PointsReason::ListOrder => "ev_watch_points_list_order",
        PointsReason::MilestoneReached => "ev_watch_points_milestone_reached",
        PointsReason::Followed => "ev_watch_points_followed",
    }
}

fn no_bet_reason(language: &str, skip: Skip, context: &EventContext) -> Option<String> {
    let count = |value: i64| number(language, value);
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));
    let minimum = context.required.map(|minimum| count(i64::from(minimum)));

    match skip {
        Skip::PredictionsOff => say("ev_no_bet_predictions_off", &[]),
        Skip::Paused => say("ev_no_bet_paused", &[]),
        Skip::NotEnoughPoints => say(
            "ev_no_bet_not_enough_points",
            &[
                ("balance", &count(context.balance?)),
                ("minimum", &minimum?),
            ],
        ),
        Skip::TooFewBettors => say(
            "ev_no_bet_too_few_bettors",
            &[
                ("bettors", &count(i64::from(context.count?))),
                ("minimum", &minimum?),
            ],
        ),
        Skip::NoOutcome => say("ev_no_bet_no_outcome", &[]),
        Skip::Filtered => say("ev_no_bet_filtered", &[]),
        Skip::StakeTooSmall => say("ev_no_bet_stake_too_small", &[("minimum", &minimum?)]),
        Skip::ClosedBeforeBetTime => say("ev_no_bet_closed_before_bet_time", &[]),
        Skip::BetRefused => say("ev_no_bet_bet_refused", &[]),
        Skip::BetFailed => None,
        Skip::Excluded => say("ev_no_bet_excluded", &[]),
        Skip::TitleFiltered => say("ev_no_bet_title_filtered", &[]),
        Skip::OutcomeNotFound => say("ev_no_bet_outcome_not_found", &[]),
        Skip::OutcomeAmbiguous => say("ev_no_bet_outcome_ambiguous", &[]),
        Skip::NoRule => say("ev_no_bet_no_rule", &[]),
        Skip::RuleNotDrawn => say("ev_no_bet_rule_not_drawn", &[]),
        Skip::OddsTooLow => say("ev_no_bet_odds_too_low", &[]),
        Skip::LossLimit => say("ev_no_bet_loss_limit", &[]),
        Skip::LossCountUnread => say("ev_no_bet_loss_count_unread", &[]),
        Skip::NothingToWin => say("ev_no_bet_nothing_to_win", &[]),
    }
}

// ! The label of an event, its kind's but for the reminder of Drops still to claim.
pub fn event_label(language: &str, event: &MinerEvent) -> String {
    if event.kind == EventKind::DropReady && event.context.reminder == Some(true) {
        text(language, "event_kind_drop_ready_reminder", &[])
    } else {
        kind_label(language, event.kind)
    }
}

// ! Drops ready to claim, or their reminder: the only one by its name, several by their count and
// the campaign they share, if any.
fn ready_line(language: &str, event: &MinerEvent) -> Option<String> {
    let context = &event.context;
    let drops = number(language, i64::from(context.count.unwrap_or(1)));
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));

    if context.reminder == Some(true) {
        let time = relative_in(language, context.ends_at?, event.at);

        return match context.drop_name.as_deref() {
            Some(drop) => say("ev_drop_ready_reminder", &[("drop", drop), ("time", &time)]),
            None => say(
                "ev_drops_ready_reminder",
                &[("drops", &drops), ("time", &time)],
            ),
        };
    }

    match (
        context.drop_name.as_deref(),
        context.campaign_name.as_deref(),
    ) {
        (Some(drop), Some(campaign)) => {
            say("ev_drop_ready", &[("drop", drop), ("campaign", campaign)])
        }
        (None, Some(campaign)) => say(
            if event.kind == EventKind::CampaignReady {
                "ev_campaign_ready"
            } else {
                "ev_drops_ready"
            },
            &[("drops", &drops), ("campaign", campaign)],
        ),
        _ => say("ev_drops_ready_many", &[("drops", &drops)]),
    }
}

fn ready_notice(language: &str, event: &MinerEvent, account: &str) -> Option<String> {
    let context = &event.context;
    let drops = number(language, i64::from(context.count.unwrap_or(1)));
    let say = |key: &str, args: &[(&str, &str)]| {
        let mut all = vec![("account", account)];

        all.extend_from_slice(args);

        Some(text(language, key, &all))
    };

    if context.reminder == Some(true) {
        let time = relative_in(language, context.ends_at?, event.at);

        return match context.drop_name.as_deref() {
            Some(drop) => say(
                "ev_notice_drop_ready_reminder",
                &[("drop", drop), ("time", &time)],
            ),
            None => say(
                "ev_notice_drops_ready_reminder",
                &[("drops", &drops), ("time", &time)],
            ),
        };
    }

    match (
        context.drop_name.as_deref(),
        context.campaign_name.as_deref(),
        context.category.as_deref(),
    ) {
        (Some(drop), Some(campaign), Some(game)) => say(
            "ev_notice_drop_ready",
            &[("drop", drop), ("campaign", campaign), ("game", game)],
        ),
        (None, Some(campaign), _) => say(
            if event.kind == EventKind::CampaignReady {
                "ev_notice_campaign_ready"
            } else {
                "ev_notice_drops_ready"
            },
            &[("drops", &drops), ("campaign", campaign)],
        ),
        _ => say("ev_notice_drops_ready_many", &[("drops", &drops)]),
    }
}

pub fn event_text(language: &str, event: &MinerEvent) -> String {
    let context = &event.context;
    let channel = context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|name| !name.is_empty());
    let drop = context.drop_name.as_deref();
    let campaign = context.campaign_name.as_deref();
    let count = |value: i64| number(language, value);
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));

    let sentence = match event.kind {
        EventKind::WatchStarted => match (channel, campaign, context.watch_reason) {
            (Some(channel), Some(campaign), _) => say(
                "ev_watch_drop",
                &[("channel", channel), ("campaign", campaign)],
            ),
            (Some(channel), None, Some(reason)) => {
                say(watch_points_key(reason), &[("channel", channel)])
            }
            (Some(channel), None, None) if context.miner == Some(MinerKind::Level) => {
                say(watch_idle_key(context.idle_reason), &[("channel", channel)])
            }
            _ => None,
        },
        EventKind::WatchStopped => {
            channel.and_then(|channel| say("ev_watch_stopped", &[("channel", channel)]))
        }
        EventKind::ChatMention => match (channel, context.chatter.as_deref()) {
            (Some(channel), Some(chatter)) => say(
                "ev_chat_mention",
                &[("channel", channel), ("chatter", chatter)],
            ),
            _ => None,
        },
        EventKind::DropClaimed => match (drop, campaign) {
            (Some(drop), Some(campaign)) => {
                say("ev_drop_claimed", &[("drop", drop), ("campaign", campaign)])
            }
            _ => None,
        },
        EventKind::DropReady | EventKind::CampaignReady => ready_line(language, event),
        EventKind::CampaignFinished => {
            campaign.and_then(|campaign| say("ev_campaign_finished", &[("campaign", campaign)]))
        }
        EventKind::DropProgress => match (drop, context.current, context.required) {
            (Some(drop), Some(current), Some(required)) => say(
                "ev_drop_progress",
                &[
                    ("drop", drop),
                    ("current", &count(i64::from(current))),
                    ("required", &count(i64::from(required))),
                ],
            ),
            (None, Some(current), Some(required)) => say(
                "ev_drop_progress_unknown",
                &[
                    ("current", &count(i64::from(current))),
                    ("required", &count(i64::from(required))),
                ],
            ),
            _ => None,
        },
        EventKind::PointsEarned => match (channel, context.earned) {
            (Some(channel), Some(earned)) => say(
                "ev_points",
                &[
                    ("channel", channel),
                    ("points", &count(earned)),
                    ("count", &earned.to_string()),
                ],
            ),
            _ => None,
        },
        EventKind::PointsSpent => match (channel, context.spent, context.balance) {
            (Some(channel), Some(spent), _) => say(
                "ev_points_spent",
                &[
                    ("channel", channel),
                    ("points", &count(spent)),
                    ("count", &spent.to_string()),
                ],
            ),
            (Some(channel), None, Some(balance)) => say(
                "ev_points_spent_balance",
                &[("channel", channel), ("balance", &count(balance))],
            ),
            _ => None,
        },
        EventKind::StreamOnline => {
            channel.and_then(|channel| say("ev_online", &[("channel", channel)]))
        }
        EventKind::StreamOffline => {
            channel.and_then(|channel| say("ev_offline", &[("channel", channel)]))
        }
        EventKind::PredictionPlaced => match (channel, context.points) {
            (Some(channel), Some(points)) => say(
                "ev_bet_placed",
                &[
                    ("channel", channel),
                    ("points", &count(points)),
                    ("count", &points.to_string()),
                    ("outcome", context.outcome.as_deref().unwrap_or_default()),
                ],
            ),
            _ => None,
        },
        EventKind::BettingStopped => match (channel, context.points) {
            (Some(channel), Some(lost)) => say(
                "ev_betting_stopped",
                &[
                    ("channel", channel),
                    ("points", &count(lost)),
                    ("count", &lost.to_string()),
                ],
            ),
            _ => None,
        },
        EventKind::PredictionSkipped => match (channel, context.skip) {
            (Some(channel), Some(skip)) => no_bet_reason(language, skip, context)
                .and_then(|reason| say("ev_no_bet", &[("channel", channel), ("reason", &reason)])),
            _ => None,
        },
        EventKind::PredictionResult => match context.bet_result {
            Some(BetResult::Win) => {
                let won = context.points_won.unwrap_or_default();

                say(
                    "ev_bet_won",
                    &[("points", &count(won)), ("count", &won.to_string())],
                )
            }
            Some(BetResult::Lose) => {
                let lost = context.staked.unwrap_or_default();

                say(
                    "ev_bet_lost",
                    &[("points", &count(lost)), ("count", &lost.to_string())],
                )
            }
            Some(BetResult::Refund) => say("ev_bet_refund", &[]),
            None => context
                .staked
                .and_then(|staked| say("ev_bet_unanswered_short", &[("points", &count(staked))])),
        },
        EventKind::LoginCompleted | EventKind::LoginRefreshed => {
            let key = if event.kind == EventKind::LoginRefreshed {
                "ev_login_refreshed"
            } else {
                "ev_login"
            };

            say(key, &[("login", event.account_label())])
        }
        EventKind::SessionExpired => say("ev_session_expired", &[]),
        EventKind::UpdateAvailable => context
            .version
            .as_deref()
            .and_then(|version| say("ev_update_available", &[("version", version)])),
        EventKind::VersionUpdated => match (
            context.version.as_deref(),
            context.previous_version.as_deref(),
        ) {
            (Some(version), Some(previous)) => say(
                "ev_version_updated",
                &[("version", version), ("previous", previous)],
            ),
            _ => None,
        },
        EventKind::Error if context.notice == Some(Notice::BetFailed) => {
            channel.and_then(|channel| say("ev_bet_failed", &[("channel", channel)]))
        }
        EventKind::Error if context.notice == Some(Notice::ClockSkew) => context
            .required
            .and_then(|minutes| say("ev_clock_skew", &[("minutes", &count(i64::from(minutes)))])),
        EventKind::Error if context.notice == Some(Notice::KeepAwakeRefused) => {
            say("ev_keep_awake_refused", &[])
        }
        EventKind::Error => match (context.problem, drop, context.status.as_deref()) {
            (Some(ErrorCode::WatchSocketBlocked), ..) => say(
                "error_watch_socket_blocked",
                &[("watchSocketHost", WatchSocketHost::Websockets.name())],
            ),
            (Some(ErrorCode::WatchSocketUnreachable), ..) => say(
                "error_watch_socket_unreachable",
                &[("watchSocketHost", WatchSocketHost::Websockets.name())],
            ),
            (_, Some(drop), Some(status)) if context.drop_id.is_some() => {
                say("ev_claim_refused", &[("drop", drop), ("status", status)])
            }
            _ => None,
        },
        EventKind::CampaignSetAside => {
            match (campaign, context.required, context.set_aside_until) {
                (Some(campaign), Some(minutes), Some(until)) if context.maybe_elsewhere => say(
                    "ev_campaign_set_aside_maybe_elsewhere",
                    &[
                        ("campaign", campaign),
                        ("minutes", &count(i64::from(minutes))),
                        ("retryTime", &relative_in(language, until, event.at)),
                    ],
                ),
                (Some(campaign), Some(minutes), Some(until)) => say(
                    "ev_campaign_set_aside",
                    &[
                        ("campaign", campaign),
                        ("minutes", &count(i64::from(minutes))),
                        ("retryTime", &relative_in(language, until, event.at)),
                    ],
                ),
                _ => None,
            }
        }
        EventKind::CampaignRetried => {
            campaign.and_then(|campaign| say("ev_campaign_retried", &[("campaign", campaign)]))
        }
        EventKind::DropUnlinked => match (drop, campaign) {
            (Some(drop), Some(campaign)) => say(
                "ev_drop_unlinked",
                &[("drop", drop), ("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::CampaignUnlinked => {
            match (campaign, context.category.as_deref(), context.farm_row) {
                (Some(campaign), Some(game), Some(FarmRowKind::PriorityCategories)) => say(
                    "ev_campaign_unlinked_priority_game",
                    &[("campaign", campaign), ("game", game)],
                ),
                _ => None,
            }
        }
        EventKind::Paused => match (context.pause_reason, context.pause_until) {
            (Some(PauseReason::QuietWindow), _) => say("ev_paused_quiet_window", &[]),
            (Some(PauseReason::UnreadableProxy), _) => say("ev_paused_unreadable_proxy", &[]),
            (_, Some(until)) => say(
                "ev_paused_scheduled",
                &[("resumeTime", &relative_in(language, until, event.at))],
            ),
            _ => say("ev_paused", &[]),
        },
        EventKind::Resumed => say("ev_resumed", &[]),
        EventKind::LevelUp => match (context.level, context.previous_level) {
            (Some(level), Some(previous)) => say(
                "ev_level_up",
                &[
                    ("level", &count(i64::from(level))),
                    ("previous", &count(i64::from(previous))),
                ],
            ),
            _ => None,
        },
        EventKind::RewardClaimed => {
            let reward = context.challenge_name.as_deref().unwrap_or_default();

            match context.reward_name.as_deref() {
                Some(name) if !name.is_empty() => say(
                    "ev_reward_claimed",
                    &[("reward", name), ("challenge", reward)],
                ),
                _ => say("ev_reward_claimed_unknown", &[("reward", reward)]),
            }
        }
        EventKind::MilestoneReached => match (channel, context.required) {
            (Some(channel), Some(points)) => say(
                "ev_milestone_points",
                &[("channel", channel), ("points", &count(i64::from(points)))],
            ),
            _ => None,
        },
        EventKind::Info => match context.notice {
            Some(Notice::SessionValidAgain) => say("ev_session_valid_again", &[]),
            Some(notice @ (Notice::StreakAtStake | Notice::RewardHeld)) => {
                match (context.count, context.ends_at) {
                    (Some(days), Some(ends_at)) => {
                        let days = count(i64::from(days));
                        let time = relative_in(language, ends_at, event.at);
                        let (key, name) = if notice == Notice::StreakAtStake {
                            ("ev_streak_at_stake", "endTime")
                        } else {
                            ("ev_streak_reward_held", "claimTime")
                        };

                        say(key, &[("days", &days), (name, &time)])
                    }
                    _ => None,
                }
            }
            Some(Notice::ChannelGone) => {
                channel.and_then(|channel| say("ev_channel_gone", &[("channel", channel)]))
            }
            Some(Notice::BetFailed | Notice::ClockSkew | Notice::KeepAwakeRefused) => None,
            Some(Notice::GoalResumed) => match (channel, context.balance, context.required) {
                (Some(channel), Some(balance), Some(goal)) => say(
                    "ev_goal_resumed",
                    &[
                        ("channel", channel),
                        ("balance", &count(balance)),
                        ("goal", &count(i64::from(goal))),
                    ],
                ),
                _ => None,
            },
            None if context.points_pause == Some(PointsPause::PointsOff) => {
                channel.and_then(|channel| say("ev_points_paused_off", &[("channel", channel)]))
            }
            None => None,
        },
    };

    sentence.unwrap_or_else(|| event.title.clone())
}

// ! The line under the sentence: a stop reason in the reader's language, else
// whatever the event carries.
pub fn event_detail(language: &str, event: &MinerEvent) -> Option<String> {
    match event.context.stop_reason {
        Some(reason) => Some(text(
            language,
            reason.key(),
            &[("next", event.context.next.as_deref().unwrap_or_default())],
        )),
        None => event.detail.clone(),
    }
}

// ! An event as its notification tells it, in the words of its toast (`ev_notice_*`): one
// sentence led by the account it is about. `channel` stands for the channel's name where the
// line links it itself. None when the event lacks what its sentence names.
pub fn notice_text(language: &str, event: &MinerEvent, channel: Option<&str>) -> Option<String> {
    let context = &event.context;
    let account = event.account_label();
    let channel = channel.or_else(|| {
        context
            .channel_name
            .as_deref()
            .or(context.channel.as_deref())
            .filter(|name| !name.is_empty())
    });
    let drop = context.drop_name.as_deref();
    let campaign = context.campaign_name.as_deref();
    let game = context.category.as_deref().filter(|game| !game.is_empty());
    let count = |value: i64| number(language, value);
    let points = |value: i64| {
        text(
            language,
            "ev_points_amount",
            &[("points", &count(value)), ("count", &value.to_string())],
        )
    };
    let say = |key: &str, args: &[(&str, &str)]| {
        let mut all = vec![("account", account)];

        all.extend_from_slice(args);

        Some(text(language, key, &all))
    };

    match event.kind {
        EventKind::DropClaimed => match (drop, campaign, game) {
            (Some(drop), Some(campaign), Some(game)) => say(
                "ev_notice_drop_claimed",
                &[("drop", drop), ("campaign", campaign), ("game", game)],
            ),
            (Some(drop), Some(campaign), None) => say(
                "ev_notice_drop_claimed_no_game",
                &[("drop", drop), ("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::DropReady | EventKind::CampaignReady => ready_notice(language, event, account),
        EventKind::CampaignFinished => campaign
            .and_then(|campaign| say("ev_notice_campaign_finished", &[("campaign", campaign)])),
        EventKind::DropProgress => match (drop, context.current, context.required) {
            (Some(drop), Some(current), Some(required)) => say(
                "ev_notice_drop_progress",
                &[
                    ("drop", drop),
                    ("current", &count(i64::from(current))),
                    ("required", &count(i64::from(required))),
                ],
            ),
            _ => None,
        },
        EventKind::CampaignSetAside => {
            match (campaign, context.required, context.set_aside_until) {
                (Some(campaign), Some(minutes), Some(until)) => say(
                    "ev_notice_campaign_set_aside",
                    &[
                        ("campaign", campaign),
                        ("minutes", &count(i64::from(minutes))),
                        ("retryTime", &relative_in(language, until, event.at)),
                    ],
                ),
                _ => None,
            }
        }
        EventKind::CampaignRetried => campaign
            .and_then(|campaign| say("ev_notice_campaign_retried", &[("campaign", campaign)])),
        EventKind::DropUnlinked => match (drop, campaign) {
            (Some(drop), Some(campaign)) => say(
                "ev_notice_drop_unlinked",
                &[("drop", drop), ("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::CampaignUnlinked => match (campaign, context.farm_row) {
            (Some(campaign), Some(FarmRowKind::PriorityCategories)) => say(
                "ev_notice_campaign_unlinked_priority",
                &[("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::StreamOnline => {
            channel.and_then(|channel| say("ev_notice_online", &[("channel", channel)]))
        }
        EventKind::StreamOffline => {
            channel.and_then(|channel| say("ev_notice_offline", &[("channel", channel)]))
        }
        EventKind::SessionExpired => say("ev_notice_session_expired", &[]),
        EventKind::LoginCompleted => say("ev_notice_login", &[]),
        EventKind::LoginRefreshed => say("ev_notice_login_refreshed", &[]),
        // ! About the computer, no account.
        EventKind::Error if context.notice == Some(Notice::KeepAwakeRefused) => {
            say("ev_keep_awake_refused", &[])
        }
        EventKind::Error => {
            let message = event_text(language, event);

            say(
                "ev_notice_error",
                &[("message", message.trim_end_matches(['.', '。']))],
            )
        }
        EventKind::UpdateAvailable => context
            .version
            .as_deref()
            .and_then(|version| say("ev_notice_update_available", &[("version", version)])),
        EventKind::VersionUpdated => match (
            context.version.as_deref(),
            context.previous_version.as_deref(),
        ) {
            (Some(version), Some(previous)) => say(
                "ev_notice_version_updated",
                &[("version", version), ("previous", previous)],
            ),
            _ => None,
        },
        EventKind::LevelUp => match (context.level, context.previous_level) {
            (Some(level), Some(previous)) => say(
                "ev_notice_level_up",
                &[
                    ("level", &count(i64::from(level))),
                    ("previous", &count(i64::from(previous))),
                ],
            ),
            _ => None,
        },
        EventKind::RewardClaimed => {
            let challenge = context
                .challenge_name
                .as_deref()
                .filter(|name| !name.is_empty());

            match (
                context
                    .reward_name
                    .as_deref()
                    .filter(|name| !name.is_empty()),
                challenge,
            ) {
                (Some(reward), Some(challenge)) => say(
                    "ev_notice_reward_claimed",
                    &[("reward", reward), ("challenge", challenge)],
                ),
                (None, Some(challenge)) => {
                    say("ev_notice_reward_claimed_unknown", &[("reward", challenge)])
                }
                _ => None,
            }
        }
        EventKind::MilestoneReached => match (channel, context.required) {
            (Some(channel), Some(reached)) => say(
                "ev_notice_milestone_points",
                &[
                    ("channel", channel),
                    ("points", &points(i64::from(reached))),
                ],
            ),
            _ => None,
        },
        EventKind::PredictionPlaced => match (channel, context.points) {
            (Some(channel), Some(staked)) => say(
                "ev_notice_bet_placed",
                &[
                    ("channel", channel),
                    ("points", &points(staked)),
                    ("outcome", context.outcome.as_deref().unwrap_or_default()),
                ],
            ),
            _ => None,
        },
        EventKind::PredictionResult => match (channel, context.bet_result) {
            (Some(channel), Some(BetResult::Win)) => say(
                "ev_notice_bet_won",
                &[
                    ("channel", channel),
                    ("points", &points(context.points_won.unwrap_or_default())),
                ],
            ),
            (Some(channel), Some(BetResult::Lose)) => say(
                "ev_notice_bet_lost",
                &[
                    ("channel", channel),
                    ("points", &points(context.staked.unwrap_or_default())),
                ],
            ),
            (Some(channel), Some(BetResult::Refund)) => {
                say("ev_notice_bet_refund", &[("channel", channel)])
            }
            (Some(channel), None) => context.staked.and_then(|staked| {
                say(
                    "ev_notice_bet_unanswered",
                    &[("channel", channel), ("points", &points(staked))],
                )
            }),
            _ => None,
        },
        EventKind::BettingStopped => match (channel, context.points) {
            (Some(channel), Some(lost)) => say(
                "ev_notice_betting_stopped",
                &[("channel", channel), ("points", &points(lost))],
            ),
            _ => None,
        },
        EventKind::WatchStarted
        | EventKind::WatchStopped
        | EventKind::PointsEarned
        | EventKind::PointsSpent
        | EventKind::PredictionSkipped
        | EventKind::ChatMention
        | EventKind::Info
        | EventKind::Paused
        | EventKind::Resumed => None,
    }
}
