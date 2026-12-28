# Drops

Every running Kick campaign, each account's farm list, exclusions and the inventory.

## Every campaign

The **Drops** page shows every running Kick campaign as a calendar or as cards, with search,
filters and each campaign's details. The list comes from [Kick Alerts](https://kick-alerts.com):
every 2 minutes once you sign in to kick-alerts.com (see [Kick Alerts account](kick-alerts-account.md)).
Every campaign shows its start and end dates, “From 12/16/26 to 12/23/26”, beside its time left.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" alt="Every campaign as a calendar, as cards, then a campaign's details"></a>

## What to farm, in order

Each account's **Drops** page has its farm list, “What to farm, in order”: priority categories,
in-game items, emotes, linked categories, unlinked categories and badges. Drag the rows into your order,
switch one off, or keep a row to your pinned campaigns: one not pinned then waits, even placed
by hand, and says so, unless it is one of your priority categories. Campaigns placed by hand stay above every
row; within a row, the soonest end or the fewest minutes left goes first. Every change saves at
once, with “Apply to other accounts”. A new account farms every row, “Unlinked categories”
for its priority categories only.

“Save a campaign about to be missed”, under “Then, order by”, is on by default. A campaign lower in
the list goes first when it would end before its turn and the ones above still have time to finish
after it, with an hour to spare. Your quiet hours are counted. Your order does not change, no campaign above it is
given up for it, and those you pinned or placed by hand stay first. “Why?” says it on the campaign.

With “Unlinked categories” off, a campaign whose publisher account is not linked is not farmed,
unless you placed it yourself in the farming order; it says why, next to “Link the publisher
account”. On a new account, that row takes “Only my priority categories”: the campaigns of your
priority categories are farmed even without a linked publisher account, in the “Priority categories”
row, which must be on, and those of every other category are not. It can also take all of them, or
only the pinned ones; switched off, it keeps the choice for later. An account added before
version 1.2.0 keeps what it had. A Drop still not claimed is lost
when its campaign ends if the publisher account is not linked by then.

“Badges”, “In-game items” and “Emotes” take every campaign where one is still to earn, whatever
rewards come before it. A badge the account already claimed no longer counts for “Badges”, even in
another campaign: that campaign then goes to a lower row, if one takes it. The miner knows the
badges it claimed, as long as its journal keeps them, and those Kick still lists as claimed.
“Badges” starts last, since a badge can ask for hundreds of hours: drag it up to put badges first.
An account added before this row existed has it last and off, so nothing changes until you turn it
on.

A campaign's progress is one bar, a stretch per reward as long as its minutes. Point at a stretch,
tap it or reach it from the keyboard (Tab, then the arrows) for that reward: its picture, name and
type, its minutes, its step and whether it is done, being farmed or waiting, and for a reward
finished but not claimable, why. The same bar shows on the Home page, on each campaign of the
farming order and above the rewards of the campaign an account farms; each Drop also says how many
minutes are left to watch.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" alt="The farming order, then “What to farm, in order”"></a>

“Watch Drops on my channels for channel points” watches your own channels when their stream counts
for the campaign. Under it, “For Drops, prefer a channel the account follows”, off by default, puts a
followed channel right after yours and before the others that give the reward. It is looked for among
the campaign's most watched channels (100 at most), and the first 1,000 channels the account follows
count. A campaign Kick does not credit for 30 minutes of real watching is set aside and
tried again after 6 hours, after 1 hour when it ends within 24 hours, never after its end; the
queue says why a campaign waits. A campaign that is skipped shows in the queue too, dimmed, at the
place it would have: “Skipped campaigns” opens the ones of that place. Its “Why?” says what keeps it out and names the setting that decides, with a button that opens it.
Pin it from there when a row keeps it out, or farm again one you ignored. “Hide skipped campaigns”,
above the queue, takes them all away, and this device remembers it. The account's **Overview** lists
the first six campaigns to come the same way, with the skipped ones among them.

## Exclusions

Ignore a campaign or a Drop, exclude a category or a word, each on the sides you choose, Drops and
channel points, and skip the campaigns that cannot finish in time. A campaign left out says which
exclusion holds it. On the channel points side, a channel streaming an excluded category, or whose
live title holds an excluded word, is skipped for the next one. A channel in **Excluded channels** is
never watched, for anything (see [Leave a channel](channel-points.md#leave-a-channel)).

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" alt="A category and a word excluded"></a>

## Inventory

Each account's **Kick inventory** sorts its rewards into to claim, in progress, waiting for the
publisher account link, and claimed, sorted as you like. “Claim Drops automatically” is on by
default; a reward whose category needs a Kick Connect link waits for it, with a button that opens
the Connect page. The refresh button reads Kick again, at most once a minute, and the page says
when it was last read.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" alt="The Kick inventory and its sections"></a>
