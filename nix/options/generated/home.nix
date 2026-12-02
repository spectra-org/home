# Generated from Spectra's Rust config types (107). Do not edit by hand:
# run spectra-org/shell/tools/nix-options/gen (the test spectra-org/shell/crates/spectra/tests/nix_options.rs
# fails while this file and the Rust types differ).
{ lib, o }:
let
  t = lib.types;
  d.Bar = t.submodule { options = {
    icon = o.opt { type = t.str; description = "The entry's Material Symbols glyph; filled while a light is on."; rust = "home"; };
    look = o.opt { type = d.BarLook; description = "The bar entry: a room chip or the glyph only."; rust = "chip"; };
    open = o.opt { type = d.Open; description = "What opens the popout from the bar entry."; rust = "hover"; };
  }; };
  d.BarLook = t.enum [ "chip" "glyph" ];
  d.Dashboards = t.submodule { options = {
    enable = o.opt { type = t.bool; description = "Load HA's dashboards into the overview's sidebar."; rust = true; };
    hide = o.opt { type = (t.listOf t.str); description = "Dashboards left out (url path or title, any case)."; rust = [ ]; };
    show = o.opt { type = (t.listOf t.str); description = "Dashboards HA hides from its sidebar, listed anyway (url path or\ntitle, any case)."; rust = [ ]; };
  }; };
  d.DockLook = t.enum [ "panel" "card" ];
  d.Entities = t.submodule { options = {
    hide = o.opt { type = (t.listOf t.str); description = "Entity ids left out."; rust = [ ]; };
    order = o.opt { type = (t.listOf t.str); description = "Entity ids put first within their section, in this order."; rust = [ ]; };
    pin = o.opt { type = (t.listOf t.str); description = "Entity ids added to the room, also from outside the area."; rust = [ ]; };
    rename = o.opt { type = (t.attrsOf t.str); description = "Names by entity id, instead of HA's."; rust = { }; };
    show_unavailable = o.opt { type = t.bool; description = "Also show entities HA reports as `unavailable` or `unknown`."; rust = false; };
  }; };
  d.Facts = t.submodule { options = {
    house_power = o.opt { type = t.str; description = "The whole house's power (the overview's summary; pinned like\n`power`). Without it the overview shows no house power."; rust = null; };
    power = o.opt { type = t.str; description = "The computer's plug: a power sensor's entity id (shown as the\nroom's power fact)."; rust = null; };
  }; };
  d.Follow = t.enum [ "covered" "busy" "off" ];
  d.Modes = t.submodule { options = {
    gaming = o.opt { type = d.Privacy; description = "While game mode is on."; rust = "shown"; };
    sharing = o.opt { type = d.Privacy; description = "While a screen share is on."; rust = "shown"; };
  }; };
  d.Open = t.enum [ "hover" "click" ];
  d.Overview = t.submodule { options = {
    place = o.opt { type = d.OverviewPlace; description = "Where the home overview opens: an app window, a big panel over the\ndesktop, or a drawer out of the right edge."; rust = "window"; };
    scrim = o.opt { type = t.bool; description = "The panel darkens the desktop behind it."; rust = false; };
    window = o.opt { type = d.WindowMode; description = "How the overview's window is placed (like music's `window`): opened\nfloating and centred, tiled by Hyprland, or left to your rules."; rust = "float"; };
  }; };
  d.OverviewPlace = t.enum [ "panel" "window" "drawer" ];
  d.Place = t.enum [ "float" "dock" ];
  d.Position = t.enum [ "top-left" "top-right" "bottom-left" "bottom-right" "center" ];
  d.Privacy = t.enum [ "shown" "hidden" ];
  d.React = t.submodule { options = {
    gaming = o.opt { type = d.Reaction; description = "What a mode does when it starts (`on`) and ends (`off`); see `react`."; };
    lock = o.opt { type = d.Reaction; description = "What a mode does when it starts (`on`) and ends (`off`); see `react`."; };
    sharing = o.opt { type = d.Reaction; description = "What a mode does when it starts (`on`) and ends (`off`); see `react`."; };
  }; };
  d.Reaction = t.submodule { options = {
    off = o.opt { type = t.str; description = "When it ends: an action like `on`, or `\"restore\"` (the snapshot\ntaken before `on`)."; rust = null; };
    on = o.opt { type = t.str; description = "When the mode starts: `\"scene.x\"` / `\"script.x\"`, or\n`\"<domain>.<service> <entity>|area:<id> key=value … [option]\"`."; rust = null; };
  }; };
  d.Widget = t.submodule { options = {
    dock = o.opt { type = d.DockLook; description = "The docked shape (with `place = \"dock\"`)."; rust = "panel"; };
    enable = o.opt { type = t.bool; description = "Show the home widget (the room's lights and facts)."; rust = false; };
    follow = o.opt { type = d.Follow; description = "Whether the widget moves away when its spot is covered."; rust = "covered"; };
    follow_monitors = o.opt { type = (t.listOf t.str); description = "Monitors to follow to, in order (roles, ports or `desc:` specs);\nempty: home, then every monitor left to right."; rust = [ ]; };
    look = o.opt { type = d.WidgetLook; description = "Compact (chips per light) or full (every light with its slider)."; rust = "compact"; };
    monitor = o.opt { type = t.str; description = "The widget's monitor: a role like `main`, a port or `desc:<description>`."; rust = "main"; };
    place = o.opt { type = d.Place; description = "A desktop widget or a section of the dock column."; rust = "float"; };
    position = o.opt { type = d.Position; description = "The widget's corner on its monitor (docked: the edge of that corner)."; rust = "bottom-left"; };
    size = o.opt { type = (t.ints.between 200 800); description = "The card's width in logical px, 200-800."; rust = 360; };
  }; };
  d.WidgetLook = t.enum [ "compact" "full" ];
  d.WindowMode = t.enum [ "float" "tile" "rules" ];
