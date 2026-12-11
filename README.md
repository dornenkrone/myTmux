# myTmux

My personal tmux setup: key bindings, theme, plugins, a status bar with system
stats, and tmuxinator session layouts. It is built for Linux with X11.

## Install

> [!WARNING]
> `setup.sh` deletes everything matching `~/.tmux*`, without a backup. That
> includes `~/.tmux.conf` and `~/.tmuxinator`. Back up anything you want to keep.

Run it from the repository root as your normal user. It calls `sudo` itself.

```sh
git clone https://github.com/dornenkrone/myTmux.git
cd myTmux
sh setup.sh
```

The script links this repository's config into your home folder, clones the
plugins, and builds the memory/CPU monitor and, if Rust is installed, the APM
counter. Keep the repository where it is afterwards: the links point to it, so
edits to `config/` take effect on the next reload.

### Requirements

| Needed for | Packages |
|---|---|
| Basics | tmux 3.2 or newer, git, zsh at `/bin/zsh` |
| Memory/CPU monitor | cmake, make and a C++ compiler |
| Copying to the clipboard | xclip and xsel |
| Pane switcher | fzf |
| Caps Lock indicator (optional) | Python 3, X11 |
| APM counter (optional) | Rust, X11 |
| Session layouts (optional) | tmuxinator |

## Key bindings

The prefix is `Ctrl+x` instead of tmux's default `Ctrl+b`.

| Keys | Action |
|---|---|
| `Alt` + `h` `j` `k` `l` | Move between panes, no prefix needed |
| prefix, `h` `j` `k` `l` | Move between panes |
| prefix, `H` `J` `K` `L` | Resize the pane |
| prefix, `o` | Split side by side |
| prefix, `e` | Split top and bottom |
| prefix, `m` | Zoom the pane in or out |
| prefix, `Ctrl+h` / `Ctrl+l` | Previous / next window |
| prefix, `s` | Search for a pane and jump to it (fzf) |
| prefix, `u` | Pick a URL from the pane and open it (needs urlview or extract_url) |
| prefix, `r` | Reload the config |

Copy mode uses vi keys: `v` starts a selection and `y` copies it. The mouse works
for selecting and resizing panes, and for scrolling.

## Status bar

From left to right:

- **Left:** user and host, whether the pane is local or remote, and the session name
- **Middle:** the window list
- **Right:** prefix indicator, memory/CPU load, network speed, date and time, APM,
  Caps Lock and the current tmux mode

`APM 85/42` means 85 key presses and clicks in the last 60 seconds, and an average
of 42 per minute since the counter started. It counts across the whole desktop.
See [APM-Counter](src/APM-Counter/README.md) for details.

Caps Lock shows as a red `CAPS` when on and a white `caps` when off. Both
indicators hide themselves when they are not running, for example without X11.

## Session layouts

`tor_sessions/` is linked to `~/.tmuxinator`. Start a layout by its file name:

```sh
tmuxinator start sysmon
```

Most of them expect my own project folders, conda environments and tools. Use
`example.yml` as a starting point for yours.

## Files

| Path | Contents |
|---|---|
| `setup.sh` | Installer |
| `config/tmux.conf` | Main config, loads the files below |
| `config/key_binding.conf` | Key bindings |
| `config/themes.conf` | Pane borders and window list style |
| `config/plugins.conf` | Plugins, starts the APM counter |
| `config/status_bar.conf` | Status bar |
| `config/capslock.py` | Caps Lock indicator |
| `src/APM-Counter/` | APM counter, written in Rust |
| `tmux.min.conf` | Standalone config without plugins, for other machines |
| `tor_sessions/` | tmuxinator layouts |
| `doc/README.md` | Notes and ideas |
| `REVIEW_REPORT.md` | Config review from June 2026, with known issues |

To use the minimal config on another machine, copy `tmux.min.conf` to
`~/.tmux.conf`. It still expects zsh, and xclip for copying.

## Adjusting it to your machine

- **Shell:** `default-shell` in `config/tmux.conf`
- **Network interface:** `@network_speed_interface` in `config/tmux.conf`
- **Plugins:** the `@plugin` lines in `config/plugins.conf`, plus the matching
  `git clone` line in `setup.sh`
