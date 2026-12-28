use std::future::Future;

use super::*;
use crate::kick::channels::Channel as KickChannel;

impl Manager {
    // ! Answers the code to show right away; the wait for the user's approval
    // runs on its own, its outcome read from the snapshot's `site_account`.
    pub async fn start_account_sign_in(&self) -> Result<AccountSignIn> {
        self.site_account
            .start_sign_in()
            .await
            .map_err(crate::account::failure)
    }

    pub async fn lookup_channel(&self, login: &str) -> Result<Channel> {
        let login = crate::logins::normalize_login(login)
            .ok_or_else(|| Error::UnknownChannel(login.to_owned()))?;

        match find_channel(&*self.http()?, &login).await {
            Ok(channel) => Ok(to_domain_channel(channel)),
            Err(error) if error.not_found() => Err(Error::UnknownChannel(login)),
            Err(error) => Err(error),
        }
    }

    pub async fn search(&self, query: &str) -> Result<crate::api::SearchResponse> {
        let query = query.trim();

        if query.chars().count() < SEARCH_MIN_CHARS {
            return Ok(crate::api::SearchResponse::default());
        }

        let fragment: String = query.chars().take(SEARCH_MAX_CHARS).collect();
        let http = self.http()?;
        let (categories, channels) =
            crate::kick::channels::search(&http, None, &fragment, None).await?;

        self.box_arts.remember(
            categories
                .iter()
                .map(|category| (category.id.as_str(), category.art_url.as_deref())),
        );

        Ok(crate::api::SearchResponse {
            categories: categories
                .into_iter()
                .map(|category| crate::domain::SearchCategory {
                    id: category.id,
                    name: category.name,
                    slug: category.slug,
                    box_art_url: category.art_url,
                })
                .collect(),
            channels: channels
                .into_iter()
                .map(|result| crate::domain::SearchChannel {
                    id: result.slug.clone(),
                    login: result.slug,
                    display_name: result.display_name,
                    avatar_url: result.avatar_url,
                    live: result.live,
                })
                .collect(),
        })
    }

    pub async fn lookup_channels(&self, entries: &[String]) -> Result<ChannelsLookupResponse> {
        let mut wanted: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut missing: Vec<String> = Vec::new();

        for entry in entries {
            match crate::logins::normalize_login(entry) {
                Some(login) => {
                    if seen.insert(login.clone()) {
                        wanted.push(login);
                    }
                }
                None => {
                    let entry = entry.trim();

                    if !entry.is_empty() && seen.insert(entry.to_owned()) {
                        missing.push(entry.to_owned());
                    }
                }
            }
        }

        within_lookup_max(wanted.len())?;

        let http = self.http()?;
        let reads: Vec<(String, Result<Channel>)> = join_all(wanted.iter().map(|login| {
            let http = http.clone();
            let login = login.clone();

            async move {
                let read = find_channel(&http, &login).await.map(to_domain_channel);

                (login, read)
            }
        }))
        .await;
        let mut channels: Vec<Channel> = Vec::new();
        let mut unchecked: Vec<String> = Vec::new();

        // ! Only Kick's own "no such channel" is one: a request it did not
        // answer (rate limit, security check, timeout) is offered again.
        for (login, read) in reads {
            match read {
                // ! The name and the address of one channel, both typed.
                Ok(channel) if channels.iter().any(|known| known.login == channel.login) => {}
                Ok(channel) => channels.push(channel),
                Err(error) if error.not_found() => missing.push(login),
                Err(error) => {
                    tracing::debug!(channel = %login, %error, "channel lookup unanswered");
                    unchecked.push(login);
                }
            }
        }

        Ok(ChannelsLookupResponse {
            channels,
            missing,
            unchecked,
        })
    }

    pub async fn followed_channels(&self, account_id: &str) -> Result<Vec<Channel>> {
        let client = self.account_access(account_id).await?;

        let followed = client.followed_channels(FOLLOWS_MAX).await?.channels;

        Ok(followed
            .into_iter()
            .map(|channel| Channel {
                id: channel.slug.clone(),
                login: channel.slug,
                display_name: channel.display_name,
                avatar_url: channel.avatar_url,
                live: false,
                broadcast_id: None,
                viewers: None,
                category: None,
                title: None,
            })
            .collect())
    }

