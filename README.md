# Spectra Home

Home Assistant for the room this computer is in: its lights, switches, fans, scenes and scripts, your Home Assistant dashboards, and actions when Spectra's mode changes (for example dim the lights when a game starts). A background service talks to Home Assistant over its WebSocket API.

![Home in the shell](https://spectra-org.github.io/shots/catppuccin-macchiato/SceneHome-filled.webp)

Everything you see (a bar entry, a popout, a desktop widget and an overview window) is drawn by the [Spectra shell](https://github.com/spectra-org/shell). Without the shell you get the service and the CLI only; there is no window of its own yet.

It signs in to Home Assistant in the browser, or with a long-lived token. The token goes to the keyring, or comes from a `token_file` or `token_command`.

## Install

The shell's module includes this app:

```nix
programs.spectra.home.enable = true;
```

On its own, from this flake:

```nix
# flake.nix
inputs.spectra-home.url = "github:spectra-org/home";

# home-manager
imports = [ inputs.spectra-home.homeManagerModules.default ];
programs.spectra.home.enable = true;
```

Then sign in and pick the room:

```sh
spectra-home login https://home.example.org
spectra-home area office
```

Settings go under `programs.spectra.home.settings` or in `~/.config/spectra/home.toml`. Every setting: https://spectra-org.github.io/apps/home. The CLI and how it works inside: `docs/details.md`.

## Licence

GPL-3.0-only (`LICENSE`). Shared code comes from the [kit](https://github.com/spectra-org/kit).
