#!/bin/sh
# Installs Akari Tune for the current system: binary, udev rule, desktop entry and icon.
# Run from the extracted release folder: sudo ./install.sh
set -eu
cd "$(dirname "$0")"

install -Dm755 akari-tune /usr/local/bin/akari-tune
install -Dm644 70-akari-tune.rules /etc/udev/rules.d/70-akari-tune.rules
install -Dm644 akari-tune.desktop /usr/local/share/applications/akari-tune.desktop
install -Dm644 akari-tune.png /usr/local/share/pixmaps/akari-tune.png

udevadm control --reload
udevadm trigger --subsystem-match=hidraw
echo "Akari Tune installed. Replug the mouse if it is not detected."
