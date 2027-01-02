# Install

Download and install Kick Miner on Windows, macOS and Linux, or as a server, and where it keeps its data.

The desktop app (Linux, Windows, macOS) and the Docker image show the same dashboard. Docker runs on
a VPS, a NAS or a Raspberry Pi, with no screen or browser on that machine: the dashboard opens in any
browser. See [Docker](docker.md).

The desktop app's **Interface size** setting makes the whole window larger or smaller, from 80 % to
150 %; Ctrl with + or - changes it a step at a time and Ctrl with 0 puts it back to 100 %. In a
browser, the dashboard follows the browser's own zoom.

The desktop app keeps the computer from going to sleep on its own while an account farms. The screen
can still turn off, and you can still put the computer to sleep yourself. Where keeping it awake
would block one of these, as on XFCE, or on GNOME 49 and older with a recent system, the app does
not do it and tells you. It lets go when every account is paused, when nothing is left to watch for
5 minutes and when the app closes. On battery the computer sleeps as usual, unless you turn **Not on
battery** off. **Keep the computer awake**, in **App settings › General**, turns it all off.

## Download

Download the file for your system from the
[latest release](https://github.com/SunkwiBOT/kick-miner/releases/latest).

| System | Package |
|---|---|
| **Windows** · x64 | [Installer](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_x64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_x64_portable.exe) |
| **Windows** · ARM64 | [Installer](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_arm64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_windows_arm64_portable.exe) |
| **macOS** 13 or later · universal: Intel and Apple Silicon | [Disk image](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_macos_universal.dmg) (`.dmg`) |
| **Linux** · x86-64 | [`.AppImage`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.AppImage), [`.deb`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.deb) (Debian, Ubuntu) or [`.rpm`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.rpm) (Fedora, openSUSE) |
| **Linux** · ARM64 | [`.AppImage`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.AppImage), [`.deb`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.deb) (Debian, Ubuntu, Raspberry Pi OS) or [`.rpm`](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_arm64.rpm) (Fedora, openSUSE) |
| **Linux server** · x86-64 or ARM64 | The server alone, without Docker ([x86-64](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner-server_linux_x64) or [ARM64](https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner-server_linux_arm64)) |

On Linux, you can also install from a terminal. On ARM64, replace `x64` with `arm64` in
the commands.

Debian, Ubuntu, Raspberry Pi OS:

```bash
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.deb
sudo apt install ./kick-miner_linux_x64.deb
```

Fedora, openSUSE:

```bash
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.rpm
sudo dnf install ./kick-miner_linux_x64.rpm
# openSUSE: sudo zypper install ./kick-miner_linux_x64.rpm
```

AppImage:

```bash
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/latest/download/kick-miner_linux_x64.AppImage
chmod +x kick-miner_linux_x64.AppImage
./kick-miner_linux_x64.AppImage
```

The same commands update an existing install: the file names do not change.

The desktop app needs WebKitGTK 4.1 and glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora or
later. Red Hat Enterprise Linux, Rocky Linux and AlmaLinux 9 do not have them: there, run
the server file ([Linux server](#linux-server)) or [Docker](docker.md), and open the
dashboard in a browser.

The macOS build is not notarized. The first time, open the app: macOS blocks it. Then go
to **System Settings › Privacy & Security** and click **Open Anyway**.

Updates are signed. The app checks for a new version when it starts, then every hour
(you can change how often in **App settings › Update › About**). It never installs one by itself: you
install it in one click, from the message that appears or from **App settings › Update › About**.

Data lives in the user data folder:

- Linux: `~/.local/share/kick-miner`
- Windows: `%APPDATA%\kick-miner`
- macOS: `~/Library/Application Support/kick-miner`

## Going back to an older version

The first time a version that stores your data another way (the first one with named betting
strategies) opens the data folder, it first keeps a copy of it, the database and the key files, in
`backups/<old version>-<date>` inside it, and its log says where. To go back: close the app, delete
`miner.db-wal` and `miner.db-shm` from the data folder if they are there, copy the files of
`backups/<old version>-<date>` over the ones in the data folder, then start the older version again.
What you did under the new version is not in the copy. It holds that version's data unencrypted, so
it is deleted on its own 30 days later.

## <a name="linux-server"></a>Linux server

On a Linux server without Docker, the release also has the server as a single file, with
the dashboard inside: `kick-miner-server_linux_x64` or
`kick-miner-server_linux_arm64`. It is the program the Docker image runs,
statically linked: nothing else to install, besides the system's CA certificates it reads
for HTTPS (the Docker image copies them in for the same reason). It takes the same variables.

```bash
# ARM64: kick-miner-server_linux_arm64
sudo install -m 755 kick-miner-server_linux_x64 /usr/local/bin/kick-miner
sudo install -m 600 /dev/null /etc/kick-miner.env
```

`/etc/kick-miner.env`, which only root can read, holds the server's
[variables](docker.md#variables), one `NAME=value` a line. It can stay empty.

Then the service, in `/etc/systemd/system/kick-miner.service`:

```ini
[Unit]
Description=Kick Miner
Wants=network-online.target
After=network-online.target

[Service]
ExecStart=/usr/local/bin/kick-miner
EnvironmentFile=/etc/kick-miner.env
Environment=DATA_DIR=/var/lib/kick-miner
DynamicUser=yes
StateDirectory=kick-miner
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now kick-miner
```

systemd creates `/var/lib/kick-miner` for the data and runs the server under its own
user, never as root. Open `http://<the server's address>:8080` at once: the first person
who opens it [chooses the password](docker.md#the-password). Forgotten:
`sudo touch /var/lib/kick-miner/choose-password`, `sudo systemctl restart kick-miner`, then choose a
[new one](docker.md#choose-again) at once. The logs are in
`journalctl -u kick-miner`.

This file does not update itself. When the dashboard shows a new version, it gives the
commands for this server: they download the file of that version, replace the
old one and restart:

```bash
# ARM64: kick-miner-server_linux_arm64; <version>: the one the dashboard shows
curl -LO https://github.com/SunkwiBOT/kick-miner/releases/download/v<version>/kick-miner-server_linux_x64
sudo install -m 755 kick-miner-server_linux_x64 /usr/local/bin/kick-miner
sudo systemctl restart kick-miner
```
