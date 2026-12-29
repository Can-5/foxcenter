#!/usr/bin/env bash
# Runs as root inside a throwaway container; see container-test.sh. FoxCenter itself runs as a normal user.
set -euo pipefail
# shellcheck source=/dev/null
. /etc/os-release
release=$ID${VERSION_ID:-}
ok() { echo "ok  $1"; }
die() { echo "FAILED: $1" >&2; exit 1; }
as_user() { runuser -u deneme -- env HOME=/home/deneme NO_COLOR=1 PATH="/home/deneme/.cargo/bin:/home/deneme/.local/bin:$PATH" "$@"; }
# expect CODE TEXT ANSWERS ARGS...: runs FoxCenter and looks at its exit code and text
expect() {
  local code=$1 text=$2 answers=$3 got=0 seen
  shift 3
  seen=$(printf '%b' "$answers" | as_user foxcenter "$@" 2>&1) || got=$?
  echo "\$ foxcenter $*"
  echo "$seen"
  [[ $got == "$code" ]] || die "exit code $got instead of $code: $*"
  [[ $seen == *"$text"* ]] || die "text missing: $text"
  ok "$*"
}
state=/home/deneme/.local/state/foxcenter/kurulumlar.json
window=yes

case $ID in
  fedora)
    own=dnf
    bring() { dnf install -y -q "$@" > /dev/null; }
    files=(/paket/foxcenter-gui-*.rpm /paket/foxcenter-[0-9]*.rpm)
    packages() { rpm -qa | sort; }
    add() { dnf install -y -q "$1" > /dev/null; }
    ;;
  arch)
    own=pacman
    pacman -Sy --noconfirm > /dev/null
    bring() { pacman -U --noconfirm "$@" > /dev/null; }
    files=(/paket/foxcenter-gui-*.pkg.tar.zst /paket/foxcenter-[0-9]*.pkg.tar.zst)
    packages() { pacman -Q; }
    add() { pacman -S --noconfirm "$1" > /dev/null; }
    ;;
  *)
    own=apt
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    bring() { apt-get install -y -qq "$@" > /dev/null; }
    files=(/paket/foxcenter-gui_*.deb /paket/foxcenter_*.deb)
    if [[ $release == debian12 ]]; then window=no; fi # its GTK is older than 4.14
    packages() { dpkg-query --show --showformat='${Package} ${Version} ${Status}\n' | grep ' installed$'; }
    add() { apt-get install -y -qq "$1" > /dev/null; }
    ;;
esac

if [[ $window == yes ]]; then
  bring "${files[0]}"
  if command -v foxcenter > /dev/null; then die "the window's package brought the terminal program"; fi
  got=0
  as_user timeout 8 dbus-run-session -- xvfb-run -a foxcenter-gui --dry-run > /window.txt 2>&1 || got=$?
  cat /window.txt
  [[ $got == 124 ]] || die "the window closed by itself: $got"
  ok "the window opens and stays, installed alone"
fi
bring "${files[1]}"
hash -r
ok "package installed"

expect 0 "Katalog geçerli: 100 öğe" "" doğrula
expect 0 "birincil dil: Rust" "" mağaza --dil rust
before=$(packages)
expect 0 "hiçbir şey değiştirilmedi" "" kur ripgrep --dry-run
expect 0 "hiçbir şey değiştirilmedi" "" modul gizlilik --dry-run
# With apt, rustup is refused here: it would remove the image's cargo package
expect "$([[ $own == apt && $release != debian12 ]] && echo 1 || echo 0)" "hiçbir şey değiştirilmedi" "" modul gelistirici --dry-run
expect 3 "hiçbir şey yapılmadı" "e\nh\n" kur ripgrep
[[ $(packages) == "$before" ]] || die "dry run or refusal changed packages"
[[ ! -e $state ]] || die "dry run wrote a record"
ok "nothing changed so far"

