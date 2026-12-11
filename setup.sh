#! /bin/sh
# installation folder ~/.tmux
set -exu
CWD=${PWD}
sudo rm -rf /home/$(logname)/.tmux*

TMUX_CONFIG_DIR="/home/$(logname)/.tmux"
PLUGIN_DIR="/home/$(logname)/.tmux/plugins"
echo "config dir: $TMUX_CONFIG_DIR"
echo "plugin dir: $PLUGIN_DIR"
mkdir -p $TMUX_CONFIG_DIR
mkdir -p $PLUGIN_DIR
sudo ln -s $CWD/config "$TMUX_CONFIG_DIR"
sudo ln -s $TMUX_CONFIG_DIR/config/tmux.conf "/home/$(logname)/.tmux.conf"
sudo ln -s $CWD/tor_sessions "/home/$(logname)/.tmuxinator"

# clone repos...
echo "\nfetching plugins..."

git clone https://github.com/tmux-plugins/tpm.git $PLUGIN_DIR/tpm                           # "Tmux Plugin Manager (TPM)"
git clone https://github.com/2KAbhishek/tmux2k $PLUGIN_DIR/tmux2k                           # "tmux2k"
git clone https://github.com/tmux-plugins/tmux-yank.git $PLUGIN_DIR/tmux-yank               # "tmux-yank"
git clone https://github.com/roosta/tmux-fuzzback.git $PLUGIN_DIR/tmux-fuzzback             # "tmux-fuzzback"
git clone https://github.com/tmux-plugins/tmux-resurrect.git $PLUGIN_DIR/tmux-resurrect     # "tmux-resurrect"
git clone https://github.com/tmux-plugins/tmux-continuum.git $PLUGIN_DIR/tmux-continuum     # "tmux-continuum"
git clone https://github.com/minhdanh/tmux-network-speed.git $PLUGIN_DIR/tmux-network-speed # "tmux-network-speed"
git clone https://github.com/lljbash/tmux-update-display.git $PLUGIN_DIR/tmux-update-display
git clone https://github.com/dornenkrone/tmux-mem-cpu-load.git $PLUGIN_DIR/tmux-mem-cpu-load                    # "tmux-mem-cpu-load"
git clone https://github.com/Kristijan/tmux-fzf-pane-switch.git $PLUGIN_DIR/tmux-fzf-pane-switch                # "tmux-fzf-pane-switch"
git clone https://github.com/MunifTanjim/tmux-mode-indicator.git $PLUGIN_DIR/tmux-mode-indicator                # "tmux-mode-indicator"
git clone https://github.com/tmux-plugins/tmux-prefix-highlight.git $PLUGIN_DIR/tmux-prefix-highlight           # "tmux-prefix-highlight"
git clone https://github.com/dornenkrone/my_currentpanehostname.tmux.git $PLUGIN_DIR/tmux-current-pane-hostname # "tmux-current-pane-hostname"
# git clone https://github.com/tmux-plugins/tmux-battery.git ~/.tmux/plugins/tmux-battery # "tmux-battery"
# git clone https://github.com/tmux-plugins/tmux-cpu.git ~/.tmux/plugins/tmux-cpu # "tmux-cpu"
# git clone "https://github.com/b0o/tmux-autoreload.git" ~/.tmux/plugins/tmux-autoreload # "tmux-autoreload"
# git clone "https://github.com/tmux-plugins/tmux-sessionist.git" ~/.tmux/plugins/tmux-sessionist # "tmux-sessionist"

# compile files
cd $PLUGIN_DIR/tmux-mem-cpu-load
/bin/sh compile.sh

# build the APM counter (optional, needs Rust)
# rustup installs cargo here, which may not be on PATH in this shell
PATH="$PATH:$HOME/.cargo/bin"
if ! command -v cargo >/dev/null 2>&1; then
  APM_STATUS="No Rust environment found (cargo is missing): the APM counter will not be included. Install Rust from https://rustup.rs, then run $CWD/src/APM-Counter/build.sh"
elif bash "$CWD/src/APM-Counter/build.sh"; then
  APM_STATUS="APM counter installed"
else
  APM_STATUS="APM counter build failed (see the output above): it will not be included. To retry, run $CWD/src/APM-Counter/build.sh"
fi

# reload tmux config
# tmux source-file ~/.tmux.conf

echo "magicTmux installation Finished"

echo "More about the custumized tmuxconfig, visit: https://github.com/dornenkrone/magicTmux"

echo "Config Updated"

echo "$APM_STATUS"
