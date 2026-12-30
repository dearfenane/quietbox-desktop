# quietbox-desktop

[English](README.md) · Türkçe · [Русский](README.ru.md)

DPI tabanlı site engellerini aşan quietbox'ın Linux ve Windows masaüstü uygulaması. Bağlantınızda
hangi yöntemin işe yaradığını test eder; ardından bir arka plan servisi bunu giden HTTP/HTTPS, QUIC ve
Discord ses bağlantılarına uygular ve DNS'i seçtiğiniz sunucu üzerinden gönderir.

Arayüz Türkçe, İngilizce ve Rusçadır. Sistem dilini izler, başka dillerde İngilizce gösterir.

## Ne nerede

- `crates/ui-slint`: Slint ile yazılmış uygulama (`quietbox`).
- `crates/quietboxd`: işi etkin işletim sistemi altyapısına devreden arka plan servisi (`quietboxd`).
- `crates/platform-linux`: Linux güvenlik duvarı kuralları (nftables/iptables), NFQUEUE döngüsü ve init servisinin kurulumu.
- `crates/platform-windows`: Windows'ta WinDivert ile yakalama/gönderme, saydam DNS aktarıcısı (UDP ve TCP port 53), UAC yardımcısı ve Windows Servisi (SCM).
- [quietbox-core](https://github.com/quietbox-dpi/quietbox-core): DPI motoru,
  DNS, blockcheck ve yapılandırma dosyasının biçimi.
- [quietbox-common](https://github.com/quietbox-dpi/quietbox-common): test edilecek
  engelli siteler.

## Kurulum

### Linux

```sh
curl -fsSL 'https://quietbox-dpi.github.io/install/linux.sh' | bash
```

Ya da [Releases](https://github.com/quietbox-dpi/quietbox-desktop/releases) sayfasından bir paket alın: `.deb` (Debian, Ubuntu), `.rpm` (Fedora, openSUSE), `.pkg.tar.zst` (Arch), `.apk` (Alpine) veya `.flatpak`. Bunlardan birini kaldırmak arka plan servisini de kaldırır; Flatpak hariç: önce uygulamanın ayarlarından servisi kaldırın. Uygulama güvenlik duvarını değiştirdiği için Flatpak korumalı alanın dışında çalışır.

Betiğin kurduklarını kaldırmak için:

```sh
curl -fsSL 'https://quietbox-dpi.github.io/install/linux.sh' | bash -s -- --uninstall
```

SteamOS, Fedora Silverblue/Bazzite ve openSUSE Aeon gibi salt okunur sistemlerde de çalışır; hiçbir şeyin kilidini açmak gerekmez. Steam Deck'te masaüstü modunu kullanın ve Kurulum parola istediği için önce `passwd` ile bir parola belirleyin. Orada servis `/opt/quietbox` içinde bulunur.

### NixOS

`github:quietbox-dpi/quietbox-desktop` flake'ini girdilerinize, sonra yapılandırmanıza şunu ekleyin:

```nix
imports = [ quietbox.nixosModules.default ];
services.quietbox = { enable = true; user = "your-name"; };
```

`nixos-rebuild switch` sonrasında `quietbox`'ı başlatıp Kurulum'u çalıştırın.

Uygulama olmadan kullanmak için `user`'ı yazmayın ve `config.toml` içeriğini `services.quietbox.settings` içine yazın.

### Windows

[Releases](https://github.com/quietbox-dpi/quietbox-desktop/releases) sayfasından en son arşivi indirin, çıkarın ve `quietbox.exe`'yi çalıştırın.

## Derleme ve çalıştırma

### Linux

pkg-config ve fontconfig başlık dosyaları gerekir (Debian/Ubuntu'da `libfontconfig-dev`).

    cargo build
    target/debug/quietbox

### Windows

MSVC Rust araç zinciri gerekir. Kurulum'u çalıştırmadan önce resmî WinDivert 2.2 dosyalarını (`WinDivert.dll` ve `WinDivert64.sys`) `quietboxd.exe`'nin yanına koyun:

    cargo build
    powershell -ExecutionPolicy Bypass -File scripts/fetch-windivert.ps1 -Profile debug
    target\debug\quietbox.exe

Çalışma alanının tamamını derleyin. Uygulama `quietboxd`'yi kendi klasöründen başlatır;
yalnızca `ui-slint`'i derlemek Kurulum'u bozar.

    cargo test
    cargo clippy --all-targets -- -D warnings

En yeni motoru ve siteleri almak için (CI ve sürümler bunu kendileri yapar):

    cargo update core-engine quietbox-common

## Notlar

- **Linux**:
  - Kurulum ve servisi kaldırma, `pkexec` ile yönetici parolasını ister. Uygulamanın kendisi normal kullanıcı olarak çalışır.
  - nftables veya iptables ile systemd, OpenRC, runit, s6 veya dinit gerekir.
  - Kurulum `quietboxd`'yi `/usr/local/bin` içine, orası salt okunursa `/opt/quietbox` içine kopyalar. Yalnızca paketler onu `/usr/bin` içinden çalıştırır. Yeniden derlemek bu kopyayı güncellemez; Kurulum'u tekrar çalıştırın.
  - Servis `~/.config/quietbox/config.toml` dosyasını canlı izler. Test ederken `XDG_CONFIG_HOME`'u geçici bir klasöre ayarlayın, yoksa gerçek bağlantınızı değiştirirsiniz.
- **Windows**:
  - Kurulum ve servisi kaldırma, UAC ile bir kez yönetici izni ister. Uygulamanın kendisi normal kullanıcı olarak çalışır.
  - Kurulum `quietboxd.exe`, `WinDivert.dll` ve `WinDivert64.sys` dosyalarını `%ProgramFiles%\quietbox\service\` içine kopyalar ve `quietbox` Windows Servisi'ni kaydeder.
  - Servis `%APPDATA%\quietbox\config.toml` dosyasını canlı izler ve ağ bağdaştırıcısının DNS ayarlarını değiştirmeden port 53'teki DNS'i (UDP ve TCP) saydam biçimde yakalar.
- Kod rustfmt ile biçimlendirilmemiştir. Üzerinde `cargo fmt` çalıştırmayın.
