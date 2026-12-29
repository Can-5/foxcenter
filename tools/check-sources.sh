#!/bin/bash
# Compares the catalog with GitHub and the registries: primary language, repository name, pinned version.
# Usage: tools/check-sources.sh [catalog/file.json ...]. Uses GITHUB_TOKEN or gh when there is one.
set -euo pipefail
cd "$(dirname "$0")/.."
[ $# -gt 0 ] || set -- catalog/*.json
token=${GITHUB_TOKEN:-$(gh auth token 2>/dev/null || true)}
export token
get() { curl --proto '=https' -fsSL --max-time 30 --retry 2 -A catalog-check "$@"; }
export -f get

check() {
  local file=$1 bad=0 id repo dil version url answer language name
  say() { echo "$id: $*"; bad=1; }
  id=$(jq -r .id "$file")
  repo=$(jq -r '.kaynak.repo // empty' "$file")
  dil=$(jq -r .dil "$file")
  version=$(jq -r '.dogrulama.surum_sabit // empty' "$file")
  if [ -n "$repo" ]; then
    if answer=$(get ${token:+-H "Authorization: Bearer $token"} "https://api.github.com/repos/$repo"); then
      language=$(jq -r '.language // "-"' <<<"$answer")
      name=$(jq -r .full_name <<<"$answer")
      [ "${name,,}" = "${repo,,}" ] || say "repo is now $name"
      [ "$(jq -r .archived <<<"$answer")" = false ] || say "archived"
      # A corrected language is allowed, so it is only a note.
      [ "$language" = "$dil" ] || echo "note $id: GitHub says $language, catalog says $dil"
    else say "repo $repo not found"; fi
  else
    url=$(jq -r .kaynak.adres "$file")
    get -o /dev/null "$url" || say "$url does not answer"
  fi
  for method in cargo npm pipx flatpak; do
    name=$(jq -r --arg m "$method" '.kurulum[$m] // empty' "$file")
    [ -n "$name" ] || continue
    case $method in
      cargo) url="https://crates.io/api/v1/crates/$name/$version" ;;
      npm) url="https://registry.npmjs.org/$name/$version" ;;
      pipx) url="https://pypi.org/pypi/$name/$version/json" ;;
      flatpak) url="https://flathub.org/api/v2/appstream/$name" ;;
    esac
    answer=$(get "$url") || { say "$method has no $name $version"; continue; }
    case $method in
      cargo) jq -e '.version.yanked | not' <<<"$answer" >/dev/null || say "crate is yanked" ;;
      npm) jq -e '.deprecated | not' <<<"$answer" >/dev/null || say "npm package is deprecated" ;;
    esac
  done
  return $bad
}
export -f check
printf '%s\0' "$@" | xargs -0 -n1 -P8 bash -c 'check "$1"' _ && echo "All $# sources are fine."
