#!/bin/sh
# Installs what a job of gates.yml needs on an Ubuntu machine of GitHub. Each argument names
# one set: shell (the packages of the Tauri shell), shell-runtime (only its libraries), postgres (PostgreSQL 17, from the
# PostgreSQL project's own package source), display (a virtual display), shellcheck.
set -eu

packages=""
for set in "$@"; do
  case "$set" in
    shell)
      packages="$packages build-essential curl file pkg-config libssl-dev libxdo-dev \
        libwebkit2gtk-4.1-dev libsoup-3.0-dev librsvg2-dev libdbus-1-dev libayatana-appindicator3-dev"
      ;;
    # Only the libraries that the compiled tests load (the parts of rust-test, B8x): fewer
    # downloads from the package mirror on each runner.
    shell-runtime)
      packages="$packages libwebkit2gtk-4.1-0 libsoup-3.0-0 librsvg2-2 libdbus-1-3 libayatana-appindicator3-1 libxdo3"
      ;;
    postgres) packages="$packages postgresql-17" ;;
    display) packages="$packages xvfb" ;;
    shellcheck) packages="$packages shellcheck" ;;
    *)
      echo "gates-packages: no such set: $set" >&2
      exit 2
      ;;
  esac
done

case " $* " in
  *" postgres "*)
    sudo apt-get update
    sudo apt-get install -y --no-install-recommends postgresql-common ca-certificates
    sudo /usr/share/postgresql-common/pgdg/apt.postgresql.org.sh -y
    ;;
esac
sudo apt-get update
# shellcheck disable=SC2086 # the list is words, one for each package
sudo apt-get install -y --no-install-recommends $packages
