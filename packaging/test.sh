#!/bin/sh
# Installs the package in /dist that fits this distribution, starts the app, and removes the package.
# Runs in a throwaway container only: it replaces systemctl.
set -eux
if command -v apt-get; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -yq --no-install-recommends /dist/*.deb
    apt-get install -yq --no-install-recommends xvfb xauth
    remove="apt-get remove -yq quietbox"
elif command -v dnf; then
    dnf install -yq /dist/*.rpm xorg-x11-server-Xvfb
    remove="dnf remove -yq quietbox"
elif command -v zypper; then
    zypper -n install --allow-unsigned-rpm /dist/*.rpm xvfb-run dejavu-fonts # no Mesa-dri: this also tests the app without OpenGL
    remove="zypper -n remove quietbox"
elif command -v pacman; then
    pacman -Syu --noconfirm xorg-server-xvfb
    pacman -U --noconfirm /dist/*.pkg.tar.zst
    remove="pacman -R --noconfirm quietbox"
else
    apk add --allow-untrusted /dist/*.apk
    apk add xvfb-run
    remove="apk del quietbox"
fi
command -v pkexec
command -v nft

code=0
# openSUSE's default is a screen with 256 colors
timeout 8 xvfb-run -a -s "-screen 0 1280x1024x24" quietbox || code=$?
[ $code = 124 ] || [ $code = 143 ] # still open when the time was up

mkdir -p /run/systemd/system
printf '#!/bin/sh\n' > /usr/bin/systemctl
chmod +x /usr/bin/systemctl
echo install | quietboxd setup --config /root/config.toml
grep 'ExecStart=/usr/bin/quietboxd run' /etc/systemd/system/quietbox.service
$remove
[ ! -e /etc/systemd/system/quietbox.service ]
[ ! -e /usr/bin/quietboxd ]