in
{
  area = o.opt { type = t.str; description = "The HA area this computer is in (id or name): only the default;\nthe room is chosen in the app (the Accounts page, or\n`spectra-home area`), which wins."; rust = null; };
  bar = o.opt { type = d.Bar; description = "`[bar]`: the \"home\" entry in Spectra's bar."; };
  dashboards = o.opt { type = d.Dashboards; description = "`[dashboards]`: HA's Lovelace dashboards in the\noverview window's sidebar. Listed: the ones HA shows in its sidebar,\nminus `hide`, plus HA-hidden ones named in `show` (url path or title,\nany case). Dashboards with nothing we render are left out anyway."; };
  enable = o.opt { type = t.bool; description = "Turns home on (the service, the bar entry, the overview, the widget).\nDefault: on in home.toml (the app's own file), off as `[home]` in config.toml."; rust = true; };
  entities = o.opt { type = d.Entities; description = "Overrides of what discovery finds: `pin` adds entities from\noutside the area, `hide` drops some, `order` puts these first within\ntheir section, `rename` gives a name; unavailable entities (HA says\n`unavailable` or `unknown`) are left out unless `show_unavailable` or pinned."; };
  facts = o.opt { type = d.Facts; description = "`[facts]`: the headline numbers that are not just the room's first\nsensor of a kind. `power`: the computer's plug (shown as the room's\npower fact; pinned, so it may be outside the area). Without it no power\nfact: a lamp's plug is not the PC."; };
  modes = o.opt { type = d.Modes; description = "`[modes]`: what a mode hides (the bar entry and the widget)."; };
  name = o.opt { type = t.str; description = "The keyring entry is `home/<name>`."; rust = "default"; };
  overview = o.opt { type = d.Overview; description = "`[overview]`: the whole home, a card per room."; };
  react = o.opt { type = d.React; description = "`[react]`: Spectra's modes drive Home Assistant. Empty by default."; };
  token_command = o.opt { type = t.str; description = "A shell command (`sh -c`) that prints the access token."; rust = null; };
  token_file = o.opt { type = t.str; description = "A file holding the long-lived access token (trimmed); else\n`token_command`, else the keyring."; rust = null; };
  url = o.opt { type = t.str; description = "Optional: the account lives in the app (the overview's Accounts\npage or `spectra-home login`). Set here, Home Assistant's address,\ne.g. `https://home.example.org`, read-only in the app; with\n`token_file` / `token_command` it needs no sign-in."; rust = null; };
  widget = o.opt { type = d.Widget; description = "`[widget]`: the home widget on the desktop or in the dock."; };
}
