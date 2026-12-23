# Notifications

Discord, Telegram and webhooks.

Notifications go to Discord, Telegram and webhooks, per account and in a language of their own:
normal, compact or your own messages, written in an editor with formatting and variables, with a
live preview. On Discord a normal message shows the app's logo, name, version and kick-alerts.com
on its top line, with the event's sentence as its title. Drop progress can notify at the steps you
choose. On a server with a public address (`MINER_PUBLIC_URL`), a webhook reaches an address of the
server's own network (Home Assistant, n8n…) only once “Allow local network addresses” is on.

<img src="../media/en/notifications.avif" alt="The message formats and their live preview">

“Drop ready to claim” is for the accounts where “Claim Drops automatically” is off: a message for each
Drop, or one when the whole campaign is ready, with the date it can be claimed until, then a single
reminder 24 hours before the end if it is still not claimed.

Kick Miner also shows desktop notifications, and on a server, browser notifications while the
dashboard is open.
