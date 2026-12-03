# Spectra Home: details

For contributors and for setups beyond the README: how it works now, the CLI, per-part setup and where the code is.

The room this computer is in, from Home Assistant: part of Spectra
(decision 088) but optional and self-contained, like [music](https://github.com/spectra-org/music).

- `crates/home-core` (`spectra-home-core`): the model (wire types), the
  config (`home.toml`), the service protocol, paths and how to start the
  service. No runtime; what every client builds on.
- `crates/home-service` (`spectra-home`, binary `spectra-home`): the
  service (`src/service/`), the Home Assistant adapter behind the
  `HomeProvider` port (`src/homeassistant/`: WebSocket API, login), the
  room (`discovery`, `view`), actions, mode reactions (`react`) and the CLI.
- `shell/`: the QML packages Spectra's shell links in: `modules/home` (data;
  `HomeLink` is the connection to the service) and `designs/minimal/home`
  (bar entry, popout, widget, overview content; the overview's panel, drawer and window are Spectra's, shell/designs/minimal/Home*.qml). No process of its own.
- `nix/`: the package (`nix build .#spectra-home`).

## How it works now

- One service per session, `spectra-home serve`: connects to Home Assistant over its WebSocket API (adapter `homeassistant/` behind the `HomeProvider` port), discovers the room live from HA's registries (`discovery/`), builds the view (`view/`), runs actions and the mode reactions (`react.rs`), serves dashboards (`dashboards/`). Socket `$XDG_RUNTIME_DIR/spectra-home.sock` beside the others, log `home/service.log` in the state dir.
- Clients: Spectra's shell (`HomeLink` in `modules/home`: bar entry, popout, widget, overview), the CLI (`spectra home …` runs the same), and the Spectra daemon ([`shell: crates/home-client`](https://github.com/spectra-org/shell/blob/master/crates/home-client): keeps the service running while home is on, also with no account, and sends it the modes as `host` for `[react]`; nothing else passes the daemon). No process or window of its own: the overview's window, panel and drawer are Spectra's (`shell/designs/minimal/Home*.qml`).
- With home off and no client the service ends after 10 s. The first mode report after a start is the baseline for `[react]`.
- Accounts live in the app (`home/accounts.json`, the accounts kit); the first usable account is used (no switch). Tokens in the keyring as `home/<name>`, or `token_file`/`token_command`.
- The room: chosen in the app or with `spectra-home area`, kept in `home/choices.json`; the config's `area` is only the default.
- Config: `SPECTRA_HOME_CONFIG`, else `home.toml`, else `[home]` in config.toml. Main keys: `url`, `area`, `[bar]`, `[facts]`, `[overview] place = "window"`, `[widget]`, `[entities]`, `[react]`, `[modes]`, `[dashboards]`.
- Updates: a changed unit restarts on `home-manager switch`; the daemon quits and restarts a service of another install (108).
- History: decisions 088 (rounds 1-3: room, overview, dashboards), 106 (accounts in the app), 108 (stale builds), 121 (the room as a runtime choice; replaced the config-only `area`) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

## Use

```
spectra-home login https://home.example.org   # browser sign-in, token to the keyring; adds the account to the app
spectra-home login https://home.example.org --token   # paste a long-lived token instead
spectra-home status | entities | areas | dashboards [--json] | logout | quit   # dashboards: read only, kinds and card types (088 plan)
spectra-home open                              # the overview in the running Spectra shell (the "Spectra Home" launcher entry, 2026-11-23)
spectra-home area office | --default           # the computer's room, kept in the app (121); --default: the config's `area`
```

The room (121): chosen in the app, on the overview's Accounts page (the
account in use, "This computer": a dropdown of Home Assistant's areas; the
page opens by itself while no room is set) or with `spectra-home area`.
Kept per account in `home/choices.json` in the state dir; the config's
`area` is only the default ("Use the default" goes back to it) and can be
removed from the config.

Dashboards (088, rounds 1-2): the overview window's sidebar lists a generated
Lights page and your HA dashboards (DR2 tiles; mushroom template cards rendered
by HA while shown; cards we can't render open
in HA). `[dashboards] enable = true`, `hide = [...]`, `show = [...]` (HA-hidden
ones; url path or title).

