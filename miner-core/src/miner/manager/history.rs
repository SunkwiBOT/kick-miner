use super::*;

impl Manager {
    pub fn logs_page(&self, query: &LogsQuery) -> LogsResponse {
        let limit = query
            .limit
            .unwrap_or(LOGS_LIMIT_DEFAULT)
            .clamp(1, LOGS_LIMIT_MAX) as usize;
        let logins = self.log_logins(query.account_ids.as_deref());
        let filter = LogFilter {
            accounts: logins.as_deref(),
            levels: query.levels.as_deref(),
        };
        let page = self.logs.page(&filter, query.before_id, limit);

        LogsResponse {
            lines: page.lines,
            next_before_id: page.next_before_id,
        }
    }

    // ! Off the async workers: a long read holds the store's one connection,
    // never a worker the accounts' tasks need meanwhile.
    pub async fn history_page(&self, query: &HistoryQuery) -> Result<HistoryResponse> {
        let store = self.store.clone();
        let query = query.clone();

        blocking(move || history_page_from(&store, &query)).await
    }

    pub async fn history_predictions(
        &self,
        query: &HistoryPredictionsQuery,
    ) -> Result<JournalPredictionsPage> {
        let store = self.store.clone();
        let query = query.clone();

        blocking(move || history_predictions_from(&store, &query)).await
    }

    // ! Clamped against `history_retention` and a hard span cap, regardless
    // of what the caller asked for: the stats page and the per-streamer
    // curve never read more than one bounded period at a time.
    pub(super) async fn clamped_span(
        &self,
        since: Timestamp,
        until: Timestamp,
    ) -> (Timestamp, Timestamp) {
        let retention = self.settings.read().await.history_retention.max_age();
        let now = Timestamp::now();
        let until = until.min(now);
        let mut since = since.min(until);

        if let Some(age) = retention {
            since = since.max(now - age);
        }

        let max_span = SignedDuration::from_secs(HISTORY_STATS_MAX_SPAN_DAYS * 86_400);

        if until.duration_since(since) > max_span {
            since = until - max_span;
        }

        (since, until)
    }

    pub async fn history_stats(&self, query: &HistoryStatsQuery) -> Result<HistoryStatsResponse> {
        let (since, until) = self.clamped_span(query.since, query.until).await;
        let filter = HistoryStatsFilter {
            account_ids: query.account_ids.as_deref(),
            since,
            until,
        };

        // ! A boundary below the clamped `since` (narrow edge: retention
        // equal to the requested period, near a day boundary) is floored to
        // `since` rather than dropped, so the rows between them are not
        // silently left out of every bucket.
        let mut day_boundaries: Vec<Timestamp> = query
            .day_boundaries
            .iter()
            .copied()
            .filter(|boundary| *boundary < until)
            .map(|boundary| boundary.max(since))
            .collect();
        day_boundaries.sort();
        day_boundaries.dedup();

        let points_by_day =
            self.store
                .points_by_day(&filter, &day_boundaries, HISTORY_STATS_DAY_CHANNELS_MAX)?;
        let drops_by_category = self.store.drops_by_category(&filter)?;
        let top_streamers = self.store.streamer_points(&filter, HISTORY_STATS_TOP_MAX)?;
        let watch_minutes = self.store.watch_minutes_by_streamer(&filter)?;
        let streamer_predictions = self.store.streamer_predictions_won(&filter)?;
        let predictions_won_total = self.store.predictions_won_total(&filter)?;

        let points_total = points_by_day.iter().map(|day| day.points).sum();
        let drops_claimed_total = drops_by_category.iter().map(|(_, count)| count).sum();
        let minutes_watched_total = watch_minutes.iter().map(|(_, minutes)| minutes).sum();

        let top_points_streamer = top_streamers.first().map(|(login, points)| StreamerPoints {
            login: login.clone(),
            points: *points,
        });
        let top_category = drops_by_category
            .first()
            .map(|(category, count)| DropsByCategory {
                category: category.clone(),
                count: *count,
            });
        let top_watched_streamer = watch_minutes
            .first()
            .map(|(login, minutes)| StreamerMinutes {
                login: login.clone(),
                minutes: *minutes,
            });
        let top_predictions_streamer =
            streamer_predictions
                .first()
                .map(|(login, won)| StreamerPredictions {
                    login: login.clone(),
                    won: *won,
                });

        Ok(HistoryStatsResponse {
            points_by_day: points_by_day
                .into_iter()
                .map(|day| PointsByDay {
                    day_start: day.day_start,
                    reason: day.reason,
                    points: day.points,
                    channels: day
                        .channels
                        .into_iter()
                        .map(|(login, points)| StreamerPoints { login, points })
                        .collect(),
                    channel_count: day.channel_count,
                })
                .collect(),
            drops_by_category: drops_by_category
                .into_iter()
                .map(|(category, count)| DropsByCategory { category, count })
                .collect(),
            top_streamers_by_points: top_streamers
                .into_iter()
                .map(|(login, points)| StreamerPoints { login, points })
                .collect(),
            points_total,
            drops_claimed_total,
            minutes_watched_total,
            predictions_won_total,
            top_points_streamer,
            top_category,
            top_watched_streamer,
            top_predictions_streamer,
        })
    }

