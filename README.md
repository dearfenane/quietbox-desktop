# quietbox-desktop

English · [Türkçe](README.tr.md) · [Русский](README.ru.md)

The Linux and Windows desktop app for quietbox, which gets past DPI-based site blocking. It
tests which method works on your connection, then a background service applies it
to outgoing HTTP/HTTPS, QUIC and Discord voice connections and sends DNS through the server you picked.

The UI is in Turkish, English and Russian. It follows the system language, with English for any other.

## What goes where

- `crates/ui-slint`: the app (`quietbox`), written with Slint.
- `crates/quietboxd`: the background service binary (`quietboxd`), delegating to the active OS backend.
- `crates/platform-linux`: Linux firewall rules (nftables/iptables), NFQUEUE loop and init service installation.
- `crates/platform-windows`: Windows WinDivert capture/injection, transparent DNS relay (UDP and TCP port 53), UAC helper and Windows Service (SCM).
- [quietbox-core](https://github.com/quietbox-dpi/quietbox-core): the DPI engine,
  DNS, blockcheck and the config file format.
- [quietbox-common](https://github.com/quietbox-dpi/quietbox-common): the blocked
  sites to test.

## Install

### Linux

```sh
curl -fsSL 'https://quietbox-dpi.github.io/install/linux.sh' | bash
```

Or take a package from [Releases](https://github.com/quietbox-dpi/quietbox-desktop/releases): `.deb` (Debian, Ubuntu), `.rpm` (Fedora, openSUSE), `.pkg.tar.zst` (Arch), `.apk` (Alpine) or `.flatpak`. Removing one of them also removes the background service, except with Flatpak: remove the service in the app's settings first. The Flatpak runs outside the sandbox, as the app changes the firewall.

To uninstall what the script installed:

```sh
curl -fsSL 'https://quietbox-dpi.github.io/install/linux.sh' | bash -s -- --uninstall
```

This also works on read-only systems such as SteamOS, Fedora Silverblue/Bazzite and openSUSE Aeon; nothing has to be unlocked. On a Steam Deck, use the desktop mode and set a password with `passwd` first, as Setup asks for it. There the service lives in `/opt/quietbox`.

### NixOS

Add the flake `github:quietbox-dpi/quietbox-desktop` to your inputs, then to your configuration:

```nix
imports = [ quietbox.nixosModules.default ];
services.quietbox = { enable = true; user = "your-name"; };
```

After `nixos-rebuild switch`, start `quietbox` and run Setup.

Without the app, leave out `user` and write the contents of `config.toml` in `services.quietbox.settings` instead.

### Windows

Download the latest archive from [Releases](https://github.com/quietbox-dpi/quietbox-desktop/releases), extract it, and run `quietbox.exe`.

## Build and run

### Linux

Needs pkg-config and the fontconfig headers (`libfontconfig-dev` on Debian/Ubuntu).

    cargo build
    target/debug/quietbox

### Windows

Needs the MSVC Rust toolchain. Place official WinDivert 2.2 binaries (`WinDivert.dll` and `WinDivert64.sys`) next to `quietboxd.exe` before running Setup:

    cargo build
    powershell -ExecutionPolicy Bypass -File scripts/fetch-windivert.ps1 -Profile debug
    target\debug\quietbox.exe

Build the whole workspace. The app starts `quietboxd` from its own folder, so
building only `ui-slint` breaks Setup.

    cargo test
    cargo clippy --all-targets -- -D warnings

To get the newest engine and sites (CI and releases do it themselves):

    cargo update core-engine quietbox-common

## Notes

- **Linux**:
  - Setup and removing the service ask for the administrator password through `pkexec`. The app itself runs as a normal user.
  - Needs nftables or iptables, and systemd, OpenRC, runit, s6 or dinit.
  - Setup copies `quietboxd` to `/usr/local/bin`, or to `/opt/quietbox` if that is read-only. Only packages run it from `/usr/bin`. A rebuild doesn't update that copy; run Setup again.
  - The service follows `~/.config/quietbox/config.toml` live. When testing, set `XDG_CONFIG_HOME` to a temporary folder or you change your real connection.
- **Windows**:
  - Setup and removing the service request administrator elevation once via UAC. The app itself runs as a normal user.
  - Setup copies `quietboxd.exe`, `WinDivert.dll` and `WinDivert64.sys` to `%ProgramFiles%\quietbox\service\` and registers the `quietbox` Windows Service.
  - The service follows `%APPDATA%\quietbox\config.toml` live and intercepts DNS on port 53 (UDP and TCP) transparently without changing network adapter DNS settings.
- The code is not formatted with rustfmt. Don't run `cargo fmt` on it.
