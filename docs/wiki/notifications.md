# Notifications

Discord, Telegram and webhooks.

Notifications go to Discord, Telegram and webhooks, per account and in a language of their own:
normal, compact or your own messages, written in an editor with formatting and variables, with a
live preview. On Discord a normal message shows the app's logo, name, version and kick-alerts.com
on its top line, with the event's sentence as its title. Drop progress can notify at the steps you
choose. On a server with a public address (`MINER_PUBLIC_URL`), a webhook reaches an address of the
server's own network (Home Assistant, n8n…) only once “Allow local network addresses” is on.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" alt="The message formats and their live preview"></a>

A mention written in your own Discord message notifies a role, a member, @everyone or @here; the
message editor says how to find a role's or a member's. A mention that comes from a channel name, a
title or a chat message never notifies anyone.

“Drop ready to claim” is for the accounts where “Claim Drops automatically” is off: a message for each
Drop, or one when the whole campaign is ready, with the date its campaign ends, then a single
reminder 24 hours before that if it is still not claimed. How long the Drop can still be claimed
after its campaign ends is its publisher's choice.

Kick Miner also shows desktop notifications, and on a server, browser notifications while the
dashboard is open.
