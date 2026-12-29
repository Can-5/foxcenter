#!/usr/bin/env bash
# Packs both programs as one Flatpak file and tries it, all inside a container: tools/flatpak.sh
# Needs target/package-build and target/gui from tools/package.sh, and localhost/foxcenter-fedora45.
# The GNOME runtime (about 435 MB) is downloaded once into target/flatpak.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p target/flatpak target/package
cat > target/flatpak/inside.sh <<'INSIDE'
set -euo pipefail
id=io.github.can5.foxcenter runtime=51 version=$1
export HOME=/home/deneme FLATPAK_USER_DIR=/store/installation
cd /store
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak info --user "org.gnome.Platform//$runtime" > /dev/null 2>&1 ||
  flatpak install --user --noninteractive flathub "org.gnome.Platform//$runtime" > /dev/null
rm -rf build repo
flatpak build-init build "$id" org.gnome.Platform org.gnome.Platform "$runtime"
install -Dm755 /src/target/gui/release/foxcenter-gui -t build/files/bin
install -Dm755 /src/target/package-build/x86_64-unknown-linux-musl/release/foxcenter -t build/files/bin
install -Dm644 "/src/assets/$id.desktop" -t build/files/share/applications
install -Dm644 "/src/assets/$id.metainfo.xml" -t build/files/share/metainfo
install -Dm644 "/src/assets/$id.svg" -t build/files/share/icons/hicolor/scalable/apps
# org.freedesktop.Flatpak lets it start the package managers of the system: that is its job, and it means
# that the sandbox does not hold it. The README says so.
flatpak build-finish build --command=foxcenter-gui --socket=wayland --socket=fallback-x11 --share=ipc \
  --device=dri --talk-name=org.freedesktop.Flatpak --filesystem=host-os:ro --filesystem=host-etc:ro \
  --filesystem=home > /dev/null
flatpak build-export repo build stable > /dev/null
flatpak build-bundle repo "foxcenter-gui-$version-x86_64.flatpak" "$id" stable \
  --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo

flatpak install --user --noninteractive --reinstall "./foxcenter-gui-$version-x86_64.flatpak" > /dev/null
echo "== inside the sandbox"
fox() { dbus-run-session -- flatpak run --user --command=foxcenter "$id" "$@" 2> errors; }
fox --version
fox doğrula
# The plan comes from the system's own dnf, not from the sandbox.
fox kur jq --dry-run | tee plan
grep -q 'sudo dnf install' plan
grep -q 'Etki:.*jq' plan
fox modul gizlilik --dry-run | grep -q Fedora
printf 'e\ne\n' | fox kur jq | tail -3
/usr/bin/jq --version
grep -q jq "$HOME/.local/state/foxcenter/kurulumlar.json" && echo "ok  the record is in the shared folder"
got=0
timeout 10 dbus-run-session -- xvfb-run -a flatpak run --user "$id" --dry-run > window 2>&1 || got=$?
cat window
[[ $got == 124 ]] && echo "ok  the window stays open"
INSIDE
podman run --rm --user deneme --userns=keep-id:uid=1000,gid=1000 \
  --security-opt label=disable --security-opt unmask=ALL --security-opt seccomp=unconfined --device /dev/fuse \
  -v "$PWD:/src:ro" -v "$PWD/target/flatpak:/store" localhost/foxcenter-fedora45 bash /store/inside.sh "$version"
mv "target/flatpak/foxcenter-gui-$version-x86_64.flatpak" target/package/
ls -l target/package/*.flatpak
