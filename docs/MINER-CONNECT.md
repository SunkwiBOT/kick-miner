# Miner Connect, the browser extension and its userscript

Miner Connect adds a Kick account to Kick Miner in one click. It comes as a browser extension
for Chrome, every Chromium browser (Brave, Edge, Opera, Vivaldi, Helium…) and Firefox, and as a
userscript for any userscript manager (Tampermonkey, ScriptCat, Violentmonkey, Greasemonkey,
Userscripts, FireMonkey…), attached to every release. It reads one value, kick.com's
`session_token` cookie, sends it nowhere but to the Kick Miner that asked for it, after you
click “Send”, and has no account, analytics or remote code.

The browser extension is closed source, published on the
[Chrome Web Store](https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih) and
[Firefox Add-ons](https://addons.mozilla.org/firefox/addon/miner-connect/)
(Firefox's reviewers read its full sources); this page is what Kick Miner needs from it and
what protects your account on the way. The userscript (`miner-connect/userscript/`), the session
format and the checks both sides make (`miner-connect/protocol/`) are here, readable.

## Using it

1. Install Miner Connect: the extension from the Chrome Web Store or Firefox Add-ons, or the
   userscript in a userscript manager. Kick Miner's “Add an account” has the links, with each
   browser's logo, and a step-by-step animation of the whole flow.
2. In Kick Miner, “Add an account” → “Add with Miner Connect”. Kick Miner opens a one-time
   session and kick.com in a new tab, the session in the address's fragment:
   `https://kick.com/#miner-connect=<base64url of {"origin", "nonce", "expiresAt", "v"}>`.
3. On kick.com, signed in, Miner Connect asks “Send this Kick account to Kick Miner at
   `<address>`?”. “Send” posts the session with the nonce to that address; the account
   appears in Kick Miner, whose setup wizard opens. “Cancel” forgets the session.

There is nothing to pair and nothing to set up: no code, no address to type, no countdown.

The extension always shows the session token too, in a code pane, hidden until “Show”, with
“Copy”, for the paste field of the same dialog: the way in wherever one click cannot go. Signed
out of kick.com, it says so, with “Reload the page”.

Without Miner Connect, the token can be copied by hand, the last option “Add an account”
gives: on kick.com, the browser's developer tools, “Application” › “Cookies” (“Storage” ›
“Cookies” in Firefox), the value of the `session_token` cookie, pasted in the same field. It
is a full sign-in to the Kick account: give it only to your own Kick Miner.

### Where one click works

A session travels in one click only over a hop nobody can read on: HTTPS, or this very
computer. Everywhere else, “Add an account” shows “Add with Miner Connect” disabled, the reason
right under it, and the token is pasted instead: the install links stay, since Miner Connect
still copies the token.

| Kick Miner, opened as | One click | Why |
|---|---|---|
| The desktop app's window | Yes | To the app's own `http://127.0.0.1:48733`: loopback, never on a network. |
| A server (Docker, a binary) at `http://localhost:<port>` on the same computer | Yes | Loopback. |
| A server behind a reverse proxy at `https://…` (`MINER_PUBLIC_URL`, or `MINER_PROXY_NETWORKS` with the proxy's `X-Forwarded-Proto: https`) | Yes | HTTPS; a sign-in in front of it (Authelia, Authentik, oauth2-proxy…) is passed with its own cookie. |
| Home Assistant's own page (ingress) with Home Assistant at `https://…` (its own certificate, a reverse proxy, Home Assistant Cloud) | Yes | HTTPS, through Home Assistant's sign-in: the request carries the browser's own ingress session. |
| The desktop app's remote access through Cloudflare (`https://…trycloudflare.com`) | Yes | HTTPS, to that one address. |
| A server or Home Assistant at `http://<address on the network>` | No: paste | Anyone on the network could read the session on the way. |
| The desktop app's remote access through Tailscale (`http://<machine>.<tailnet>.ts.net:<port>`) | No: paste | The browser sees plain HTTP: it cannot tell the hop is encrypted, so neither can Miner Connect. |

## The one-time session

- **Opened by the user**, in the dashboard (`POST /api/login-flow/kick-login/arm`, behind the
  dashboard's sign-in and an unlocked vault, or the desktop window's own command): 24 random
  bytes, base64url, kept in memory only, for 10 minutes. Pressing the button again replaces it;
  closing the dialog, signing out of the dashboard or locking the app closes it.
- **Bound to its entrance**: the session remembers where it was opened, the desktop window, or
  the web server as the browser reached it (its `Host`, and the Home Assistant user the
  Supervisor signed in through ingress), and its nonce opens that entrance only.
- **Only over a secure hop**: the web server opens and takes a session only over HTTPS (the
  public mode, or a proxy it trusts saying so) or from a loopback `Host` (`localhost`,
  `127.0.0.0/8`, `[::1]`); anything else answers `HTTPS_REQUIRED`.
- **`origin`** is where the miner listens, written by the dashboard: the desktop app's own
  `http://127.0.0.1:48733`, or the dashboard's address as the browser sees it, with the path a
  reverse proxy or Home Assistant serves it under (`https://home.example/kick-miner`,
  `https://ha.example/api/hassio_ingress/<token>`).
- **`expiresAt`** is the session's end, from the browser's own clock (the dashboard's), which
  the extension compares with the same browser's clock.
- **`v`** is the protocol version the session and the request it leads to share: absent on a
  session older than this field, read as 1. A session naming a version past the extension's own
  gets `UPDATE_REQUIRED`, never `MALFORMED`: the miner is newer than the extension reading it.
- **On the desktop**, the app listens on `127.0.0.1:48733` only while a session its window
  opened is open, and answers only that `Host`.
- **Single use**: the miner compares the nonce in constant time; the first request carrying it
  through its entrance spends it, before Kick is even asked, whatever Kick answers. A wrong,
  used or lapsed nonce, or one sent through another entrance, gets the same
  `409 KICK_LOGIN_NOT_ARMED` as no session at all, and spends nothing.

### In the extension

Miner Connect takes the session out of kick.com's address before kick.com's own scripts run, and
checks it as `miner-connect/protocol/handoff.ts` does: `origin` must be an `http://` or `https://`
address with no user name, password, query or fragment, already in canonical form, and either
HTTPS or this computer (`localhost`, a name under `.localhost`, `127.0.0.0/8`, `[::1]`); the nonce
must look like a miner's; `expiresAt` must be in the future and at most 15 minutes ahead; a
session naming a version past this build's own shows “update the extension” instead of the
usual “not valid”; a nonce already sent or dismissed is refused. It keeps the session in the
browser's memory for that tab only, and opens its popup.

The popup shows where the session goes, its host always whole (a long path, such as Home
Assistant's ingress token, cut in its middle until clicked), and sends nothing before “Send”.
“Send” first asks the browser for that one host (the browser's own prompt naming it, once per
host), then posts `{ session, nonce, v }` to `<origin>/kick-login` with that address's own
cookies, for a sign-in in front of the miner, and never follows a redirect. An answer that is not
the miner's (a sign-in's `401`/`403`/`407`, a redirect, a page served in its place) is never taken
for an added account: the popup says the address wants a sign-in first, and the token is there
to copy. A miner too old to understand this build's own request version answers
`KICK_LOGIN_PROTOCOL_TOO_NEW`, read as “update the miner, then send again”; the nonce it carried
is not spent, and the same “Send” works once the miner is updated.

### In the userscript

The same steps in one file (`miner-connect/userscript/`, built to `miner-connect/dist/miner-connect.user.js`):
it runs at `document-start` on kick.com, takes the fragment out of the address, shows its card
in a closed shadow root, reads `session_token` from `document.cookie` (kick.com's own page reads
it the same way), and posts with the manager's own request, `GM_xmlhttpRequest` or
`GM.xmlHttpRequest`, whichever the manager gives. Its `@connect *` makes the managers that know
it ask the user before the first request to each host. Only a real click (`isTrusted`) sends.
The card shows the token too, with “Show” and “Copy”. Where kick.com keeps its cookie from
scripts (`HttpOnly`), the card says so and points to the extension.

## What the extension is allowed to do

It reads one cookie, kick.com's `session_token`, and kick.com's address; it keeps a tab's session
in the browser's memory only, never on disk, never synced; it reaches a Kick Miner only through a
permission asked for that one host, on “Send”. Firefox lists the session as data transmitted
(`authenticationInfo`): it leaves the browser, for the Kick Miner you chose to send it to, and
nowhere else.

## Threat model

**What is protected**: the Kick session token (a full sign-in to the account) and the miner's
accounts. **Who may attack**: any website the user visits, a link in a message, someone on the
same network (Wi-Fi, a compromised router), another user of the same Home Assistant, another
browser extension. **Out of scope**: malware on the user's computer (it already reads the
browser's cookies) and a compromised kick.com (it already holds the session).

### Origin binding

WebAuthn binds an assertion to the origin it was made for, and the relying party checks it
([WebAuthn §13.4.9](https://www.w3.org/TR/webauthn-3/#sctn-validating-origin)); OAuth's
authorization code is bound to its client and exact redirect address
([RFC 9700 §4.1](https://www.rfc-editor.org/rfc/rfc9700#section-4.1)). Miner Connect does the
same both ways:

- The miner binds each session to the entrance that opened it (`KickLoginEntrance`): the
  desktop window's own server, or the web server's `Host` plus the Home Assistant user. A nonce
  copied to another name of the same server, to the desktop's local server, or sent by another
  Home Assistant user is refused like a wrong one, and spends nothing.
- The extension sends only to the address the session names, shown in full before “Send”,
  confirmed again by the browser's own permission prompt for that host, and only that host's
  cookies travel with it.

What it cannot do is tell your Kick Miner from a look-alike you were lured to open “Add with
Miner Connect » in: see the phishing row below.

### Threats, one by one

| Threat | What stops it |
|---|---|
| **DNS rebinding**: a page of another site rebinds its own name to the miner's address, to talk to it as same-origin | The local mode admits only a `Host` no other site can be (an IP address, a one-label name, `.local`, `.localhost`, `.home.arpa`, `.internal`, `MINER_ALLOWED_HOSTS`); the public mode only `MINER_PUBLIC_URL`'s; the desktop server only `127.0.0.1:48733`. A rebound page names its own host: refused before any route. It would need the nonce anyway, and the `Origin` check refuses a web page. |
| **Plain HTTP on the network** | Anyone on the way reads both the nonce and the session. So one click needs a secure hop, checked three times: the dashboard offers “Add with Miner Connect” only in a secure context (`window.isSecureContext`: HTTPS, or this computer, the W3C's [potentially trustworthy origins](https://www.w3.org/TR/secure-contexts/#is-origin-trustworthy)); the extension and the userscript refuse any other `origin`; the server opens and takes a session only over HTTPS it can vouch for or a loopback `Host` (`HTTPS_REQUIRED`, nothing spent). The token can still be pasted: that is the user's own choice of address, the same hop as every other request of that dashboard. |
| **Mixed content** | No page ever posts the session: the extension's own page (`chrome-extension://`, `moz-extension://`) does, with the host's permission, so no HTTPS page is made to load from plain HTTP. The desktop's plain `http://127.0.0.1` is loopback, which the browsers treat as trustworthy; Chrome's [Local Network Access](https://developer.chrome.com/blog/local-network-access) prompt is for web pages, and an extension with the host's permission is not held to it. |
| **Home Assistant's ingress session**: the dashboard sits behind `/api/hassio_ingress/<token>/`, which Home Assistant opens only with its `ingress_session` cookie, set by its own page with `SameSite=Strict`, `path=/api/hassio_ingress/` and, over HTTPS, `Secure` ([frontend `ingress.ts`](https://github.com/home-assistant/frontend/blob/dev/src/data/hassio/ingress.ts)) | The extension posts with that host's cookies. A request an extension page makes to a host it holds the permission for counts as same-site for cookies in Chromium ([SameSite testing notes](https://www.chromium.org/updates/same-site/test-debug)) and in Firefox, `Strict` cookies included, third-party cookies blocked or not (Total Cookie Protection partitions web pages' cookies, not an extension's own requests). So the request reaches the Supervisor only as the user signed in to Home Assistant in this browser, which then names that user to the app (`X-Remote-User-Id`, [ingress](https://contributors.home-assistant.io/apps/guides/ingress/#know-who-is-there)), the user the nonce is bound to. A browser without that session (Home Assistant in another browser, a Firefox container or a private window, an ingress session ended) gets Home Assistant's own `401`: the popup says the address wants a sign-in first, and the token is there to copy. The cookie never goes anywhere else: the browser sends a host's cookies to that host only. |
| **Cross-site requests (CSRF) and `Origin`** | `/kick-login` takes no ambient credential: the miner drops the dashboard's cookie, its password and a proxy's sign-in header from an extension's request (`gate::admit`), so only the nonce counts. A web page always names itself in `Origin` on a POST: only an extension's page (`chrome-extension://`, `moz-extension://`) or no `Origin` (a userscript manager's request, a non-browser client) gets past, on the server and the desktop server alike; a page's JSON request is stopped by the browser's CORS preflight, which the miner answers only for an extension. The arming route is a dashboard write: same-origin only (`Sec-Fetch-Site`, else `Origin`), behind the sign-in. |
| **Guessing the nonce** | 192 random bits (24 bytes from the operating system's generator), single use, 10 minutes, compared in constant time, through one entrance: a wrong guess spends nothing and learns nothing, and no number of tries within 10 minutes comes close. |
| **A stolen nonce** | It adds an account to the Kick Miner that drew it, through the entrance that drew it, once, for 10 minutes, nothing more: no access to the dashboard or other accounts. Through ingress, only by the same Home Assistant user. |
| **The remote access's own sign-in**: the dashboard password, its session cookie, a proxy's sign-in header | Opening a session needs the dashboard's sign-in (the password, its `HttpOnly`, `SameSite=Strict` cookie, `Secure` over HTTPS, or a trusted proxy's header from `MINER_PROXY_NETWORKS`) and an unlocked vault: the nonce is a capability that signed-in session hands out for one account, as an authorization code is. Taking the session needs none of them (the extension may run in another browser profile): the nonce, its entrance and a secure hop are the gate, and none of the dashboard's credentials is read on that route. |
| **Phishing**: a site opens kick.com with its own address as `origin`, to receive your session; or a look-alike address | Nothing is ever sent by itself: the popup names the address, its host always whole (punycode for an international domain name, never shortened; only a long path is cut in its middle until clicked), with a line telling to send only right after “Add with Miner Connect” in your own Kick Miner, and the first send to a host goes through the browser's own permission prompt, which names that host again (the userscript manager's `@connect` prompt does the same). Your own Kick Miner never needs you to type or check an address, so an unexpected question is the warning. A link with a `javascript:`, `file:`, credential-carrying (`http://127.0.0.1:48733@evil.example`), non-canonical or plain-HTTP-across-the-network address is refused outright. Binding the session to the tab that opened kick.com would not stop it: the phishing page is that tab, at the address it names. |
| **A site opening such links again and again**, hoping for a tired click | Each one needs a kick.com tab the browser lets that site open; the question names the address each time, nothing is sent without a click, and a host already allowed for 127.0.0.1 still shows its port. |
| **A compromised local network** (a rogue Wi-Fi, ARP or mDNS spoofing, a hostile router) | Over HTTPS it can only drop the request: the certificate fails, nothing is sent. The plain-HTTP paths that would hand it the session are not offered in one click, and the extension refuses them. Loopback never reaches the network. |
| **Redirects** | The extension never follows one (`redirect: "manual"`): a `307` would carry the session's body to another address. The userscript asks its manager not to (`redirect: "manual"`, where supported) and treats an answer from another address as a sign-in's. |
| **Replay** of a session, or of an address opened twice | The miner spends the nonce at its first use; the extension remembers it for the browser's session and offers it no more; the fragment is taken out of the address, so a reload or the back button does not bring it back. The browser's history may keep the address it was opened at: by then its nonce is spent or about to lapse. |
| **kick.com's own scripts** reading the nonce | The content script removes the fragment before they run; a fragment never reaches kick.com's server nor a `Referer`. kick.com already holds the session itself: the nonce gives it nothing more. |
| **Another program listening on `127.0.0.1:48733`** while the desktop app is closed | It could receive a session only through a link you open and confirm yourself, toward that address. A program running on your computer can already read the browser's cookies. The app itself never listens there outside a session its window opened. |
| **Another browser extension** | It cannot read Miner Connect's storage or popup. It could post to `/kick-login` (any extension's origin passes the `Origin` check), but only with the nonce, which only kick.com's address carried and which Miner Connect takes out of it first. An extension with access to kick.com can already read the session cookie itself. |
| **The token in logs** | Never written: the miner logs no request body, only the status of a body it refused (`serde`'s own message could quote it back), and its logs pass through the session redaction; the session and the nonce travel in the POST body, never in an address, so no proxy, Home Assistant or Cloudflare access log holds them; the extension and the userscript log no body either. The nonce does appear in kick.com's address for an instant, never the token. |
| **A malicious extension or userscript update** | Updates go through the stores' review; the extension ships unminified, readable as it runs, its full sources handed to Firefox's reviewers; the userscript is one readable file attached to each release. |
| **The session itself** | It is a full sign-in to the Kick account: hidden until “Show”, never written to the extension's storage, never sent anywhere but to the address you confirmed, which stores it encrypted. |

### How others do it

- **Bitwarden, 1Password, KeePassXC** pair their browser extension with their desktop app
  through native messaging, never the network: the browser starts the app's helper and only the
  extension ids in its manifest may talk to it
  ([Bitwarden](https://contributing.bitwarden.com/getting-started/clients/browser/biometric));
  1Password also checks the browser's code
  signature ([1Password](https://support.1password.com/1password-browser-connection-security/)),
  KeePassXC adds a key exchange and an association the user names
  ([keepassxc-browser protocol](https://github.com/keepassxreboot/keepassxc-browser/blob/develop/keepassxc-protocol.md)).
  Kick Miner reaches servers, Home Assistant and remote machines, where native messaging cannot
  go; the one-time, entrance-bound nonce plus a secure hop plays the pairing's part, and the
  user's own click plays the user's confirmation.
- **Home Assistant's own apps** trust ingress by the Supervisor's fixed address `172.30.32.2`
  and its `X-Remote-User-*` headers, never a header a client sent
  ([ingress](https://contributors.home-assistant.io/apps/guides/ingress/)): Kick Miner reads the
  user only from that address.
- **OAuth for native apps** sends its code back to the app on a loopback address
  ([RFC 8252 §7.3](https://www.rfc-editor.org/rfc/rfc8252#section-7.3)), the desktop
  server's way, and the [OAuth security best practice](https://www.rfc-editor.org/rfc/rfc9700)
  asks for HTTPS everywhere else, exact addresses and one-time codes.

## Building the userscript

From the repo root, after `npm ci`:

```bash
npm run userscript:build    # miner-connect/dist/miner-connect.user.js
```

The version is Kick Miner's own (`package.json`). Its texts are Kick Miner's `messages/*.json`
keys `extension_*`, in its 29 languages. It is attached to each GitHub release as
`miner-connect.user.js`: Kick Miner links
`https://github.com/SunkwiBOT/kick-miner/releases/latest/download/miner-connect.user.js`, which a
userscript manager installs and checks for updates (`@updateURL`).

The extension's sources never ship in this repository: `.github/check-public-tree.py` fails a
release whose tree holds any of them.
