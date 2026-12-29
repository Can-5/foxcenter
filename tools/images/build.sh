#!/usr/bin/env bash
# Makes the images that packaging and container tests use: tools/images/build.sh
set -euo pipefail
cd "$(dirname "$0")"
one() { podman build -q --build-arg "BASE=$3" -t "localhost/foxcenter-$1" -f "$2.Containerfile" . > /dev/null && echo "image $1"; }
one build build none &
one debian12 apt docker.io/library/debian:12 &
one debian13 apt docker.io/library/debian:13 &
one ubuntu24 apt docker.io/library/ubuntu:24.04 &
one ubuntu26 apt docker.io/library/ubuntu:26.04 &
one fedora45 fedora registry.fedoraproject.org/fedora:45 &
one arch arch docker.io/library/archlinux:latest &
wait
