ARG BASE
FROM ${BASE}
RUN dnf install -y -q --setopt=install_weak_deps=False sudo cargo gcc util-linux flatpak nodejs-npm pipx git curl \
    xorg-x11-server-Xvfb xauth dbus-x11 > /dev/null
RUN useradd -m deneme && echo 'deneme ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/deneme
