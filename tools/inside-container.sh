#!/usr/bin/env bash
# Runs as root inside a throwaway container; see container-test.sh. FoxCenter itself runs as a normal user.
set -euo pipefail
# shellcheck source=/dev/null
. /etc/os-release
ok() { echo "ok  $1"; }
die() { echo "FAILED: $1" >&2; exit 1; }
fox() { runuser -u deneme -- env HOME=/home/deneme NO_COLOR=1 PATH="/home/deneme/.cargo/bin:$PATH" foxcenter "$@"; }
# expect CODE TEXT ANSWERS ARGS...: runs FoxCenter and looks at its exit code and text
expect() {
  local code=$1 text=$2 answers=$3 got=0 seen
  shift 3
  seen=$(printf '%b' "$answers" | fox "$@" 2>&1) || got=$?
  echo "\$ foxcenter $*"
  echo "$seen"
  [[ $got == "$code" ]] || die "exit code $got instead of $code: $*"
  [[ $seen == *"$text"* ]] || die "text missing: $text"
  ok "$*"
}
state=/home/deneme/.local/state/foxcenter/kurulumlar.json

if [[ $ID == fedora ]]; then
  dnf install -y -q cargo gcc util-linux > /dev/null
  dnf install -y -q /paket/*.rpm > /dev/null
  packages() { rpm -qa | sort; }
else
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  apt-get install -y -qq sudo cargo > /dev/null
  apt-get install -y -qq /paket/*.deb > /dev/null
  packages() { dpkg-query --show --showformat='${Package} ${Version} ${Status}\n' | grep ' installed$'; }
fi
useradd -m deneme
ok "package installed"
expect 0 "Katalog geçerli: 30 öğe" "" doğrula
expect 0 "birincil dil: Rust" "" mağaza --dil rust

if [[ $ID == fedora ]]; then
  expect 1 "Desteklenenler: debian, ubuntu" "" kur jq
else
  echo 'deneme ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/deneme
  packages > /before
  expect 0 "hiçbir şey değiştirilmedi" "" kur ripgrep --dry-run
  expect 3 "hiçbir şey yapılmadı" "e\nh\n" kur ripgrep
  packages | cmp - /before || die "dry run or refusal changed packages"
  [[ ! -e $state ]] || die "dry run wrote a record"
  ok "nothing changed so far"
  expect 0 "ripgrep kuruldu" "e\ne\n" kur ripgrep
  rg --version > /dev/null && ok "rg runs"
  expect 1 "zaten kurulu" "e\ne\n" kur ripgrep
  expect 0 "hiçbir şey değiştirilmedi" "" geri-al ripgrep --dry-run
  rg --version > /dev/null && ok "rg survives the dry run"
  expect 0 "ripgrep kaldırıldı" "e\ne\n" geri-al ripgrep
  packages | cmp - /before && ok "packages are as before"
  # Installed by somebody else: hands off
  apt-get install -y -qq jq > /dev/null
  expect 1 "FoxCenter'dan önce" "e\ne\n" kur jq
  expect 1 "FoxCenter ile kurulmamış" "e\ne\n" geri-al jq
  # Every apt package of the catalog that this release has must be installable
  for id in $(fox mağaza | sed -n 's/^\([a-z][a-z0-9-]*\)  .*/\1/p'); do
    [[ $id == jq ]] && continue
    if seen=$(fox kur "$id" --kaynak apt --dry-run 2>&1); then echo "  apt: $id"
    elif [[ $seen == *"paket listesinde yok"* || $seen == *"bu yöntem yok"* ]]; then echo "  apt yok: $id"
    else die "$id: $seen"; fi
  done
  ok "every apt entry answers"
  if foxcenter kur fzf < /dev/null > /root.txt 2>&1; then die "root may install"; fi
  grep -q "root olarak kurulum yapmaz" /root.txt && ok "root is refused"
fi

# sd is small and builds with old compilers
if [[ $ID == fedora || $VERSION_ID == 13 || $VERSION_ID == 26.04 ]]; then
  expect 0 "sd kuruldu" "e\n" kur sd --kaynak cargo
  /home/deneme/.cargo/bin/sd --version && ok "sd runs"
  expect 0 "sd kaldırıldı" "e\n" geri-al sd
  [[ ! -e /home/deneme/.cargo/bin/sd ]] && ok "sd is gone"
fi
if [[ $VERSION_ID == 13 ]]; then
  # Its compiler is too old for this version
  expect 1 "ripgrep kurulamadı" "e\n" kur ripgrep --kaynak cargo
fi
