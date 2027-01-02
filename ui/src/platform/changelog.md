# Changelog

Every release of Kick Miner, newest first, with the same notes as its GitHub release. After an update, the dashboard's “What's new” window lists the releases after the version the user had before.

## v1.4.0

### Features
- **Betting strategies**, in a new “Bets” tab: each has a name, settings and channels, and is virtual or real as you choose.
- Your bets do not change: channels with the same settings now share a strategy.
- A history of each strategy's bets, real and virtual apart, with what was won or lost. It can be exported.
- Virtual strategies show their starting balance beside their virtual balance.
- **Accepted titles**: a strategy can bet on the outcome with any of several titles. Each one “equals” the whole title, or is a word it “contains”; a click changes it, or turns it off without losing it.
- “Add a list” adds the titles of your other strategies, on any account, and two ready lists, yes and no in many languages.
- A field says at once whether an outcome's title is accepted, and by which title.
- “Only predictions whose title contains” takes several texts: any one is enough.
- In your own notification messages, new variables for the bets: `%result%`, `%result_icon%` (🟢, 🔴 or ⚪), `%profit%`, `%stake%`, `%outcome%` and `%odds%`. The preview shows a bet won, lost and refunded.
- “No bet when nobody has staked on another side” is now an option of every strategy, on by default. Turned off, the bet is placed all the same.
- A stake can be a fraction of a percent, such as 0.5%, in every strategy, real or virtual.
- In a strategy's history, “No bet” counts its predictions without a bet by reason.
- The JSON export of the bets also holds these counts and the settings that decided each bet.
- **Move your accounts to another computer**: the export can include their sign-in, which a password can protect.
- The summary of the day can come as one message per account, and can include your virtual bets.
- The prediction history can leave out the channels you choose.

