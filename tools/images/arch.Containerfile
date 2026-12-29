ARG BASE
FROM ${BASE}
RUN pacman -Syu --noconfirm --needed sudo cargo gcc flatpak npm python-pipx git curl base-devel \
    xorg-server-xvfb xorg-xauth > /dev/null 2>&1
RUN useradd -m deneme && echo 'deneme ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/deneme
