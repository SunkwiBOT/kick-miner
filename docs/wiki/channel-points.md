# Channel points

Each account's channel list, its watch order, goals, followed channels and bets on predictions.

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
more; those you add by hand are not counted. The strategies you choose there go to them all, and what you change on one of them stays.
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

A strategy bets on the predictions of its channels. Bets can lose channel points: keep the stake
small. With “Farm channel points” off, no bet is placed on any
channel.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" alt="The betting strategies, a new one made from a betting table, then the history of the bets"></a>

What you can set in a strategy, all off by default:

- **“Keep minimum odds after my bet”.** Your own bet lowers the odds. The stake is cut so that they
  are at your minimum when the bet is placed, the bets of your other accounts counted in. The
  bets of other people may still move them until voting ends.
- **“Loss limit on each channel”.** The most the bets of one channel can lose: a stake is cut to what is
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
- **“The outcome with an accepted title”** bets on the outcome with one of your “Accepted titles”. Each
  title “equals” the whole title, or is a word it “contains”: a click changes which. Case, accents,
  emoji and end punctuation do not count, unless an outcome has your title exactly as you wrote it.
  If several outcomes have an accepted title, no bet is placed. “Add a list” adds ready lists of yes
  and no, and the titles of your other strategies.
- **“Only predictions whose title contains”** one of your texts, as many as you like.
- **“No bet when nobody has staked on another side”** is on by default: such a bet could win nothing.
  Turned off, the bet is placed all the same.

The stake is a share of your balance, from **0.1%** to 100%, by tenths, rounded down to a whole point.

A bet under 10 channel points is never placed. “As soon as voting opens” bets first, before anybody has
staked on another side, unless you use a betting table.

## Strategies

The **Bets** tab of an account's Channel points page holds its strategies. Each one has a name, its
settings and its channels, and is **Virtual** or **Real**:

- **Virtual** bets channel points that do not exist on the channels' real predictions. No real channel
  point is ever spent. Its virtual stake counts in the odds it would have been paid, and it follows
  the rules of a real bet: none on a paused account, an excluded live or with “Farm channel points”
  off. A channel can try 5 of them side by side, each with its own balance there.
- **Real** bets the account's channel points. One press changes it, after a question that says so.
  Only one strategy bets for real on a channel: a second one takes the place of the first there.

A channel no strategy lists gets no bet. The channels added by “Add the channels I follow” take the
strategies you choose in its options, none at first. In a channel's options, “Bets” names its
strategies and opens the tab.

**History**, beside **Settings**, lists every bet with its prediction, side, odds, stake and gain,
the virtual ones and the real ones never together, by strategy, channel, period and result, with the
predictions let go and why. Bets paid back are counted apart: they are neither won nor lost. “Export
the bets” saves what is shown as CSV or JSON. A removed strategy takes its bets with it. A channel you
take out keeps them.

After an update from a version where each channel had its own bets, every channel keeps exactly its
settings. The channels that had the same ones share a strategy, named after its settings until you
name it, and the virtual strategies keep their name, balance and bets.
