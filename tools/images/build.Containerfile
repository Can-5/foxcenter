# Oldest supported GTK and glibc, so that the window also runs on everything newer.
FROM docker.io/library/ubuntu:24.04
RUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
    gcc libc6-dev pkg-config libadwaita-1-dev git ca-certificates xvfb xauth dbus-daemon gsettings-desktop-schemas \
    adwaita-icon-theme minisign jq > /dev/null
