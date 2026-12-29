ARG BASE
FROM ${BASE}
RUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
    sudo cargo gcc libc6-dev flatpak npm pipx git curl ca-certificates xvfb xauth dbus-x11 > /dev/null
RUN useradd -m deneme && echo 'deneme ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/deneme
