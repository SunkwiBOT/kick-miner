# Channel points

Each account's channel list, its watch order, goals, followed channels, bets on predictions and
virtual strategies.

## The channel list

Each account's **Channel points** page holds the channels it watches for their channel points:
added through the search, imported from a list, another account or the channels the account
follows. Each channel of the list shows its place. An account never watches its own channel,
where Kick credits neither channel points nor Drops.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/channel-points.avif"><img src="../media/en/channel-points.avif" alt="A channel found by search joins the list"></a>

## Add the channels I follow

Off until you turn it on. The channels the account follows on Kick then join the end of the list by
themselves, checked every 30 minutes, hour, 6 hours or 24 hours, or with “Refresh now”. One you stop
following leaves with its settings, only if it had been added this way; one you remove by hand never
comes back. Kick Miner adds at most 100 channels by itself, and says so when the account follows
more; those you add by hand are not counted. One set of betting options covers them all, and what you change on one of them stays.
Betting spends channel points: it is off until you turn it on.

## Watch order

Beside the list, the **Watch order** decides which live channels come first: those with a
goal of yours under way, subscribed channels, as Kick gives them ×2 channel points, then the list's
order. Drag a rule or switch it off;
the rules apply strictly from top to bottom.
“Channel points balance”, off by default, ranks the live channels by their channel points balance,
fewest or most first. Balances are compared again only when a place frees up or a stream starts, so
two channels never keep taking each other's place. A channel whose balance is not known yet comes
after the others.

## Goals

A goal per channel chooses what reaching its balance does: stop watching it (the default), watch
it only when no other channel is live, watch it after the others, or change nothing; “Notify me”
sends one notification. A channel whose balance drops back under its goal is farmed again on its
own.

## Followed channels and exclusions

In “When no channel of the list is live”, at the bottom of the Watch order, the followed channels
can fill a slot that no channel of your list fills, once you turn it on. A channel streaming a
category or a title word excluded on the channel points side is skipped for the next one (see
[Drops](drops.md#exclusions)).

## Leave a channel

On an account's **Overview**, “Change” is beside each channel being watched. “Change channel” leaves
it for 30 minutes: another one takes its place, for the same Drop when one streams it, else for
another Drop or for channel points. The channel comes back sooner when nothing else is live, and the choice holds after a
restart. It is greyed out, with the reason, when no other channel can take over. “Never watch this
channel” adds it to **Excluded channels**, in the **Exclusions** tab of the Drops and Channel points
pages: it is then never watched, for Drops, channel points or XP. In your channel list, it shows as
excluded.

## Predictions

“Bet on predictions”, in a channel's options, bets on that channel's predictions. Bets can lose
channel points: keep the stake small. With “Farm channel points” off, no bet is placed on any
channel.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" alt="A channel's betting options, its betting table, then its virtual strategies"></a>

What you can set, channel by channel, all off by default:

- **“Keep minimum odds after my bet”.** Your own bet lowers the odds. The stake is cut so that they
  are at your minimum when the bet is placed, the bets of your other accounts counted in. The
  bets of other people may still move them until voting ends.
- **“Loss limit on this channel”.** The most the channel's bets can lose: a stake is cut to what is
  left, the bets still open counted in, and betting stops once nothing is left. Wins bring the count
  down, and only you turn betting back on: the losses then count from 0 again. A bet whose result
  never came counts as lost.
- **“My betting table”.** Each line gives a stake for a share of the channel points, with its own
  maximum and an optional chance. ≤ bets on the side with the fewest channel points, ≥ on the
  side with the most. The first line that fits places the bet, once the minimum of bettors is
  reached. “Copy as text” shares the table, and “Paste a table” takes someone else's.
- **“As soon as the conditions are met”**, in “When to bet”, bets after a minimum time, one minute by
  default, once every condition is met. When voting ends without that, the Journal says why no bet
  was placed.
- **“The outcome with the chosen title”**, and “Only predictions whose title contains” your words.

A bet under 10 channel points is never placed, nor one with nobody on another side: it could win
nothing. Only “As soon as voting opens” still bets first, without a betting table.

## Virtual strategies

Up to 5 strategies per channel bet virtual channel points on its real predictions, side by side, in the
channel's options. Each has its balance, stake, timing and conditions, and shows its net profit,
ROI, win rate, maximum drawdown and why it last placed no bet. Its virtual stake counts in the
odds it would have been paid, and it follows the rules of a real bet: none on a paused account, an
excluded live or with “Farm channel points” off.
No real channel point is ever spent, even with “Bet on predictions” off.

The account's **Virtual strategies** tab, on its Channel points page, lists those of every channel, the
best first: by net profit, or by ROI, win rate, bets or smallest drop. A strategy with no bet won
or lost yet goes last. Each one is turned on or off, started again or edited there, and “Add a virtual strategy”
asks for its channel first. In the channel list, a channel that has some shows a button to them.
