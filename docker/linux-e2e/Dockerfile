# Linux end to end for the copy handler (owner, 2026-11-17: "let's code the
# nautilus stuff now"; "you being able to test the linux version in
# docker"). Ubuntu 24.04 (Tauri 2 needs libwebkit2gtk-4.1), the app's build
# set as in docker/linux-parity, and a desktop to drive on a virtual
# screen: Xvfb, Openbox (it keeps _NET_ACTIVE_WINDOW, as a desktop does),
# a session D-Bus with AT-SPI, Nautilus with nautilus-python, Nemo, xdotool,
# xclip. See README.md.
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
      -o Acquire::Retries=2 -o Acquire::http::Timeout=20 \
      libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev \
      patchelf build-essential pkg-config curl ca-certificates git xz-utils \
      xvfb xauth openbox dbus-x11 at-spi2-core xdotool xclip \
      nautilus python3-nautilus nemo \
      python3 python3-gi gir1.2-atspi-2.0 python3-pyatspi \
    && rm -rf /var/lib/apt/lists/*

# Node 22 (the front end's build) with pnpm through corepack.
RUN curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/* \
    && corepack enable

# Rust; the toolchain itself comes from the repo's rust-toolchain.toml.
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain none

WORKDIR /work
