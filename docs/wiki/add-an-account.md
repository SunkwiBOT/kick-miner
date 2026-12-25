# Add an account

Two ways to add a Kick account, then a short setup. No Kick password is ever asked.

## With Miner Connect

Miner Connect is our browser extension. Install it from the [Chrome Web Store](https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih)
(Chrome, Brave, Edge, Opera, Vivaldi and every other Chromium browser) or from
[Firefox Add-ons](https://addons.mozilla.org/firefox/addon/miner-connect/). In Kick Miner, click “**Add an account**”, then “**Add with Miner
Connect**”: kick.com opens, and Miner Connect asks whether to send the account you are signed in
to your Kick Miner, naming its address. Click “**Send**”: the account appears in Kick Miner.
Nothing to pair or set up. “**Show me how, step by step**” plays the whole flow.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/miner-connect.avif"><img src="../media/en/miner-connect.avif" alt="“Add an account”: Miner Connect, then Cookie-Editor, each with its step-by-step guide"></a>

One click works where the session cannot be read on the way: the desktop app, a server on the same
computer, or a dashboard opened over HTTPS. On a dashboard opened over plain HTTP on your network,
“Add with Miner Connect” stays disabled and says why: paste the token instead. How the extension
works and what protects your account: [`docs/MINER-CONNECT.md`](../MINER-CONNECT.md).

## With Cookie-Editor

Without Miner Connect, [Cookie-Editor](https://cookie-editor.com/) copies the same token: on
kick.com, signed in, its window lists the site's cookies, and the value of `session_token` goes in
the paste field of “**Add an account**”, which has Cookie-Editor's store links and a step-by-step
animation of it. Miner Connect also shows the token, with “**Copy**”, for the same field. A list of
up to 50 tokens imports at once. The token is a full sign-in to the Kick account: give it only to
your own Kick Miner.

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

A change made on one account offers “**Apply to other accounts**”: only that change is made again
on the accounts you tick.

“**Copy from another account**”, in an account's settings, copies another account's Drops settings,
its channel points settings, or both, in one go. It says what it replaces before it does: the order
and the exclusions for Drops, the whole channel list with its goals and bets for channel points.

On the Home page, tick accounts, then “**More actions**” › “**Export the settings…**” writes a file
with the accounts and the settings you choose, never their sign-in nor their proxy. “**Import
settings…**” reads it back, here or on another computer: it says what the file holds, and changes
nothing else. A damaged file is refused, and says so. Files made by an older version still work.

None of these changes “**Keep predictions for**”, nor do the steps of adding an account: a shorter
time would erase predictions the account already keeps.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" alt="A setting changed, then applied to other accounts"></a>
