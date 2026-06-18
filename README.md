# nautilus-open-terminal

Rust Nautilus extension for opening a terminal from the file manager context menu.

This project is intentionally Arch Linux focused. It targets the native Nautilus 4
extension ABI available through `libnautilus-extension-4` and installs to:

```sh
/usr/lib/nautilus/extensions-4
```

## Build

```sh
make
```

## Install Locally

```sh
sudo make install schema
nautilus -q
```

## Arch Package

```sh
makepkg -si
nautilus -q
```

## Configure

Defaults use `ghostty`. Change settings with `gsettings`:

```sh
gsettings set com.github.geonizeli.nautilus-open-terminal terminal kitty
gsettings set com.github.geonizeli.nautilus-open-terminal new-tab true
```

For custom terminal commands, set `terminal` to `custom` and use `%s` as the
directory placeholder:

```sh
gsettings set com.github.geonizeli.nautilus-open-terminal terminal custom
gsettings set com.github.geonizeli.nautilus-open-terminal custom-local-command 'ghostty --working-directory=%s'
gsettings set com.github.geonizeli.nautilus-open-terminal custom-remote-command 'ghostty -e %s'
```

Supported terminal ids include `alacritty`, `blackbox`, `foot`, `ghostty`,
`gnome-terminal`, `kgx`, `kitty`, `konsole`, `ptyxis`, `terminator`, `tilix`,
`wezterm`, `xfce4-terminal`, `xterm`, and `custom`.

## Credits and License

This project is based on the behavior and configuration model of
[`nautilus-open-any-terminal`](https://github.com/Stunkymonkey/nautilus-open-any-terminal)
by Felix Buhler and contributors.

The upstream project is licensed under GPL-3.0-or-later. This Rust
implementation is also distributed under GPL-3.0-or-later; see
[LICENSE](LICENSE) and [NOTICE](NOTICE).
