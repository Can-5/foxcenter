#!/usr/bin/env bash
# Installs the packages in throwaway containers and really installs and undoes tools there.
# The computer itself is not changed. Needs podman and target/package: tools/container-test.sh
set -euo pipefail
cd "$(dirname "$0")/.."
images=("${@:-debian:12 debian:13 ubuntu:24.04 ubuntu:26.04 fedora:45}")
read -ra images <<< "${images[*]}"
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT
declare -A jobs
for image in "${images[@]}"; do
  registry=docker.io/library
  [[ $image == fedora:* ]] && registry=registry.fedoraproject.org
  podman run --rm --security-opt label=disable -v "$PWD/target/package:/paket:ro" -v "$PWD/tools/inside-container.sh:/test.sh:ro" \
    "$registry/$image" bash /test.sh > "$logs/$image" 2>&1 &
  jobs[$image]=$!
done
failed=0
for image in "${images[@]}"; do
  if wait "${jobs[$image]}"; then
    echo "OK    $image: $(grep -c '^ok ' "$logs/$image") checks"
  else
    echo "FAIL  $image"
    tail -40 "$logs/$image"
    failed=1
  fi
done
exit "$failed"
