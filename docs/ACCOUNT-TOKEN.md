# Account Token, the browser extension

Kick Miner needs the session token of each Kick account it farms with. Account Token, our browser
extension, shows it to you so that you can paste it in “Add an account”. It works in Chrome, every
other Chromium browser (Brave, Edge, Opera, Vivaldi, Helium…) and Firefox.

It was called Miner Connect, and sent the account to Kick Miner by itself. It no longer talks to
any app: it shows the token, and you paste it.

## Using it

1. Install Account Token from the
   [Chrome Web Store](https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih) or
   [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/miner-connect/).
2. Open kick.com, signed in to your account, and click the extension.
3. Click “**Copy**”. The token stays hidden unless you click “**Show**”.
4. In Kick Miner, click “**Add an account**”, paste the token and click “**Next**”.

“**Show me how, step by step**”, in the same window, plays these steps.

Without Account Token, [Cookie-Editor](https://cookie-editor.com/) copies the same value: kick.com's
`session_token` cookie. “Add an account” takes these two ways and no other, and never asks for your
Kick password.

## What it reads and what it sends

- It reads one value on kick.com, the `session_token` cookie, and the name and picture of the
  account you are signed in to.
- It reads the same on twitch.tv, only if you allow it.
- It sends nothing anywhere and keeps nothing. It has no account, no analytics and no remote code.

The extension is closed source. Firefox's reviewers read its full sources, and
`.github/check-public-tree.py` fails a release of Kick Miner that would hold any of them.

## The token

Whoever has this token can use your Kick account. Paste it only in an app you run yourself, and
never send it to anyone.

Kick Miner checks the token with Kick, then stores it encrypted. It is never written to the logs.
Signing out of kick.com in the browser you copied it from ends it on Kick, and Kick Miner then asks
you to sign in again.

On a dashboard opened over plain HTTP across your network, everything you type can be read on the
way, this token included: open Kick Miner on its own computer or over HTTPS
([reverse proxies](reverse-proxy/README.md)).
