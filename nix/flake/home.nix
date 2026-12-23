{
    # The Home Assistant app: service and CLI; its home-manager module (with or
    # without the shell's). Its QML ships in the shell.
    # The docs site's page of this app (spectra-org.github.io, 147).
    flake.lib.docs.fragments.home = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-home = default;
    };
    perSystem = {
        config,
        inputs',
        pkgs,
        ...
    }: {
        packages.spectra-home = pkgs.callPackage ../package.nix {
            inherit (config.packages) spectra-workspace;
            spectra-qml-kit = inputs'.kit.packages.spectra-qml-kit;
        };
    };
}
