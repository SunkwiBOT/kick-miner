use super::*;

use miner_kit::notifications::{ImageCache, Notice};
use miner_kit::predictions::bets::virtual_day;
use miner_kit::summary::schedule::{Due, Told};
use miner_kit::summary::{
    rewards_shown, Attention, Bets, Claimed, Day, Portrait, SummaryPreviewRequest, SummarySettings,
    SummaryTestRequest, VirtualBets,
};

use crate::notifications::DaySummary;
use crate::requests::RequestKind;
use crate::store::HistoryStatsFilter;
use crate::summary;

// ! The wall clock is read again each time: no wait is as long as the day, which a clock change or
// a sleep would shift.
const SUMMARY_TICK: Duration = Duration::from_secs(30);
// ! An account not read yet says neither what waits for it nor that its session is gone.
const FIRST_READ_MAX: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);
const TOLD_KEY: &str = "daily_summary";
const PREVIEWED: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);
// ! Drops got or waiting in a day, far more than are ever told.
const DROPS_READ_MAX: usize = 500;
// ! Kick counts a streak's days in UTC. Before its last hours, « not done yet » is no risk.
const STREAK_RISK_WINDOW: jiff::SignedDuration = jiff::SignedDuration::from_hours(6);

impl Manager {
    pub fn subscribe_summaries(&self) -> broadcast::Receiver<Arc<DaySummary>> {
        self.summaries.subscribe()
    }

    pub(super) async fn summary_loop(self: Arc<Self>) {
        let mut tick =
            tokio::time::interval_at(tokio::time::Instant::now() + SUMMARY_TICK, SUMMARY_TICK);
        let mut slept = self.sleeps.count();
        let mut unread_since = None;

        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        // ! Before the first day is counted.
        let (store, run_start) = (self.store.clone(), self.run_start);

        if let Err(error) = blocking(move || store.close_left_open(&run_start)).await {
            tracing::warn!(%error, "the watches the last run left open stay open");
        }

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => return,
                _ = tick.tick() => {}
            }

            let now = Timestamp::now();

            // ! Just woken: one look later, once the network is back.
            self.sleeps.look();

            let count = self.sleeps.count();

            if count != slept {
                slept = count;

                continue;
            }