# The distribution's own manager
expect 0 "ripgrep kuruldu" "e\ne\n" kur ripgrep
rg --version > /dev/null && ok "rg runs"
expect 1 "zaten kurulu" "e\ne\n" kur ripgrep
expect 0 "hiçbir şey değiştirilmedi" "" geri-al ripgrep --dry-run
rg --version > /dev/null && ok "rg survives the dry run"
expect 0 "ripgrep kaldırıldı" "e\ne\n" geri-al ripgrep
hash -r
if command -v rg > /dev/null; then die "rg is still there"; fi
[[ $own == apt ]] && { [[ $(packages) == "$before" ]] && ok "packages are as before"; }

# Installed by somebody else: hands off
add jq
expect 1 "FoxCenter'dan önce" "e\ne\n" kur jq
expect 1 "FoxCenter ile yapılmamış" "e\ne\n" geri-al jq

# Every entry for this manager gets a plan or a reason
plan() { # id
  local seen
  if seen=$(foxcenter kur "$1" --kaynak "$own" --dry-run 2>&1); then echo "plan $1"
  elif [[ $seen == *"yok"* || $seen == *"zaten kurulu"* || $seen == *"desteklenmiyor"* || $seen == *"kaldıracaktı"* ]]; then
    echo "none $1: ${seen##*- }"
  else echo "BAD $1: $seen"; fi
}
export -f plan
export own
as_user foxcenter mağaza | sed -n 's/^\([a-z][a-z0-9-]*\)  .*/\1/p' > /ids
as_user xargs -a /ids -P 6 -I{} bash -c 'plan "$1"' _ {} > /plans
grep -v '^plan ' /plans || true
if grep -q '^BAD' /plans; then die "an entry has no answer"; fi
ok "$(grep -c '^plan' /plans) $own entries have a plan"
if foxcenter kur fzf < /dev/null > /root.txt 2>&1; then die "root may install"; fi
grep -q "root olarak kurulum yapmaz" /root.txt && ok "root is refused"

# npm and pipx, in the user's own folder
expect 0 "mcp-memory kuruldu" "e\n" kur mcp-memory
[[ -e /home/deneme/.local/bin/mcp-server-memory ]] || die "no program from npm"
expect 0 "mcp-memory kaldırıldı" "e\n" geri-al mcp-memory
[[ ! -e /home/deneme/.local/bin/mcp-server-memory ]] || die "npm left its program"
expect 0 "mcp-time kuruldu" "e\n" kur mcp-time
[[ -e /home/deneme/.local/bin/mcp-server-time ]] || die "no program from pipx"
expect 0 "mcp-time kaldırıldı" "e\n" geri-al mcp-time

# Dotfiles from a folder
as_user mkdir -p /home/deneme/ayar/.config/fox
as_user sh -c 'echo yeni > ~/ayar/.config/fox/a; echo yeni > ~/ayar/.profile; echo eski > ~/.profile'
expect 0 "2 dosya aktarıldı" "e\n" modul dotfiles --depo /home/deneme/ayar
grep -q yeni /home/deneme/.profile || die "dotfile not copied"
expect 0 "dotfiles geri alındı" "e\n" geri-al dotfiles
grep -q eski /home/deneme/.profile && [[ ! -e /home/deneme/.config/fox/a ]] && ok "old files are back"

if [[ $ID == fedora ]]; then
  number=$(as_user foxcenter modul gizlilik < /dev/null | sed -n 's/^ *\([0-9]\)  dnf sayımını kapat/\1/p' || true)
  expect 0 "telemetri-dnf yapıldı" "$number\ne\ne\n" modul gizlilik
  [[ $(dnf --dump-repo-config=fedora 2> /dev/null | grep '^countme') == *0* ]] && ok "countme is off"
  expect 0 "telemetri-dnf geri alındı" "e\ne\n" geri-al telemetri-dnf
fi

# sd is small; older distributions have too old a compiler
case $release in
  debian13 | ubuntu26.04 | fedora* | arch*)
    expect 0 "sd kuruldu" "e\n" kur sd --kaynak cargo
    /home/deneme/.cargo/bin/sd --version && ok "sd runs"
    expect 0 "sd kaldırıldı" "e\n" geri-al sd
    [[ ! -e /home/deneme/.cargo/bin/sd ]] && ok "sd is gone"
    ;;
esac
