# Journal & statistics

Every event and request, the Stats page, pauses, and what an account's error messages mean.

## Journal

The **Journal** keeps every event, by account and by tab, with why each watch started or stopped,
each line in your language. Its technical logs add every request sent to Kick and to other
services. The claimed Drops export as CSV.

“Every prediction”, a switch at the top of the Activity tab, shows each prediction
once its vote is closed, with its sides, their channel points, its winner once it is known, and why
no bet was placed on it. It
lists the accounts whose “Prediction history” is on (see below),
and is on by itself for them. These predictions say “Recorded”: the account placed no bet on them.

## Stats

The **Stats** page shows channel points, Drops and watch time over 7, 30 or 90 days, and a curve
per channel. “Prediction history”, in an account's settings, keeps every prediction it sees,
exported from the Stats page. “Detailed prediction history” adds each prediction's numbers over time, the balances around the
bet, the settings and the checks behind it, in the JSON export, and “Keep predictions for”
gives them a time of their own, the Journal's until you choose another. “Except on these channels”
leaves out the channels you name.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" alt="The Stats page over 30 days"></a>

## Pauses

Pause one account or all of them, until you resume or for a set time, and a daily pause between
two times. Each account's state shows at the end of its row in the account list: running,
starting, paused, a warning or an error to act on.

## An account shows a problem

When Kick has a problem on its side, the account says so in full: what Kick no longer gives (the
sign-in check, the Drops inventory or which channels are live), since when, what goes on meanwhile,
and when Kick Miner tries again. The streams under way are still watched and earn their channel
points, and the next try comes by itself. A failure that passes within 5 minutes only shows in the
technical logs.

- **“Kick has had a problem on its side”** or **“Kick has been refusing to answer”**: you have
  nothing to do. If it lasts, check the account's proxy or install the latest update.
- **“`web.kick.com` does not answer from here”**: the rest of Kick answers. Either Kick has a problem
  at that address, and it comes back by itself, or your network blocks it, and a VPN or a proxy
  solves it. The message has a button to the proxy setting.
- **An address “could not be reached several times in a row”**: Kick no longer counts the time
  watched, so neither Drops nor channel points come in meanwhile. The account says it until the time
  counts again.
- **“Nothing could be read on Kick”**, on an account's overview: its campaigns and live channels show
  there as soon as Kick answers.

“See the details in the logs”, at the end of an error message, opens the technical logs on that
account, with its errors and warnings only.