            if let Err(error) = self.tell_day(now, &mut unread_since).await {
                tracing::warn!(%error, "the day's summary was not sent");
            }
        }
    }

    // ! The day is marked before it is sent: stopped in between, it is missed rather than told twice.
    // `unread_since`: from when a due day waits for an account's first read.
    pub(super) async fn tell_day(
        &self,
        now: Timestamp,
        unread_since: &mut Option<Timestamp>,
    ) -> Result<()> {
        // ! A locked vault holds the channels' addresses: the day waits for its password.
        if read_locked(&self.vault).is_none() {
            return Ok(());
        }

        let settings = self.global_settings().await;
        let told = self.day_told()?;
        let Some(due) = told.due(&settings.notifications.summary, now) else {
            return Ok(());
        };
        let accounts = self.notified_accounts(&settings).await?;
        let unread = accounts
            .iter()
            .any(|account| account.status == AccountStatus::Starting);

        if unread && now.duration_since(*unread_since.get_or_insert(now)) < FIRST_READ_MAX {
            return Ok(());
        }

        *unread_since = None;

        let choice = &settings.notifications.summary;
        let mut days = Vec::new();

        for told_of in shared(&accounts, choice.per_account) {
            let mut day = self.day(told_of, choice, &due, now).await?;
            let mut looked_at = due;

            // ! Off for days: the last one with something in it, not the empty one before the start.
            while !day.earned() {
                let Some(before) = told.missed_before(&looked_at, choice) else {
                    break;
                };
                let earlier = self.day(told_of, choice, &before, now).await?;

                if earlier.earned() {
                    day = earlier;
                }

                looked_at = before;
            }

            days.push(day);
        }

        self.store_day_told(&due.told())?;
        days.retain(|day| !day.empty());

        if days.is_empty() {
            tracing::info!(day = %due.about, "no summary of the day: nothing happened");

            return Ok(());
        }

        if !settings.notifications.reaches_someone() {
            tracing::info!(day = %due.about, "no summary of the day: no notification channel is on");

            return Ok(());
        }

        for day in days {
            let date = day.date;
            let account = day.account.as_ref().map(|account| account.login.clone());
            let notice = miner_kit::summary::notice(
                &summary::LOOK,
                self.summary_images().await,
                day,
                choice.format,
                choice.style,
                crate::i18n::resolve(settings.notification_language()),
            )
            .await;

            self.notifier.notify_day(notice.clone());

            // ! No desktop app nor open dashboard: nobody listens.
            let _ = self.summaries.send(Arc::new(DaySummary {
                day: date,
                account,
                notice,
                system: settings.notifications.system,
                browser: settings.notifications.browser,
            }));
        }

        Ok(())
    }

    fn day_told(&self) -> Result<Told> {
        Ok(self
            .store
            .get_setting(TOLD_KEY)?
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default())
    }

    fn store_day_told(&self, told: &Told) -> Result<()> {
        self.store
            .set_setting(TOLD_KEY, &serde_json::to_string(told)?)
    }

    pub(super) fn reschedule_summary(
        &self,
        before: &SummarySettings,
        after: &SummarySettings,
    ) -> Result<()> {
        match self
            .day_told()?
            .rescheduled(before, after, Timestamp::now())
        {
            Some(told) => self.store_day_told(&told),
            None => Ok(()),
        }
    }

    async fn summary_images(&self) -> Option<&ImageCache<RequestKind>> {
        self.summary_images
            .get_or_try_init(|| {
                crate::notifications::open_images(
                    &self.store.dir,
                    self.requests.clone(),
                    self.installation.kind,
                )
            })
            .await
            .inspect_err(|error| {
                tracing::warn!(%error, "the day's summary has no picture of its accounts");
            })
            .ok()
    }

    pub async fn preview_summary(
        &self,
        request: &SummaryPreviewRequest,
    ) -> Result<NotificationPreview> {
        let notice = self.shown_day(request).await?;

        Ok(self.notifier.preview_day(&notice))
    }

    pub async fn test_summary(&self, request: SummaryTestRequest) -> Result<NotificationTest> {
        self.notifier.validate_adhoc(&request.target)?;
        check_notification_test_rate_limit(&self.notification_test_at, request.target.target())?;

        let notice = self.shown_day(&request.summary).await?;

        Ok(self.notifier.test_with(request.target, notice).await)
    }

    // ! The last 24 hours, or a made-up day when nothing happened in them.
    async fn shown_day(&self, request: &SummaryPreviewRequest) -> Result<Notice> {
        let language = crate::i18n::resolve(&request.language);
        let now = Timestamp::now();
        let zone = miner_kit::tz::parse(&request.time_zone)
            .ok_or_else(|| Error::InvalidRequest("unknown time zone".to_owned()))?;
        let today = now.to_zoned(zone).date();
        let settings = self.global_settings().await;
        let accounts = self.notified_accounts(&settings).await?;
        let last_hours = Due {
            day: today,
            about: today,
            since: now - PREVIEWED,
            until: now,
            missed: false,
        };
        let choice = SummarySettings {
            per_account: request.per_account,
            virtual_bets: request.virtual_bets,
            virtual_picks: request.virtual_picks.clone(),
            ..SummarySettings::default()
        };
        let mut shown = None;

        // ! Of one summary per account, the first with something to tell.
        for told_of in shared(&accounts, choice.per_account) {
            let day = self.day(told_of, &choice, &last_hours, now).await?;

            if !day.empty() {
                shown = Some(day);

                break;
            }
        }

        let day = match shown {
            Some(day) => day,
            None => summary::sample(
                language,
                today,
                choice.per_account,
                choice.virtual_bets,
                self.rewards_to_win(now).await,
            ),
        };

        Ok(miner_kit::summary::notice(
            &summary::LOOK,
            self.summary_images().await,
            day,
            request.format,
            request.style,
            language,
        )
        .await)
    }

    // ! One of each running campaign: the made-up day shows what can be won now.
    async fn rewards_to_win(&self, now: Timestamp) -> Vec<String> {
        let mut pictures: Vec<String> = Vec::new();

        for campaign in &self.catalog.state.read().await.campaigns {
            let picture = campaign
                .drops
                .iter()
                .flat_map(|drop| &drop.benefits)
                .find_map(|benefit| benefit.image_url.as_ref())
                .filter(|url| campaign.active_at(now) && !pictures.contains(url));

            pictures.extend(picture.cloned());

            if pictures.len() == summary::SAMPLE_REWARDS {
                break;
            }
        }

        pictures
    }

    async fn notified_accounts(&self, settings: &GlobalSettings) -> Result<Vec<AccountSnapshot>> {
        let muted = &settings.notifications.muted_accounts;
        let mut accounts = self.snapshot().await?.accounts;

        accounts.retain(|account| miner_kit::notifications::account_notified(muted, &account.id));

        Ok(accounts)
    }

    // ! What those accounts did from one moment to the other, and what they wait for now.
    pub(super) async fn day(
        &self,
        accounts: &[AccountSnapshot],
        choice: &SummarySettings,
        due: &Due,
        now: Timestamp,
    ) -> Result<Day> {
        let ids: Vec<String> = accounts.iter().map(|account| account.id.clone()).collect();
        let running: Vec<(String, String)> = accounts
            .iter()
            .flat_map(|account| {
                account
                    .slots
                    .iter()
                    .filter(|slot| slot.since < due.until)
                    .map(|slot| (account.id.clone(), slot.channel.login.clone()))
            })
            .collect();
        let (since, until) = (due.since, due.until);
        let store = self.store.clone();
        let picks = choice.virtual_bets.then(|| choice.virtual_picks.clone());
        let (figures, rewards, journal, virtual_bets) = blocking(move || {
            let filter = HistoryStatsFilter {
                account_ids: Some(&ids),
                since,
                until,
            };

            Ok((
                store.day_figures(&filter, &running)?,
                store.day_events(&filter, &REWARD_KINDS, DROPS_READ_MAX)?,
                Waiting::read(&store, &ids, since, now)?,
                picks
                    .map(|picks| virtual_day(&store, &ids, picks.as_deref(), since, until))
                    .transpose()?,
            ))
        })
        .await?;

        let claimed = rewards
            .into_iter()
            .map(|event| Claimed {
                category: event.context.category,
                category_slug: event.context.category_slug,
                picture: event.context.reward,
            })
            .collect();
        let priorities: Vec<Vec<&str>> = accounts
            .iter()
            .map(|account| {
                let listed = &account.settings.farm.priority_categories;

                listed.iter().map(|entry| entry.name.as_str()).collect()
            })
            .collect();

        Ok(Day {
            date: due.about,
            accounts: u32::try_from(accounts.len()).unwrap_or(u32::MAX),
            account: match accounts {
                [account] if choice.per_account => Some(portrait(account)),
                _ => None,
            },
            points: figures.points,
            minutes: figures.minutes,
            bets: Bets {
                won: figures.bets_won,
                settled: figures.bets_won + figures.bets_lost,
            },
            virtual_bets: virtual_bets.map(|bets| VirtualBets {
                net: bets.net,
                won: bets.won,
                settled: bets.settled,
            }),
            drops: figures.drops,
            drops_label: summary::drops_label(figures.drops),
            rewards: rewards_shown(claimed, &priorities),
            attention: attention(accounts, &journal, now),
        })
    }
}

