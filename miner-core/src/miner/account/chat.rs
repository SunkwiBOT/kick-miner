use std::collections::BTreeMap;
use std::time::Duration;

use super::*;

// ! A chatter spamming the name once noticed cools down rather than spamming the Journal.
const MENTION_COOLDOWN: Duration = Duration::from_secs(60);

impl<T: KickApi> AccountMiner<T> {
    // ! One Centrifugo connection per account, subscribed to the chatroom of every enabled
    // streamer: Kick's socket is an anonymous, read-only guest connection (no viewer-list
    // visibility to weigh, unlike Twitch's IRC join), so there is no reason to gate it further.
    pub(super) fn sync_chat(&mut self) {
        let wanted: BTreeMap<u64, String> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| streamer.enabled)
            .filter_map(|streamer| {
                let chatroom_id = *self.chatroom_ids.get(&streamer.login)?;

                Some((chatroom_id, streamer.login.clone()))
            })
            .collect();

        if wanted.is_empty() && self.chat.is_none() {
            return;
        }

        let chat = self
            .chat
            .get_or_insert_with(|| self.client.start_chat(self.cancel.child_token()));

        chat.set_channels(wanted);
    }

    pub(super) fn on_mention(&mut self, mention: ChatMention) {
        let now = tokio::time::Instant::now();

        self.mentioned_at
            .retain(|_, at| now.duration_since(*at) < MENTION_COOLDOWN);

        let key = (mention.channel.clone(), mention.chatter.clone());

        if self.mentioned_at.contains_key(&key) {
            return;
        }

        self.mentioned_at.insert(key, now);

        let channel = self.channels_cache.get(&mention.channel);
        let channel_name = channel.map(|channel| channel.display_name.clone());
        let avatar = channel.and_then(|channel| channel.avatar_url.clone());

        let event = self
            .emit(
                EventKind::ChatMention,
                format!(
                    "{} mentioned the account in {}'s chat",
                    mention.chatter, mention.channel
                ),
            )
            .detail(mention.text)
            .context(EventContext {
                chatter: Some(mention.chatter),
                miner: Some(MinerKind::Points),
                channel_name,
                avatar,
                ..EventContext::channel(mention.channel)
            });

        self.publish(event);
    }

    pub(super) async fn close_sockets(&mut self) {
        if let Some(mut chat) = self.chat.take() {
            chat.close().await;
        }
    }
}
