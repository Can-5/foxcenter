#!/usr/bin/env bash
# Signs with the project's key, which stays outside the repository (default ~/.config/foxcenter-imza/foxcenter.key).
#   tools/sign.sh catalog    writes docs/katalog.json from catalog/ and signs it. Raise catalog.version first.
#   tools/sign.sh release    writes and signs target/package/SHA256SUMS
set -euo pipefail
cd "$(dirname "$0")/.."
key=${FOXCENTER_KEY:-$HOME/.config/foxcenter-imza/foxcenter.key}
[[ -r $key ]] || { echo "no signing key: $key" >&2; exit 1; }
sign() { # file, comment
  local folder
  folder=$(cd "$(dirname "$1")" && pwd)
  podman run --rm --network none --security-opt label=disable -v "$key:/key:ro" -v "$folder:/work" -w /work \
    localhost/foxcenter-build minisign -S -s /key -t "$2" -m "$(basename "$1")" > /dev/null
}
case ${1:-} in
  catalog)
    cargo run --quiet -- doğrula catalog
    version=$(< catalog.version)
    jq -s -c --argjson surum "$version" '{surum: $surum, ogeler: .}' catalog/*.json > docs/katalog.json
    sign docs/katalog.json "FoxCenter katalog $version"
    ;;
  release)
    (cd target/package && rm -f SHA256SUMS* && sums=$(sha256sum -- *) && echo "$sums" > SHA256SUMS)
    sign target/package/SHA256SUMS "FoxCenter $(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
    ;;
  *) echo "usage: tools/sign.sh catalog | release" >&2; exit 2 ;;
esac