The overview (decision 088, round 3): `hl.bind("SUPER + H", (hl.dsp.global("spectra:home")))`
or `qs ipc call home open|toggle|close`; `[overview] place = "window"` (default)
| `"panel"` | `"drawer"` (`window = "float"|"tile"|"rules"`, `scrim = false`). The room name in the popout and the widget switches
rooms.

## Accounts (106)

Accounts live in the app, not the config: the overview's header has an
**Accounts** button (the accounts kit's page, as in the music and calendar
apps; it also opens by itself while nothing is connected): the list, an
account's detail (server, sign-in, Test connection, Sign in / Sign out /
Remove, open Home Assistant) and **Add account**: the address (Test
connection), then Home Assistant's own sign-in in the browser (a 10-year
token "Spectra (<host>)" is made) or a pasted long-lived token. They are
kept in `home/accounts.json` in the state dir (never a secret); tokens in
the keyring as `home/<name>` (as before), or where the config points
(`token_file`, `token_command`). `spectra-home login` adds to the same file.

The config's `url` (with `name`, `token_file`, `token_command`) still works
and is one account **managed by config**: shown with a lock, read-only
here; on a fresh install it says "Sign in needed" until signed in (or just
works with a token file or command). Where home ran before, it is copied
into the app once (logged; the config is never written), so it may be
removed there later. Accounts added in the app turn home on unless the
config sets `enable` itself. The first account is the one in use; the
others wait (no account switch yet). Code: `crates/home-core/src/accounts.rs`
(merge, effective config), `crates/home-service/src/accounts/` (the
actions, sign-ins behind the kit's `LoginFlow`, Test connection),
`shell/modules/home/HomeAccounts.qml`, `shell/designs/minimal/home/accounts/`.
Gallery page `HomeAccounts`.

Config: `SPECTRA_HOME_CONFIG`, else `~/.config/spectra/home.toml` (the keys
of Spectra's `[home]` table at the top level; `enable` defaults to true),
else the `[home]` table of Spectra's `config.toml`. Home Manager:
`programs.spectra.home.enable` (and `.settings` for home.toml).

The service listens on `$XDG_RUNTIME_DIR/spectra-home.sock` (protocol in
Spectra's `docs/protocol.md`, "Home service"); the Spectra daemon starts it
while home is on and tells it the modes for `[react]`.

## The shared kit

Rust: `spectra-rt`, `spectra-macros`, `spectra-secret`, `spectra-accounts`, `spectra-servicekit` only. QML: the links
in `shell/` into the QML kit [`kit: qml`](https://github.com/spectra-org/kit/blob/master/qml) (`links.txt`
lists the exact set). Spectra's shell links `modules/home` and
`designs/minimal/home` from here.

## Files

- `crates/home-core/`: `model/` (wire types, `HomeInfo::for_host`), `config/`, `protocol.rs`, `accounts/` (merge, effective config), `choices.rs` (the room), `paths.rs`, `launch.rs`.
- `crates/home-service/`: `service/`, `run/`, `homeassistant/` (WebSocket API, login, `fake.rs`: the fake HA server for tests), `provider.rs` (the `HomeProvider` port), `discovery/`, `view/`, `actions.rs`, `react.rs`, `dashboards/`, `accounts/`, `cli/`.
- `shell/modules/home/` (data, `HomeLink`, `HomeAccounts`), `shell/designs/minimal/home/` (bar entry, popout, widget, overview content, `accounts/`), linked into Spectra's shell.
- `nix/`: the package, the icon.
- Spectra side: [`shell: crates/home-client`](https://github.com/spectra-org/shell/blob/master/crates/home-client) (the daemon's client), `shell/designs/minimal/Home{Window,Panel,Drawer,Widget}.qml`.
- Gallery pages: HomeBar, HomePopout, HomeWidget, HomeDock, HomeOverview, HomeOverviewWindow, HomeLights, HomeDashboards, HomeDashboardsWide, HomeAccounts.