### Changes
- The app asks, and names the accounts, before a copy or an import turns on real bets on accounts you already have.
- A channel stopped at its loss limit stays stopped until you turn betting back on.
- In the Journal, repeated lines are one line with a count, such as ×12.
- The window of a campaign says why an account does not have it.
- The Journal shows every recorded prediction, even without a bet.
- One bar saves your changes on every page, and the lists of accounts or channels to tick have a search.
- The rows of your channels' list are almost half as tall.
- A channel's figures say what they are when you hover or tap them.
- **The channel watched for XP** is now a live channel of your list, else one the account follows, else one of the most viewed. It was the most viewed one as soon as your list had none. A better one takes its place when it goes live.
- **Tickets**, our Discord ticket bot, is linked to [its site](https://tickets.sunkwi.com) wherever the app names it.
- The Home page and the Journal say why a channel is watched for XP, and where it comes from.
- When no outcome has exactly your title, accents, emoji and end punctuation no longer count: `Yes` then also takes `YES!! ✅`. This holds for the bets you already have. Accents no longer count either in the text a prediction's title must contain.
- If several outcomes have an accepted title, no bet is placed, and the Journal says so.
- In your own messages, a part whose variable is empty is left out with its words: `Stake: 500 · Odds:` reads `Stake: 500`.

### Fixes
- When Kick stops giving the Drops inventory, the account says when it was last read.
- On a Mac, remote access finds `cloudflared` and Tailscale where Homebrew, MacPorts and the Tailscale app put them.
- A place that watches a channel for XP is no longer counted as free, and the tip about free places says so.
- On Windows, installing a new version over an older one no longer turns off the start with the computer.
- On Windows, the save window opens in your Downloads folder, no longer in a Windows system folder.
- The name of an exported file holds today's date in your time zone.
- On Windows, a password field shows one eye, no longer two.

If you wrote your own script for the local API: `SET_ACCOUNT_SETTINGS`, `SET_GLOBAL_SETTINGS`, `RESTART_VIRTUAL_STRATEGY` and what you read of the bets changed, as [its page](https://github.com/SunkwiBOT/kick-miner/blob/main/docs/LOCAL-API.md#what-changed-for-scripts) explains. Nobody else has anything to do.

## v1.3.0

### Features
- A campaign about to be missed goes first when the others can still finish after it. The option, on by default, is under “Then, order by”.
- Leave the channel an account watches with “Change”, on its overview: for 30 minutes, or for good with “Never watch this channel”.
- An account's overview shows its Kick streak and what is left to do today. After a missed day, the Daily Reward waits a little, while a recharge can still save the streak.
- “What to farm, in order” has a “Badges” row for the badges an account does not have yet. It is off on the accounts already added.
- A “Summary of the day”: one message at the hour you choose, with what your accounts earned and what needs you, as a picture or as text.
- Notifications on your phone through ntfy, an app that needs no account.
- The desktop app keeps the computer awake while an account farms. The screen can still turn off.
- On a server, you choose the dashboard's password in your browser, the first time you open it. `MINER_PASSWORD` still works.
- The virtual strategies of every channel are in one tab, the best one first.
- Two new ways to choose a channel: one you follow first for a Drop, and the rule “Channel points balance” in the “Watch order”.
- A picture for each account, drawn at random, beside its nickname.

### Changes
- “Add an account” now takes the token that Account Token, our browser extension, copies. The accounts already added are not affected.
- Kick Miner is now under the AGPL-3.0 licence. The version number at the bottom of the menu opens the source of the version you run.

### Fixes
- When two campaigns give the same reward, each keeps its own claim. A reward claimed by hand stays to claim until Kick delivers it.
- A channel that shows nothing to watch, has no channel points or no longer exists on Kick leaves its place to the next one. A channel kept for when no other is live is watched again when the others cannot be.
- Buttons and names are no longer cut on phones, and the top bar stays on one line on a laptop.

If you wrote your own script for the local API: `SET_ACCOUNT_SETTINGS` and `SET_GLOBAL_SETTINGS` have new required fields (`rescue_ending`, `followed_first`, `balance_priority`, `balance_order`, `exclusions.channels`, `keep_awake`, `notifications.ntfy`, `notifications.summary`), and the browser extension's own sign-in is gone: `POST /api/login-flow/kick-login/arm`, `POST /kick-login`, `DISARM_KICK_LOGIN`, `kick_login` in the snapshot and the `KICK_LOGIN_…` errors. Nobody else has anything to do.

## v1.2.0

### Features
- “Keep minimum odds after my bet” cuts the stake so that your own bet does not bring the odds under your minimum.
- “Loss limit on this channel” is the most your bets can lose there. Each stake is cut to what is left, and betting stops once nothing is. Wins bring the count down, and only you turn betting back on.
- “My betting table” gives a stake to each share of the channel points a side can hold, with its own maximum and an optional chance. You can copy it as text, or paste someone else's.
- “As soon as the conditions are met” bets once every condition is met, not at a fixed time. By default it waits one minute after voting opens: a shorter prediction gets no bet unless you lower “Not before (seconds after voting opens)”. If the conditions are never met, the Journal says why.
- You can bet on “The outcome with the chosen title”, and only on the predictions whose title contains your words.
- “Virtual strategies” try other settings on real predictions with virtual points only, up to 5 per channel. You see their balance, net profit, ROI, win rate and maximum drawdown.
- “Detailed prediction history”, off by default, keeps the numbers over time, the balances, the settings and the checks of each prediction. Predictions can also be kept longer than the Journal.
- “Every prediction” in the Journal, off by default, shows each prediction that ended with its sides, its winner, and why no bet was placed.
- “Unlinked categories” can take “Only my priority categories”. Their campaigns are farmed even without a linked account, and those of every other category are not. It is the default for a new account; the accounts you already have keep their choice.
- The mentions you write in your Discord messages now notify a role, a member, @everyone or @here, even in the messages you already have. A mention inside a channel name, a title or a chat message never does.
- “Watch a channel for XP”, in the account settings, can be turned off. No channel is then watched for XP alone, and the Home page and “Level & XP” say so. It stays on by default, and Drops and channel points keep their own switches.

### Changes
- The Home Assistant integration has its own repository, and asks for an update only when it changes. If you already use it, [change its repository once](https://github.com/SunkwiBOT/home-assistant-kick-miner#change-from-kick-miners-repository) (thanks to Encore28).
- No bet is placed when nobody has bet on another side, as it could win nothing. “As soon as voting opens” still bets first, unless you use a betting table.
- “Farm channel points”, once off, also stops the account's bets, which used to go on with real channel points until the app restarted. Its virtual strategies stop too.
- Every amount of channel points is in bold with the channel points icon beside it, which is now Kick's own.
- “Export the settings…”, on the Home page, asks which accounts and which settings go into the file. An import says what the file holds and changes nothing else. The files you already have still work.
- “Copy from another account”, in an account's settings, is now the one place to copy its Drops settings, its channel points settings or both. It says what it replaces before it does.
- The banner that says you are not signed in has a “More info” button, which tells what signing in is for.
- A message that says something is off, paused or signed out has the button that puts it right, or a link to its setting. The name of a page, a list or a setting in a sentence is a link to it.
- A switch you turn off keeps what is set under it, shown dimmed. A minimum, a condition or a choice comes back as it was.
- In the Journal, the icon on the left of a line tells the kind of event. The picture of a campaign, a Drop or a reward stands beside its name, everywhere the app names one in a sentence.
- The queue, on its page and on the account's Overview, also shows the campaigns that are skipped, at the place they would have. Each group stays closed until you open it, with the same rows as the others, dimmed. “Why?” on each one says what keeps it out, and takes you to the setting that decides. A button hides or shows them all.
- The “Followed” badge of a channel has a heart instead of arrows.
- The steps of adding an account also offer “Watch a channel for XP”, “Auto-open cases” and every Drops setting of its settings page.
- On a phone, a row you can move shows its icon above its arrows, which leaves more room for its text.
- On the Home page, a channel watched for its points has a picture as large as a channel watched for a Drop.
- The icons are sharp at every size and fill their space, and a Discord message shows the whole logo.

### Fixes
- The reminder of a Drop to claim no longer says that the Drop is lost when its campaign ends. Its publisher decides how long it can still be claimed after that.
- When Kick has a problem on its side, the account says what does not work, what goes on meanwhile, since when, and when the next try comes. Before, it only said that Kick refused the request. A failure that passes within a few minutes no longer shows. When Kick stops counting the time watched, the account says so until it counts again. Most error messages have a link to their details in the technical logs.
- When `web.kick.com` alone does not answer, the account says so, with the two possible causes: a problem on Kick's side, or a network that blocks it, which a VPN or a proxy solves. A button takes you to the proxy setting. It used to say that Kick could not be reached.
- While nothing can be read from Kick, the overview says so. It no longer claims that there is nothing to watch or that no channel is live.
- The “In-game items” and “Emotes” rows take every campaign where one is still to earn. A campaign with an emote after its items was left out while “In-game items” was off.
- A damaged settings file is refused with a message. Importing one used to show nothing.
- The betting strategies “Always outcome 1” to “Always outcome 4” show their number without asterisks around it.
- The dot of a progress bar stands exactly on the end of its filled part.
- A window with a long content always opens at its top, and each step of adding an account starts at its top.

The new betting options are off by default.

If you wrote your own script for the local API, `SET_ACCOUNT_SETTINGS` and `SET_GLOBAL_SETTINGS` have new required fields (`prediction_details`, `virtual_strategies`, `betting_stopped` and the new fields of `predictions`). Docker, the apps and the Home Assistant integration need nothing.

## v1.1.0

### Features
- Channel points and Drops have an “Order” tab: the order is one click away, however long your lists get.
- Search in your channel list, and add up several searches in one selection.
- A nickname for each account, shown everywhere in the app and in your notifications.
- “Add the channels I follow”, off by default: up to 100 followed channels join your list by themselves, and leave it once unfollowed.
- “Goal under way”, in the watch order: channels with a goal you set come first until it is reached.
- “Drop ready to claim” notification, for accounts that do not claim by themselves, with a reminder 24 hours before the end.

### Changes
- “Add an account” recommends our browser extension, and opens its page in your browser's store.
- Pinning a campaign is enough to farm it, even when its row is off. An exclusion always comes first.
- “Only my pinned campaigns” means only those: the row of your priority categories switches off, and comes back when you leave it.
- In the farming order, only the campaign being farmed shows its rewards.
- “Not linked” and “Link unknown” open what is wrong, with “Link the publisher account”.
- With “Unlinked categories” off, a campaign not linked is not sent to Kick Alerts as a problem, unless it is farmed.
- A tall channel row shows its buttons in a column, and a narrow window folds each block of priorities and exclusions.

### Fixes
- The desktop window opens with the size, the place and the maximized state it had. On Linux with Wayland, the system picks the place.
- A campaign's bar moves while one of its rewards is farmed, like the reward's own bar.
- A long list no longer jumps while you read it and a row above changes.
- Windows, buttons and counts keep their size and their place when a number changes.

Only if you wrote your own script for the local API: `SET_ACCOUNT_SETTINGS` and `SET_GLOBAL_SETTINGS` have new required fields (`goal_priority`, `follow_sync`, `drop_ready`). Nothing changes for Docker, the apps or Home Assistant.

## v1.0.3

### Fixes
- Scrolling up a long list, like Channel points, no longer jumps back down.
- A long list no longer uses the processor for nothing while you are not scrolling.

## v1.0.2

### Features
- Interface size, from 80 % to 150 %, in the desktop app.
- Minutes left on every Drop.
- One progress bar per campaign, a stretch per reward, with its dates everywhere.
- “Sync with Kick Alerts” sends what each account is doing, under a name you choose.
- Add an account with our browser extension or Cookie-Editor, with an animated guide.
- Home Assistant gives the same details as Twitch Miner, with Kick Miner's own icon.

### Changes
- Home shows each campaign with its stream, its reward and its step.
- “Recent activity” is the Journal's own table.
- Channels are selected and edited like accounts on Home.

### Fixes
- Long lists and the channel points page freeze much less.
- Pages no longer move when a time or a count changes.
- An account watching a Drop never says it has nothing to watch.
- Home Assistant diagnostics no longer hold account ids.

Only if you wrote your own script for the local API: `SET_GLOBAL_SETTINGS` now also needs `interface_scale`. Nothing changes for Docker, the apps or Home Assistant.

## v1.0.1

### Features
- Every page remembers its tab, filters and view, and a link opens it just as it is.
- A refresh button on the Inventory page.
- "Send stats to Kick Alerts" is on by default for a new account.

### Changes
- A new account farms in-game items and emotes too, never unlinked categories.
- Each channel of the list shows its place.

### Fixes
- The Watch order follows its rules strictly from top to bottom.
- Garbled or stretched rows in long lists.
- An account never watches its own channel.
- An unlinked game is farmed only while "Unlinked categories" is on.
- A renamed account and its new picture show without signing in again.

## v1.0.0

### Features
The first version of Kick Miner: Kick Drops, channel points and level challenges on as many accounts as you want, with no browser open.

- A desktop app for Linux, Windows and macOS, or the same dashboard on Docker, a NAS or a Raspberry Pi.
- Add an account in one click with our browser extension, or paste its token.
- "What to farm, in order": drag the rows into your order, pin or exclude campaigns.
- Channel points: your channel list, its watch order and a goal per channel.
- Level, XP, Daily Reward and challenges, opened by themselves.
- Inventory, Journal and stats, in 29 languages.
- Notifications to Discord, Telegram and webhooks.
- Home Assistant integration, local API and remote access from your phone.

It needs a kick-alerts.com account: the Drops campaigns come from there. Your stats are sent only if you turn them on.