// ! The accounts each summary is about: all together, or each on its own.
fn shared(
    accounts: &[AccountSnapshot],
    per_account: bool,
) -> std::slice::Chunks<'_, AccountSnapshot> {
    accounts.chunks(if per_account {
        1
    } else {
        accounts.len().max(1)
    })
}

// ! The most pressing first.
fn attention(accounts: &[AccountSnapshot], journal: &Waiting, now: Timestamp) -> Vec<Attention> {
    let mut attention = Vec::new();

    for account in accounts {
        if account.status == AccountStatus::LoginRequired {
            attention.push(told(summary::SIGN_IN, account));
        }
    }

    for account in accounts {
        if account.status != AccountStatus::LoginRequired
            && account
                .problem
                .is_some_and(|problem| problem.stops_account())
        {
            attention.push(told(summary::PROBLEM, account));
        }
    }

    for (text, kinds) in WAITS {
        attention.extend(
            accounts
                .iter()
                .filter(|account| journal.names(account, kinds, now))
                .map(|account| told(text, account)),
        );
    }

    attention.extend(
        accounts
            .iter()
            .filter(|account| streak_at_risk(account, now))
            .map(|account| told(summary::STREAK_AT_RISK, account)),
    );

    attention
}

// ! What an account can be waiting for, by the kinds that announce it.
const WAITS: [(&str, &[EventKind]); 2] = [
    (summary::DROP_TO_LINK, &[EventKind::DropUnlinked]),
    (
        summary::DROP_TO_CLAIM,
        &[EventKind::DropReady, EventKind::CampaignReady],
    ),
];

