# Open the dashboard on your phone

See and control Kick Miner from your phone, at home or away.

- **You use the desktop app:** its **Remote access** does it, with [Tailscale](#tailscale) or with a
  [Cloudflare Quick Tunnel](#cloudflare).
- **Kick Miner runs on a server, with Docker or in Home Assistant:** go to [On a server](#server).

| | Tailscale | Cloudflare Quick Tunnel |
|---|---|---|
| **To install** | Tailscale, on the computer and on the phone | `cloudflared`, on the computer only |
| **An account to create** | A Tailscale account | None |
| **Who can reach the address** | Only the devices of your Tailscale network | Anyone who has it: only your password protects it |

With both, the computer must be on and Kick Miner open; its window can be closed to the tray. Remote
access stops when you quit the app. Start it again to get a new address and a new QR code.

## <a name="tailscale"></a>With Tailscale

1. On the computer, install [Tailscale](https://tailscale.com/download) and sign in. On a Mac, also
   read [On a Mac](#mac).
2. On the phone, install the Tailscale app from its store and sign in **with the same account**.
   Leave it connected.
3. In Kick Miner, open **App settings › Security & proxy › Remote access**.
4. In **Method**, choose **Tailscale**.
5. In **Dashboard password**, type a password of 12 characters or more. It is only for this access:
   your phone will ask for it.
6. Click **Start**.
7. Scan the QR code with the phone's camera, open the address, type the password, then tap
   **Sign in**.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/phone-tailscale.avif"><img src="../media/en/phone-tailscale.avif" alt="Remote access with Tailscale: the method and the password, then the address and its QR code"></a>

The address starts with `http://`, so the browser may call it not secure. It only works between your
own devices, and Tailscale encrypts what goes through.

**If it does not work:**

- **“Tailscale is not installed or not running.”** Install Tailscale. If you did it while
  Kick Miner was open, quit the app, open it again and try again.
- **“Tailscale is not running or not signed in.”** Open Tailscale on the computer and sign in.
- **“Tailscale has no address for this computer yet”.** Turn MagicDNS on, on the
  [DNS page of Tailscale](https://console.tailscale.com/admin/dns), then click **Start** again. It is
  already on for Tailscale networks created since October 2022.
- **The phone does not open the address.** Check that Tailscale is connected on the phone, with the
  same account, and that the computer's firewall lets Kick Miner accept connections.

## <a name="cloudflare"></a>With a Cloudflare Quick Tunnel

Nothing to install on the phone, and no account.

1. On the computer, install [`cloudflared`](https://developers.cloudflare.com/tunnel/downloads/). On
   Windows, take the **MSI**: the app does not find the executable alone. On a Mac, also read
   [On a Mac](#mac).
2. In Kick Miner, open **App settings › Security & proxy › Remote access**.
3. In **Method**, leave **Cloudflare Quick Tunnel**.
4. In **Dashboard password**, type a password of 12 characters or more. The address is open to the
   Internet: choose a long one that you use nowhere else.
5. Click **Start**. The address can take up to 30 seconds.
6. Scan the QR code with the phone's camera, open the address, type the password, then tap
   **Sign in**.

<a href="https://raw.githubusercontent.com/SunkwiBOT/kick-miner/refs/heads/main/docs/media/en/phone-cloudflare.avif"><img src="../media/en/phone-cloudflare.avif" alt="Remote access with a Cloudflare Quick Tunnel: the method and the password, then the address and its QR code"></a>

The address changes completely at each start, and Cloudflare does not promise that it always works.
For everyday use, take Tailscale.

**If it does not work:**

- **“cloudflared is not installed: install it, then try again.”** If you installed it while Kick Miner
  was open, quit the app, open it again and try again.
- **“cloudflared did not open the tunnel. Check the connection, then try again.”** The network may
  block it: try another one, or Tailscale.

## <a name="mac"></a>On a Mac

Opened from the Finder or the Dock, Kick Miner does not find the `tailscale` and `cloudflared`
commands. Open it from the Terminal instead:

1. Install the command. For Tailscale, take the **Standalone** version, then in its **Settings**, in
   **CLI integration**, choose **Show me how**, then **Install Now**. For Cloudflare, run
   `brew install cloudflared`.
2. Quit Kick Miner, then run this line, and leave the Terminal open:

   ```bash
   "/Applications/Kick Miner.app/Contents/MacOS/kickminer"
   ```

## <a name="server"></a>On a server, with Docker or in Home Assistant

The dashboard already opens in any browser, so there is no **Remote access** to start.

- **At home,** on the same network: open `http://<the server's address>:8080` on the phone and type
  the dashboard's password. More: [Docker](docker.md).
- **Away, with Tailscale** on the server and on the phone: open the server's Tailscale IP address,
  with `:8080`. To open it by its name, add that name to
  [`MINER_ALLOWED_HOSTS`](docker.md#variables).
- **Away, at your own address:** put it behind an HTTPS reverse proxy, with
  [`MINER_PUBLIC_URL`](docker.md#variables). See [the reverse proxy examples](../reverse-proxy/README.md). Never open the port to the Internet
  without HTTPS.
- **In Home Assistant:** the app is in the sidebar, so it opens wherever your Home Assistant does. See
  [Home Assistant](home-assistant.md).
