#!/usr/bin/env bash
# Checks, tests or builds the window in a container with the oldest supported GTK:
#   tools/gui.sh clippy | test | build
# FOXCENTER_NAME gives the window another name, FOXCENTER_TARGET another output folder.
# Needs localhost/foxcenter-build from tools/images/build.sh. Uses the host's Rust and downloaded crates, read-only.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fetch --quiet --locked
out=${FOXCENTER_TARGET:-target/gui}
mkdir -p "$out"
separator=$'\x1f'
flags="--remap-path-prefix=/cargo=/cargo${separator}--remap-path-prefix=/src=/foxcenter"
in_container() {
  podman run --rm --network none --security-opt label=disable \
    -v "$PWD:/src:ro" -v "$PWD/$out:/target" \
    -v "${CARGO_HOME:-$HOME/.cargo}/registry:/cargo/registry" -v "${RUSTUP_HOME:-$HOME/.rustup}:/rustup:ro" \
    -e CARGO_HOME=/cargo -e RUSTUP_HOME=/rustup -e CARGO_TARGET_DIR=/target -e CARGO_ENCODED_RUSTFLAGS="$flags" -e FOXCENTER_NAME="${FOXCENTER_NAME:-FoxCenter}" \
    -e GSK_RENDERER=cairo -e GSETTINGS_BACKEND=memory \
    -w /src localhost/foxcenter-build bash -c 'PATH=$(echo /rustup/toolchains/*/bin | cut -d" " -f1):$PATH; "$@"' _ "$@"
}
case ${1:-} in
  clippy) in_container cargo clippy --offline --locked -p foxcenter-gui --all-targets -- -D warnings ;;
  test) in_container dbus-run-session -- xvfb-run -a cargo test --offline --locked -p foxcenter-gui ;;
  build) in_container cargo build --release --offline --locked -p foxcenter-gui ;;
  *) echo "usage: tools/gui.sh clippy | test | build" >&2; exit 2 ;;
esac
