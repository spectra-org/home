# Spectra Home

Home Assistant controls for the room your computer is in.

![Home in the shell](https://spectra-org.github.io/shots/catppuccin-macchiato/SceneHome-filled.webp)

## Features

- The room's lights, switches, fans, scenes and scripts.
- Your Home Assistant dashboards.
- Actions when Spectra's mode changes, e.g. dim the lights when a game starts.
- Talks to Home Assistant over its WebSocket API from a background service.
- Needs the [Spectra shell](https://github.com/spectra-org/shell) for anything you see: a bar entry, a popout, a desktop widget and an overview window. Without it you get the service and CLI only.

## Install

With the Spectra shell's module:

```nix
programs.spectra.home.enable = true;
```

On its own:

```nix
# flake.nix
inputs.spectra-home.url = "github:spectra-org/home";

# home-manager
imports = [ inputs.spectra-home.homeManagerModules.default ];
programs.spectra.home.enable = true;
```

## Usage

```sh
spectra-home login https://home.example.org   # in the browser, or with a long-lived token
spectra-home area office                      # the room this computer is in
```

The token goes to the keyring, or comes from a `token_file` or `token_command`.

## Configuration

Settings go in `programs.spectra.home.settings` or `~/.config/spectra/home.toml`. Every setting: [spectra-org.github.io/apps/home](https://spectra-org.github.io/apps/home). The CLI and how it works: [`docs/details.md`](docs/details.md).

## Development

```sh
nix develop -c cargo test --workspace
nix flake check
```

## License

GPL-3.0-only. Shared code comes from the [kit](https://github.com/spectra-org/kit).
