// ! A listed channel Kick answers « no such channel » for: closed, suspended or renamed (Kick has
// no read by id to follow a new name). A second read in a row confirms it, then it counts as
// offline and is told once, until Kick knows it again.

use super::*;

pub(crate) fn store_key(account_id: &str) -> String {
    format!("gone_channels:{account_id}")
}

pub(super) const CONFIRMED_AFTER: u8 = 2;

impl<T: KickApi> AccountMiner<T> {
    pub(super) fn channel_known(&mut self, login: &str) {
        self.missing_channels.remove(login);

        if self.gone_channels.remove(login) {
            self.store_gone_channels();
        }
    }

    // ! `true` once confirmed.
    pub(super) fn channel_missing(&mut self, login: &str) -> bool {
        let reads = self.missing_channels.entry(login.to_owned()).or_default();

        *reads = reads.saturating_add(1);

        *reads >= CONFIRMED_AFTER
    }

    pub(super) fn channel_gone(&mut self, login: &str) {
        if let Some(channel) = self.channels_cache.get_mut(login) {
            channel.live = false;
        }

        if !self.gone_channels.insert(login.to_owned()) {
            return;
        }

        self.store_gone_channels();

        let event = self
            .emit(
                EventKind::Info,
                format!("Kick no longer knows {login}: it stays in the channel list"),
            )
            .context(EventContext {
                notice: Some(Notice::ChannelGone),
                miner: Some(MinerKind::Points),
                ..EventContext::channel(login.to_owned())
            });

        self.publish(event);
    }

    pub(super) fn forget_unlisted_gone(&mut self, listed: &[String]) {
        let before = self.gone_channels.len();

        self.gone_channels.retain(|login| listed.contains(login));

        if self.gone_channels.len() != before {
            self.store_gone_channels();
        }

        let slots = &self.slots;

        self.missing_channels.retain(|login, _| {
            listed.contains(login) || slots.iter().any(|slot| &slot.channel.login == login)
        });
    }

    fn store_gone_channels(&self) {
        let stored = serde_json::to_string(&self.gone_channels)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the channels Kick no longer knows could not be stored");
        }
    }
}
