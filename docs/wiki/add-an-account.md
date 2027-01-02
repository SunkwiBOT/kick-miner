# Add an account

Two ways to add a Kick account, then a short setup. No Kick password is ever asked.

## With Account Token

Account Token is our browser extension: it shows the token of the kick.com account you are signed in
to, and sends it nowhere. Install it from the [Chrome Web Store](https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih)
(Chrome, Brave, Edge, Opera, Vivaldi and every other Chromium browser) or from
[Firefox Add-ons](https://addons.mozilla.org/firefox/addon/account-token/). Open kick.com, signed in,
click the extension, then “**Copy**”. In Kick Miner, click “**Add an account**”, paste the token and
click “**Next**”. “**Show me how, step by step**” plays these steps. What the extension reads:
[`docs/ACCOUNT-TOKEN.md`](../ACCOUNT-TOKEN.md).

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/add-account.avif"><img src="../media/en/add-account.avif" alt="“Add an account”: Account Token's guide shows the token copied, then it is pasted and checked"></a>

## With Cookie-Editor

Without Account Token, [Cookie-Editor](https://cookie-editor.com/) copies the same token: on
kick.com, signed in, its window lists the site's cookies, and the value of `session_token` goes in
the same field. The window has its store links and a step-by-step animation of it too.

A list of up to 50 tokens imports at once. The token is a full sign-in to the Kick account: give it
only to your own Kick Miner.

## The setup

A wizard then sets the account up, from the default settings or from another account's. The
session is encrypted on disk; removing the account deletes it here, and signing out of kick.com in
that browser ends it on Kick. Adding an account you already have refreshes its sign-in.

## Several accounts

Each account farms what its switches leave on, “Farm Drops” on its Drops page and “Farm channel
points” at the top of its Channel points page (with both off, it farms nothing and stays signed
in), on up to 2 channels, Kick's limit: the best campaign's channel alone while a campaign is
farmed, so its Drop earns at full speed, and up to two channels of your list otherwise. Each
account's Overview shows what it watches now, what comes next and why, with a “Why?” for each
campaign and channel.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" alt="Every account farming, on the Home page"></a>

**A nickname and a picture for each account.** On the account's settings page, or in the Home page's
selection mode, the pencil gives it a nickname and the picture button draws one: “Shuffle” draws
another, until you save. Both replace Kick's own in the app and in your notifications; nothing
changes on Kick, and “Use the Kick picture” brings it back. The app draws the picture itself, with no
request. Discord takes the picture of a message's sender from the Internet only: there, a drawn
picture shows beside the account's name at the bottom of the message, and the app's logo at the top.

A change made on one account offers “**Apply to other accounts**”: only that change is made again
on the accounts you tick.

“**Copy from another account**”, in an account's settings, copies another account's Drops settings,
its channel points settings, or both, in one go. It says what it replaces before it does: the order
and the exclusions for Drops, the whole channel list with its goals and bets for channel points. The
account's own channel is left out of that list.

On the Home page, tick accounts, then “**More actions**” › “**Export the settings…**” writes a file
with the accounts and the settings you choose, without their sign-in nor their proxy unless you ask
for them (see [below](#move-your-accounts-to-another-computer)). “**Import
settings…**” reads it back, here or on another computer: it says what the file holds, and changes
nothing else. An account's own channel is left out. A damaged file is refused, and says so. Files made by an older version still work.

None of these changes “**Keep predictions for**”, nor do the steps of adding an account: a shorter
time would erase predictions the account already keeps.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" alt="A setting changed, then applied to other accounts"></a>

## Move your accounts to another computer

1. On the Home page, tick the accounts, then “**More actions**” › “**Export the settings…**”. Turn on
   “**Include the sign-in of the accounts**”, choose a password for the file, and export.
2. On the other computer, “**Add an account**” › “**Import from a file**”, or “**Import
   settings…**” on the Home page, and choose the file. It asks for its password, then shows the
   accounts it holds: the new ones, and those already there, whose sign-in you replace or keep.
3. Pause the accounts on the first computer, then start them on the new one: they arrive paused, with
   their settings, their nickname and their own proxy.

Each sign-in is checked with Kick first. One that has ended still brings the account and its settings,
which then asks you to sign in again. The proxy set for the whole app stays where it is: set it again
on the other computer. The file is as good as your accounts: see
[Security & privacy](security-and-privacy.md), and delete it once they are moved.
