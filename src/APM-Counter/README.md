# APM-Counter

Shows your actions per minute in the tmux status bar, as `APM 85/42`:

- the first number is the actions in the last 60 seconds
- the second is the average per minute since the counter started, idle time included

An action is the release of a key or mouse button, in any window. Scrolling and
mouse movement do not count. Only totals are kept; which keys you press is never
stored.

Linux with X11 only. Without a display the counter exits and the status bar hides it.

## Install

    ./build.sh

This builds the counter and installs it to `~/.tmux/bin/apm_counter`. Then reload
the tmux config (prefix + r). `setup.sh` runs this too if Rust is installed, and
skips the counter if it is not.

`config/plugins.conf` starts the counter and `config/status_bar.conf` displays
it. Reloading the config keeps the running counter and its average. To restart
it, for example after an update, run `pkill -x apm_counter` and reload.

## How it works

[rdev](https://crates.io/crates/rdev) listens for X11 input events. Once a second
the counter sets the tmux options `@apm` and `@apm_avg` if they changed. It exits
when the tmux server does.