const REWARD_KINDS: [EventKind; 1] = [EventKind::DropClaimed];

fn told(text: &'static str, account: &AccountSnapshot) -> Attention {
    Attention {
        text,
        of: portrait(account),
    }
}

fn portrait(account: &AccountSnapshot) -> Portrait {
    Portrait {
        name: account
            .nickname
            .clone()
            .unwrap_or_else(|| account.display_name.clone()),
        login: account.login.clone(),
        avatar: account.avatar_url.clone(),
        chosen_avatar: account.chosen_avatar.clone(),
        channel: false,
    }
}

// ! An account announces once that a reward waits for its user, or for its game's account.
struct Waiting {
    since: Timestamp,
    // ! Of any day, the latest first.
    announced: Vec<MinerEvent>,
    // ! Since `since`.
    claimed: Vec<MinerEvent>,
}

impl Waiting {
    fn read(store: &Store, ids: &[String], since: Timestamp, now: Timestamp) -> Result<Self> {
        let kinds: Vec<EventKind> = WAITS
            .iter()
            .flat_map(|(_, kinds)| *kinds)
            .copied()
            .collect();
        let of = |since| HistoryStatsFilter {
            account_ids: Some(ids),
            since,
            until: now,
        };

        Ok(Self {
            since,
            announced: store.day_events(&of(Timestamp::UNIX_EPOCH), &kinds, DROPS_READ_MAX)?,
            claimed: store.day_events(&of(since), &REWARD_KINDS, DROPS_READ_MAX)?,
        })
    }

    // ! Over once claimed, whoever claimed it, once its campaign ended, or once the game's account is
    // linked. An older announcement counts only while the account's own campaigns still say so.
    fn names(&self, account: &AccountSnapshot, kinds: &[EventKind], now: Timestamp) -> bool {
        self.announced
            .iter()
            .filter(|event| event.account_id == account.id && kinds.contains(&event.kind))
            .filter(|event| event.context.ends_at.is_none_or(|end| now < end))
            .filter(|event| !self.claimed_after(event))
            .any(|event| still_waits(account, event).unwrap_or(event.at >= self.since))
    }

    fn claimed_after(&self, event: &MinerEvent) -> bool {
        let context = &event.context;

        self.claimed.iter().any(|claim| {
            claim.account_id == event.account_id
                && claim.id > event.id
                && claim.context.campaign_id == context.campaign_id
                && (context.drop_id.is_none() || claim.context.drop_id == context.drop_id)
        })
    }
}

// ! `None`: the account knows no such campaign now (not read yet, or gone).
fn still_waits(account: &AccountSnapshot, event: &MinerEvent) -> Option<bool> {
    let id = event.context.campaign_id.as_ref()?;
    let wanted = event.context.drop_id.as_ref();
    // ! One waiting for its game's account is not claimable yet; one that comes back each week is
    // unclaimed again long before it is ready.
    let to_link = event.kind == EventKind::DropUnlinked;
    let waits = |drop: &str, claimed: bool, ready: bool| {
        !claimed && (ready || to_link) && wanted.is_none_or(|wanted| wanted == drop)
    };
    let (linked, waiting) = if let Some(state) = account.progress.iter().find(|c| c.id == *id) {
        let waiting = state
            .drops
            .iter()
            .any(|drop| waits(&drop.id, drop.claimed, drop.claimable));

        (state.linked, waiting)
    } else {
        let campaign = account.other_campaigns.iter().find(|c| c.id == *id)?;
        let waiting = campaign
            .drops
            .iter()
            .any(|drop| waits(&drop.id, drop.claimed, drop.claimable));

        (campaign.linked, waiting)
    };
    let linked = to_link && linked == Some(true);

    Some(waiting && !linked)
}

// ! A paused account's streak is no longer read, nor one whose day ended since.
fn streak_at_risk(account: &AccountSnapshot, now: Timestamp) -> bool {
    account.status != AccountStatus::Paused
        && account.gamification.streak.as_ref().is_some_and(|streak| {
            let left = streak.day_ends_at.duration_since(now);

            left.is_positive()
                && (streak.missed_days.is_some()
                    || (!streak.today_done && left < STREAK_RISK_WINDOW))
        })
}