    pub async fn test_notification_target(
        &self,
        request: NotificationTestRequest,
    ) -> Result<NotificationTest> {
        self.notifier.validate_adhoc(&request)?;
        check_notification_test_rate_limit(&self.notification_test_at, request.target())?;

        Ok(self.notifier.test_adhoc(request).await)
    }

    // ! No network and nothing saved: the page asks again as the user types,
    // in the language the notifications would go out in (`AUTO`: the
    // miner's own system language, as when they are sent). Each account's
    // own latest event of a kind is told again where the Journal keeps one.
    pub fn preview_notifications(
        &self,
        request: &NotificationPreviewRequest,
    ) -> Vec<NotificationPreviewEntry> {
        self.notifier.preview(
            request,
            crate::i18n::resolve(&request.language),
            &self.recent_events(request),
        )
    }

    fn recent_events(&self, request: &NotificationPreviewRequest) -> crate::notifications::Recent {
        let kinds = crate::notifications::preview_kinds();
        let mut recent = crate::notifications::Recent::new();

        for id in request
            .samples()
            .filter_map(|sample| sample.account_id.as_ref())
        {
            if recent.contains_key(id) {
                continue;
            }

            let ids = std::slice::from_ref(id);
            let latest = kinds
                .iter()
                .filter_map(|kind| {
                    let filter = HistoryFilter {
                        account_ids: Some(ids),
                        kinds: Some(std::slice::from_ref(kind)),
                        ..HistoryFilter::default()
                    };

                    self.store
                        .history(&filter, None, 1)
                        .inspect_err(|error| tracing::warn!("preview: Journal unread: {error}"))
                        .ok()?
                        .0
                        .pop()
                        .map(|event| (*kind, event))
                })
                .collect();

            recent.insert(id.clone(), latest);
        }

        recent
    }

    // ! The account's own task checks its session before its client is
    // used, a paused account's included.
    pub(super) async fn account_access(&self, account_id: &str) -> Result<KickClient> {
        let access = self
            .accounts
            .lock()
            .await
            .get(account_id)
            .map(|handle| (handle.client.clone(), handle.commands.clone()));

        let (client, commands) = match access {
            Some(access) => access,
            None if !self.vault_status().await.unlocked => return Err(Error::VaultLocked),
            None => {
                return Err(self
                    .start_failures()
                    .get(account_id)
                    .cloned()
                    .unwrap_or_else(|| Error::UnknownAccount(account_id.to_owned())));
            }
        };
        let (reply, answer) = oneshot::channel();
        let gone = || Error::UnknownAccount(account_id.to_owned());

        commands
            .send(AccountCommand::Session(reply))
            .await
            .map_err(|_| gone())?;
        answer.await.map_err(|_| gone())??;

        Ok(client)
    }

    pub async fn test_proxy(
        &self,
        url: &str,
        target: ProxyTestTarget,
    ) -> Result<ProxyTestResponse> {
        check_test_rate_limit(&self.proxy_test_at)?;

        let latency = match target {
            ProxyTestTarget::Kick => {
                crate::kick::http::test_proxy(url, self.requests.clone()).await?
            }
            ProxyTestTarget::Account => {
                crate::drops_api::test_proxy(
                    url,
                    &self.site_account.config().base_url,
                    self.requests.clone(),
                )
                .await?
            }
        };

        Ok(ProxyTestResponse {
            latency_ms: u64::try_from(latency.as_millis()).unwrap_or(u64::MAX),
        })
    }
}

async fn find_channel(http: &KickHttp, login: &str) -> Result<KickChannel> {
    by_name_or_address(login, |slug| async move {
        crate::kick::channels::channel(http, None, &slug, None).await
    })
    .await
}

// ! Kick can show a channel `better_voice` that lives at `better-voice`, while others keep the
// `_` in their address: the hyphen is only tried once the name itself is no address, and kept
// only when that channel's own name is the one asked for.
pub(super) async fn by_name_or_address<F: Future<Output = Result<KickChannel>>>(
    login: &str,
    read: impl Fn(String) -> F,
) -> Result<KickChannel> {
    match read(login.to_owned()).await {
        Err(error) if error.not_found() && login.contains('_') => {
            let found = read(login.replace('_', "-")).await?;

            if found.username.eq_ignore_ascii_case(login) {
                Ok(found)
            } else {
                Err(error)
            }
        }
        read => read,
    }
}
