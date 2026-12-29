#!/usr/bin/env bash
# Installs the packages in throwaway containers and really installs and undoes things there.
# The computer itself is not changed. Needs target/package and the images of tools/images/build.sh.
#   tools/container-test.sh [image...]
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# -gt 0 ]] || set -- debian12 debian13 ubuntu24 ubuntu26 fedora45 arch
logs=target/container-logs
mkdir -p "$logs"
declare -A jobs
for image in "$@"; do
  podman run --rm --security-opt label=disable -v "$PWD/target/package:/paket:ro" \
    -v "$PWD/tools/inside-container.sh:/test.sh:ro" "localhost/foxcenter-$image" bash /test.sh > "$logs/$image" 2>&1 &
  jobs[$image]=$!
done
failed=0
for image in "$@"; do
  if wait "${jobs[$image]}"; then
    echo "OK    $image: $(grep -c '^ok ' "$logs/$image") checks"
  else
    echo "FAIL  $image"
    tail -25 "$logs/$image"
    failed=1
  fi
done
exit "$failed"
