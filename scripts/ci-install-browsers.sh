#!/usr/bin/env bash
set -euo pipefail

# Playwright runs apt-get through sudo. Limit its refresh to Ubuntu's signed
# packages so unrelated runner feeds (e.g. packages.microsoft.com) cannot block it.
if [[ -r /etc/apt/sources.list.d/ubuntu.sources ]]; then
  config=$(sudo mktemp /etc/apt/apt.conf.d/99kartisXXXXXX)
  trap 'sudo rm -f -- "$config"' EXIT
  sudo tee "$config" >/dev/null <<'APT'
Dir::Etc::sourcelist "sources.list.d/ubuntu.sources";
Dir::Etc::sourceparts "-";
APT
fi

npx playwright install --with-deps "$@"
