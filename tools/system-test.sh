#!/usr/bin/env bash
# Really turns the firewall and the secure DNS on and off, in throwaway containers that run systemd.
# Needs target/package and the images of tools/images/build.sh: tools/system-test.sh
set -euo pipefail
cd "$(dirname "$0")/.."
one() { # image, command that brings systemd, firewall package check
  # SYS_ADMIN is what systemd-resolved wants; a rootless container has it only over itself.
  local name=foxcenter-system-$1 image=localhost/foxcenter-system-$1
  podman build -q -t "$image" - > /dev/null <<IMAGE
FROM localhost/foxcenter-$1
RUN $2 > /dev/null 2>&1
CMD ["/sbin/init"]
IMAGE
  podman run -d --rm --name "$name" --systemd=always --cap-add NET_ADMIN,NET_RAW,SYS_ADMIN --security-opt label=disable \
    -v "$PWD/target/package:/paket:ro" "$image" > /dev/null
  trap 'podman stop -t 2 "$name" > /dev/null' EXIT
  inside() { podman exec "$name" "$@"; }
  fox() { podman exec -i --user deneme -e HOME=/home/deneme -e NO_COLOR=1 -w /home/deneme "$name" foxcenter "$@"; }
  inside bash -c 'systemctl is-system-running --wait; systemctl start systemd-resolved' > /dev/null 2>&1 || true
  inside bash -c 'if command -v dnf; then dnf install -y -q /paket/foxcenter-0*.rpm; else apt-get update -qq; apt-get install -y -qq /paket/foxcenter_*.deb; fi' > /dev/null 2>&1
  pick() { fox modul gizlilik < /dev/null | sed -n "s/^ *\([0-9]\)  $1/\1/p"; }
  do_step() { # title, id, command that must succeed only while the step is on
    if inside bash -c "$3"; then echo "FAIL $name: $2 is on before the test"; return 1; fi
    printf '%s\ne\ne\n' "$(pick "$1" || true)" | fox modul gizlilik
    inside bash -c "$3" || { echo "FAIL $name: $2 is not on"; return 1; }
    printf 'e\ne\n' | fox geri-al "$2"
    if inside bash -c "$3"; then echo "FAIL $name: $2 is still on"; return 1; fi
    echo "OK   $name: $2"
  }
  do_step "Güvenli DNS kullan" guvenli-dns 'resolvectl dns | grep -q 9.9.9.9'
  do_step "Güvenlik duvarını aç" guvenlik-duvari "$3"
}
log=target/container-logs
mkdir -p "$log"
failed=0
one ubuntu24 "apt-get update && apt-get install -y systemd systemd-sysv systemd-resolved dbus iptables" \
  'ufw status | grep -q "Status: active"' > "$log/system-ubuntu24" 2>&1 & a=$!
one fedora45 "dnf install -y systemd systemd-resolved" \
  'systemctl is-active -q firewalld' > "$log/system-fedora45" 2>&1 & b=$!
wait $a || failed=1
wait $b || failed=1
grep -hE '^(OK|FAIL)' "$log"/system-* || true
exit $failed