    pub async fn history_curve(&self, query: &HistoryCurveQuery) -> Result<HistoryCurveResponse> {
        let (since, until) = self.clamped_span(query.since, query.until).await;
        let filter = HistoryCurveFilter {
            account_id: &query.account_id,
            channel: &query.channel,
            since,
            until,
        };
        let events = thin_curve_events(self.store.balance_curve(&filter)?);

        Ok(HistoryCurveResponse {
            events,
            since,
            until,
        })
    }

    pub(super) async fn prune_history(&self) {
        let retention = self.settings.read().await.history_retention.max_age();
        let now = Timestamp::now();
        let history_cutoff = retention.map(|age| now - age);
        let requests_cutoff =
            now - retention.map_or(REQUESTS_MAX_AGE, |age| age.min(REQUESTS_MAX_AGE));
        let store = self.store.clone();
        let pruned = tokio::task::spawn_blocking(move || {
            if let Some(cutoff) = history_cutoff {
                store.prune_history(cutoff)?;
            }

            let own: Vec<(String, Option<Timestamp>)> = store
                .accounts()?
                .into_iter()
                .filter_map(|account| {
                    let kept = account.settings.channel_points.prediction_retention?;

                    Some((account.id, kept.max_age().map(|age| now - age)))
                })
                .collect();

            store.prune_predictions(history_cutoff, &own)?;

            store.prune_requests(requests_cutoff)
        })
        .await;

        match pruned {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => tracing::warn!(%error, "history pruning failed"),
            Err(error) => tracing::warn!(%error, "history pruning stopped"),
        }

        if let Some(cutoff) = history_cutoff {
            self.recent().retain(|event| event.at >= cutoff);
        }
    }

    pub async fn requests_page(&self, query: RequestsQuery) -> Result<RequestsResponse> {
        let requests = self.requests.clone();

        blocking(move || {
            let limit = query
                .limit
                .unwrap_or(REQUESTS_LIMIT_DEFAULT)
                .clamp(1, REQUESTS_LIMIT_MAX) as usize;
            let cursor = RequestCursor {
                live_id: query.before_live_id,
                stored_id: query.before_stored_id,
            };
            let page = requests.page(&request_filter(&query), cursor, limit)?;

            Ok(RequestsResponse {
                requests: page.requests,
                next_live_id: page.next.live_id,
                next_stored_id: page.next.stored_id,
            })
        })
        .await
    }

    // ! Off the async workers: a long read holds the store's one connection,
    // never a worker the accounts' tasks need meanwhile.
    pub async fn history_export(
        &self,
        query: &HistoryExportQuery,
    ) -> Result<HistoryExportResponse> {
        let store = self.store.clone();
        let query = query.clone();

        blocking(move || history_export_from(&store, &query)).await
    }

    // ! Off the async workers: a long read holds the store's one connection,
    // never a worker the accounts' tasks need meanwhile.
    pub async fn strategy_history(&self, query: &StrategyHistoryQuery) -> Result<StrategyHistory> {
        let page = [
            query.before_at.is_some(),
            query.before_strategy.is_some(),
            query.before_prediction.is_some(),
        ];

        if page.contains(&true) && page.contains(&false) {
            return Err(Error::InvalidRequest(
                "before_at, before_strategy and before_prediction come together".to_owned(),
            ));
        }

        let limit = query
            .limit
            .unwrap_or(HISTORY_LIMIT_DEFAULT)
            .clamp(1, HISTORY_LIMIT_MAX) as usize;
        let store = self.store.clone();
        let query = query.clone();

        blocking(move || {
            Ok(miner_kit::predictions::bets::history(
                &store, &query, limit,
            )?)
        })
        .await
    }

    pub async fn bets_export(&self, query: &BetsExportQuery) -> Result<BetsExport> {
        let store = self.store.clone();
        let query = query.clone();

        blocking(move || {
            let account = store
                .account(&query.account_id)?
                .ok_or_else(|| Error::UnknownAccount(query.account_id.clone()))?;

            Ok(miner_kit::predictions::bets::export(
                &store,
                &query,
                &account.login,
                &account.settings.channel_points.strategies,
                HISTORY_EXPORT_MAX,
            )?)
        })
        .await
    }

    // ! Off the async workers: a long read holds the store's one connection,
    // never a worker the accounts' tasks need meanwhile.
    pub async fn predictions_export(
        &self,
        query: &PredictionExportQuery,
    ) -> Result<PredictionExportResponse> {
        let store = self.store.clone();
        let query = query.clone();

        blocking(move || predictions_export_from(&store, &query)).await
    }
}
