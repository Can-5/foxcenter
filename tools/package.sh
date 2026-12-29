#!/usr/bin/env bash
# Builds one static program and packs it as DEB, RPM and tar.gz in target/package: tools/package.sh
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD target=x86_64-unknown-linux-musl id=io.github.can5.foxcenter
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
summary="Modular app store for Linux with a language filter"

# Panic messages hold source paths. Without this the packages would tell the builder's user name.
separator=$'\x1f'
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home${separator}--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo${separator}--remap-path-prefix=$root=/foxcenter"
export CARGO_ENCODED_RUSTFLAGS
cargo build --release --locked --package foxcenter-cli --target "$target" --target-dir target/package-build
program=$root/target/package-build/$target/release/foxcenter
if grep -qaF -- "$HOME" "$program"; then
  echo "the program still holds the path $HOME" >&2
  exit 1
fi

# rpmbuild cannot work in a folder with a space in its name.
top=$(mktemp -d) out=$root/target/package
trap 'rm -rf "$top"' EXIT
rm -rf "$out"
mkdir -p "$out"

# The files both packages share.
tree=$top/tree
install -Dm755 "$program" "$tree/usr/bin/foxcenter"
install -Dm644 "assets/$id.desktop" "$tree/usr/share/applications/$id.desktop"
install -Dm644 "assets/$id.svg" "$tree/usr/share/icons/hicolor/scalable/apps/$id.svg"

deb=$top/deb
cp -R "$tree" "$deb"
mkdir -p "$deb/DEBIAN" "$deb/usr/share/doc/foxcenter"
cat > "$deb/usr/share/doc/foxcenter/copyright" <<COPYRIGHT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: FoxCenter
Source: https://github.com/Can-5/foxcenter

Files: *
Copyright: 2026 Can-5
License: GPL-3.0-or-later
 The full text is in /usr/share/common-licenses/GPL-3.
COPYRIGHT
cat > "$deb/DEBIAN/control" <<CONTROL
Package: foxcenter
Version: $version
Architecture: amd64
Maintainer: Can-5 <Can-5@users.noreply.github.com>
Installed-Size: $(du -sk "$tree" | cut -f1)
Recommends: sudo
Section: admin
Priority: optional
Homepage: https://github.com/Can-5/foxcenter
Description: $summary
 FoxCenter lists curated developer tools, filters them by primary language
 and installs them with apt or cargo. It shows every command first, asks
 before running it, and can undo what it installed.
CONTROL
chmod -R u=rwX,go=rX "$deb"
dpkg-deb --root-owner-group -Zxz --build "$deb" "$out/foxcenter_${version}_amd64.deb"

cp LICENSE "$top/LICENSE"
cat > "$top/foxcenter.spec" <<SPEC
Name: foxcenter
Version: $version
Release: 1
Summary: $summary
License: GPL-3.0-or-later
URL: https://github.com/Can-5/foxcenter
Recommends: cargo
%define _build_id_links none
%define source_date_epoch_from_changelog 0
%define debug_package %{nil}
%define __os_install_post %{nil}
%description
FoxCenter lists curated developer tools, filters them by primary language
and installs them. It shows every command first, asks before running it,
and can undo what it installed. On Fedora only the cargo method works.
%install
cp -R $tree/. %{buildroot}/
install -Dm644 $top/LICENSE %{buildroot}/usr/share/licenses/foxcenter/LICENSE
%files
/usr/bin/foxcenter
/usr/share/applications/$id.desktop
/usr/share/icons/hicolor/scalable/apps/$id.svg
%license /usr/share/licenses/foxcenter
SPEC
rpmbuild -bb --quiet --define "_topdir $top/rpm" --define "_rpmdir $out" \
  --define "_rpmfilename %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm" --define "_buildhost localhost" "$top/foxcenter.spec"

mkdir "$top/foxcenter-$version"
cp "$program" LICENSE README.md "$top/foxcenter-$version/"
tar --owner=0 --group=0 --numeric-owner -C "$top" -czf "$out/foxcenter-$version-linux-x86_64.tar.gz" "foxcenter-$version"
(cd "$out" && sha256sum -- *.deb *.rpm *.tar.gz > SHA256SUMS)
ls -l "$out"
