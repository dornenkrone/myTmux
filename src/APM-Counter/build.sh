#!/usr/bin/env bash
# Build apm_counter and install it to ~/.tmux/bin, where plugins.conf starts it.
set -euo pipefail
cd "$(dirname "$0")"

if ! pkg-config --exists x11 xtst xi xext; then
  sudo apt-get install -y pkg-config libx11-dev libxtst-dev libxi-dev libxext-dev
fi

cargo build --release --locked
install -D -m 755 "${CARGO_TARGET_DIR:-target}/release/apm_counter" ~/.tmux/bin/apm_counter

echo "Installed ~/.tmux/bin/apm_counter. Reload the tmux config to start it."
echo "If an older version is running, stop it first: pkill -x apm_counter"
