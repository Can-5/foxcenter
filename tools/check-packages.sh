#!/bin/bash
# Looks up every package and program name of the catalog in the real repositories of all distributions.
# Needs the images of tools/images/build.sh. Usage: tools/check-packages.sh
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# method, package, program (or -), for items that claim the distribution
list() {
  jq -r --arg m "$1" --arg d "$2" 'select(.dagitimlar | index($d)) | select(.kurulum[$m])
    | [.id, .kurulum[$m], (.komutlar[$m] // "-")] | @tsv' catalog/*.json
}

# Each script prints "package<TAB>path" for every file and "package<TAB>" for every package there is.
cat >"$work/apt.sh" <<'IN'
(apt-get install -y -qq apt-file && apt-file update) >/dev/null 2>&1
names=$(cut -f2 /l | sort -u)
apt-cache policy $names | awk '/^[^ ]/ { sub(":$", "", $1); name = $1 } /Candidate:/ && $2 != "(none)" { print name "\t" }'
apt-file list -x "^($(paste -sd'|' <<<"$names"))\$" | sed 's/: /\t/'
IN
cat >"$work/dnf.sh" <<'IN'
names=$(cut -f2 /l | sort -u)
dnf -q repoquery --arch=x86_64,noarch --latest-limit=1 --queryformat '@%{name}\n%{files}\n' $names |
  awk '/^@/ { name = substr($0, 2); print name "\t"; next } /^\// { print name "\t" $0 }'
IN
cat >"$work/pacman.sh" <<'IN'
pacman -Fy >/dev/null 2>&1
names=$(cut -f2 /l | sort -u)
pacman -Si $names 2>/dev/null | awk '/^Name / { print $3 "\t" }'
pacman -Fl $names 2>/dev/null | sed 's/ /\t\//'
IN
look() { # image, method, family
  list "$2" "$3" >"$work/$1.list"
  podman run --rm --user root -v "$work/$1.list:/l:ro,z" -v "$work/$2.sh:/s:ro,z" "localhost/foxcenter-$1" \
    bash /s </dev/null >"$work/$1.files" || echo "FAILED TO RUN" >"$work/$1.out"
  awk -F'\t' 'NR == FNR { there[$1] = 1; if ($2 ~ /\/(bin|sbin|games)\//) { sub(".*/", "", $2); has[$1, $2] = 1 } next }
    !($2 in there) { print "MISSING " $1 ": " $2; next }
    $3 != "-" && !(($2, $3) in has) { print "PROGRAM " $1 ": " $2 " has no " $3 " (a dependency may bring it)" }
  ' "$work/$1.files" "$work/$1.list" >>"$work/$1.out"
}
look debian12 apt debian & look debian13 apt debian & look ubuntu24 apt ubuntu & look ubuntu26 apt ubuntu &
look fedora45 dnf fedora & look arch pacman arch &
wait
for out in "$work"/*.out; do
  name=$(basename "$out" .out)
  echo "== $name ($(wc -l <"$work/$name.list") names)"
  cat "$out"
done
