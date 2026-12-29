#!/usr/bin/env bash
# Builds both programs and packs them in target/package: DEB, RPM, Arch package and tar.gz.
# Needs podman and the image localhost/foxcenter-build (tools/images/build.sh) for the window.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD target=x86_64-unknown-linux-musl id=io.github.can5.foxcenter
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
url=https://github.com/Can-5/foxcenter
declare -A summary=(
  [foxcenter]="App store for Linux that shows, asks and can undo"
  [foxcenter-gui]="FoxCenter in a window (GTK 4)"
)
declare -A text=(
  [foxcenter]="FoxCenter lists curated programs, filters them by primary language and
 installs them with apt, dnf, pacman, flatpak, cargo, npm or pipx. It shows
 every command first, asks before running it, and can undo what it did."
  [foxcenter-gui]="The window of FoxCenter, with categories, search, language filter,
 modules and themes. Administrator rights are asked for by the system."
)

# Panic messages hold source paths. Without this the packages would tell the builder's user name.
separator=$'\x1f'
flags="--remap-path-prefix=$HOME=/home${separator}--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo${separator}--remap-path-prefix=$root=/foxcenter"
CARGO_ENCODED_RUSTFLAGS=$flags cargo build --release --locked --package foxcenter-cli --target "$target" --target-dir target/package-build
tools/gui.sh build

# rpmbuild cannot work in a folder with a space in its name.
top=$(mktemp -d) out=$root/target/package
trap 'rm -rf "$top"' EXIT
rm -rf "$out"
mkdir -p "$out"

# The installed files of each package.
tree=$top/foxcenter
install -Dm755 "target/package-build/$target/release/foxcenter" "$tree/usr/bin/foxcenter"
install -Dm644 assets/foxcenter-terminal.desktop -t "$tree/usr/share/applications"
install -Dm644 "assets/$id.svg" "$tree/usr/share/icons/hicolor/scalable/apps/foxcenter-terminal.svg"
tree=$top/foxcenter-gui
install -Dm755 target/gui/release/foxcenter-gui "$tree/usr/bin/foxcenter-gui"
install -Dm644 "assets/$id.desktop" -t "$tree/usr/share/applications"
install -Dm644 "assets/$id.metainfo.xml" -t "$tree/usr/share/metainfo"
install -Dm644 "assets/$id.svg" -t "$tree/usr/share/icons/hicolor/scalable/apps"
if grep -raqF -- "$HOME" "$top"; then
  echo "a program still holds the path $HOME" >&2
  exit 1
fi

pack_deb() { # name, relations
  local deb=$top/deb-$1
  cp -R "$top/$1" "$deb"
  mkdir -p "$deb/DEBIAN" "$deb/usr/share/doc/$1"
  cat > "$deb/usr/share/doc/$1/copyright" <<COPYRIGHT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: FoxCenter
Source: $url

Files: *
Copyright: 2026 Can-5
License: GPL-3.0-or-later
 The full text is in /usr/share/common-licenses/GPL-3.
COPYRIGHT
  cat > "$deb/DEBIAN/control" <<CONTROL
Package: $1
Version: $version
Architecture: amd64
Maintainer: Can-5 <Can-5@users.noreply.github.com>
Installed-Size: $(du -sk "$top/$1" | cut -f1)
$2
Section: admin
Priority: optional
Homepage: $url
Description: ${summary[$1]}
 ${text[$1]}
CONTROL
  chmod -R u=rwX,go=rX "$deb"
  dpkg-deb --root-owner-group -Zxz --build "$deb" "$out/$1_${version}_amd64.deb"
}
pack_deb foxcenter "Recommends: sudo, git, curl"
pack_deb foxcenter-gui "Depends: libgtk-4-1 (>= 4.14), libadwaita-1-0 (>= 1.5), adwaita-icon-theme, pkexec | policykit-1
Recommends: git, curl"

pack_rpm() { # name, relations
  cat > "$top/$1.spec" <<SPEC
Name: $1
Version: $version
Release: 1
Summary: ${summary[$1]}
License: GPL-3.0-or-later
URL: $url
$2
AutoReqProv: no
%define _build_id_links none
%define source_date_epoch_from_changelog 0
%define debug_package %{nil}
%define __os_install_post %{nil}
%description
${text[$1]//$'\n' /$'\n'}
%install
cp -R $top/$1/. %{buildroot}/
install -Dm644 "$top/LICENSE" %{buildroot}/usr/share/licenses/$1/LICENSE
%files
%license /usr/share/licenses/$1
$(cd "$top/$1" && find . -type f -printf '/%P\n' | sort)
SPEC
  rpmbuild -bb --quiet --define "_topdir $top/rpm" --define "_rpmdir $out" \
    --define "_rpmfilename %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm" --define "_buildhost localhost" "$top/$1.spec"
}
cp LICENSE "$top/LICENSE"
pack_rpm foxcenter "Recommends: sudo, git, curl"
pack_rpm foxcenter-gui "Requires: gtk4 >= 4.14, libadwaita >= 1.5, adwaita-icon-theme, polkit
Recommends: git, curl"

# An Arch package is an archive with a .PKGINFO in front.
pack_arch() { # name, relations
  local pkg=$top/arch-$1
  cp -R "$top/$1" "$pkg"
  install -Dm644 LICENSE "$pkg/usr/share/licenses/$1/LICENSE"
  chmod -R u=rwX,go=rX "$pkg"
  cat > "$pkg/.PKGINFO" <<INFO
pkgname = $1
pkgbase = foxcenter
pkgver = $version-1
pkgdesc = ${summary[$1]}
url = $url
builddate = $(date +%s)
packager = Can-5 <Can-5@users.noreply.github.com>
size = $(du -sb "$top/$1" | cut -f1)
arch = x86_64
license = GPL-3.0-or-later
$2
INFO
  tar --owner=0 --group=0 --numeric-owner -C "$pkg" --zstd -cf "$out/$1-$version-1-x86_64.pkg.tar.zst" .PKGINFO usr
}
pack_arch foxcenter "optdepend = sudo: administrator rights
optdepend = git: dotfiles
optdepend = curl: catalog updates"
pack_arch foxcenter-gui "depend = gtk4
depend = libadwaita
depend = adwaita-icon-theme
depend = polkit
optdepend = git: dotfiles
optdepend = curl: catalog updates"

mkdir "$top/foxcenter-$version"
cp "$top/foxcenter/usr/bin/foxcenter" LICENSE README.md "$top/foxcenter-$version/"
tar --owner=0 --group=0 --numeric-owner -C "$top" -czf "$out/foxcenter-$version-linux-x86_64.tar.gz" "foxcenter-$version"
ls -l "$out"
