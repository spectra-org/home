# programs.spectra.home: the Home Assistant app, with or without the shell.
import ((import ../sources.nix).kit + "/nix/modules/lib/app.nix") {
    name = "home";
    file = "home.toml";
    package = ../package.nix;
    options = ../options/generated/home.nix;
    what = ''
        the Home Assistant app: spectra-home (service and CLI); the
        overview opens on Add account until one is added in the app'';
    unit = cfg: {
        description = "Spectra Home Assistant service";
        exec = "${cfg.package}/bin/spectra-home serve";
    };
}
