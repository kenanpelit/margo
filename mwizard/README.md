# mwizard

Opens margo's **setup wizard** in the running shell, like `mshellctl wizard`. On
a machine without a shell profile the wizard opens by itself at the first login.

## Usage

```bash
mwizard              # launch the setup wizard
mwizard --help
```

The wizard is a menu of the shell: profile, look, keyboard and touchpad, screen
and power, Wi-Fi, and a summary. It opens on your present settings, shows a
choice at once, and writes only what you change; Cancel takes it back.

## Build

```bash
cargo build --release -p mwizard
sudo install -m755 target/release/mwizard /usr/bin/mwizard
```

## License

GPL-3.0-or-later.
