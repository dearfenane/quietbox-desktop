# quietbox-desktop

[English](README.md) · [Türkçe](README.tr.md) · Русский

Настольное приложение quietbox для Linux и Windows, которое обходит блокировки сайтов на основе DPI.
Оно проверяет, какой способ работает на вашем подключении, а затем фоновая служба применяет его к исходящим
соединениям HTTP/HTTPS, QUIC и голосовой связи Discord и отправляет DNS через выбранный вами сервер.

Интерфейс на турецком, английском и русском. Он следует языку системы, для остальных языков — английский.

## Что где находится

- `crates/ui-slint`: приложение (`quietbox`), написанное на Slint.
- `crates/quietboxd`: фоновая служба (`quietboxd`), передающая работу коду для текущей ОС.
- `crates/platform-linux`: правила межсетевого экрана Linux (nftables/iptables), цикл NFQUEUE и установка службы инициализации.
- `crates/platform-windows`: перехват и отправка пакетов через WinDivert, прозрачный ретранслятор DNS (UDP и TCP, порт 53), помощник UAC и служба Windows (SCM).
- [quietbox-core](https://github.com/quietbox-dpi/quietbox-core): движок DPI,
  DNS, blockcheck и формат файла конфигурации.
- [quietbox-common](https://github.com/quietbox-dpi/quietbox-common): заблокированные
  сайты для проверки.

## Установка

### Linux

```sh
curl -fsSL 'https://quietbox-dpi.github.io/install/linux.sh' | bash
```

Или возьмите пакет на странице [Releases](https://github.com/quietbox-dpi/quietbox-desktop/releases): `.deb` (Debian, Ubuntu), `.rpm` (Fedora, openSUSE), `.pkg.tar.zst` (Arch), `.apk` (Alpine) или `.flatpak`. Удаление пакета удаляет и фоновую службу, кроме Flatpak: сначала удалите службу в настройках приложения. Flatpak работает вне песочницы, так как приложение меняет межсетевой экран.

Чтобы удалить то, что установил скрипт:

```sh
curl -fsSL 'https://quietbox-dpi.github.io/install/linux.sh' | bash -s -- --uninstall
```

Это работает и на системах только для чтения, таких как SteamOS, Fedora Silverblue/Bazzite и openSUSE Aeon; ничего разблокировать не нужно. На Steam Deck используйте режим рабочего стола и сначала задайте пароль командой `passwd`: его запросит настройка. Там служба находится в `/opt/quietbox`.

### NixOS

Добавьте flake `github:quietbox-dpi/quietbox-desktop` во входы, затем в конфигурацию:

```nix
imports = [ quietbox.nixosModules.default ];
services.quietbox = { enable = true; user = "your-name"; };
```

После `nixos-rebuild switch` запустите `quietbox` и выполните настройку.

Чтобы обойтись без приложения, не указывайте `user` и запишите содержимое `config.toml` в `services.quietbox.settings`.

### Windows

Скачайте последний архив на странице [Releases](https://github.com/quietbox-dpi/quietbox-desktop/releases), распакуйте его и запустите `quietbox.exe`.

## Сборка и запуск

### Linux

Нужны pkg-config и заголовочные файлы fontconfig (`libfontconfig-dev` в Debian/Ubuntu).

    cargo build
    target/debug/quietbox

### Windows

Нужны инструменты Rust для MSVC. Перед настройкой поместите официальные файлы WinDivert 2.2 (`WinDivert.dll` и `WinDivert64.sys`) рядом с `quietboxd.exe`:

    cargo build
    powershell -ExecutionPolicy Bypass -File scripts/fetch-windivert.ps1 -Profile debug
    target\debug\quietbox.exe

Собирайте всё рабочее пространство. Приложение запускает `quietboxd` из своей папки, поэтому
сборка одного лишь `ui-slint` ломает настройку.

    cargo test
    cargo clippy --all-targets -- -D warnings

Чтобы получить самые новые движок и сайты (CI и выпуски делают это сами):

    cargo update core-engine quietbox-common

## Примечания

- **Linux**:
  - Настройка и удаление службы запрашивают пароль администратора через `pkexec`. Само приложение работает от обычного пользователя.
  - Нужны nftables или iptables, а также systemd, OpenRC, runit, s6 или dinit.
  - Настройка копирует `quietboxd` в `/usr/local/bin` или в `/opt/quietbox`, если первый каталог доступен только для чтения. Из `/usr/bin` его запускают только пакеты. Пересборка не обновляет эту копию; выполните настройку ещё раз.
  - Служба на лету следит за `~/.config/quietbox/config.toml`. При тестировании укажите в `XDG_CONFIG_HOME` временную папку, иначе вы измените своё настоящее подключение.
- **Windows**:
  - Настройка и удаление службы один раз запрашивают права администратора через UAC. Само приложение работает от обычного пользователя.
  - Настройка копирует `quietboxd.exe`, `WinDivert.dll` и `WinDivert64.sys` в `%ProgramFiles%\quietbox\service\` и регистрирует службу Windows `quietbox`.
  - Служба на лету следит за `%APPDATA%\quietbox\config.toml` и прозрачно перехватывает DNS на порту 53 (UDP и TCP), не меняя настройки DNS сетевого адаптера.
- Код не отформатирован с помощью rustfmt. Не запускайте на нём `cargo fmt`.
