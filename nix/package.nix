# spectra-home: the Home Assistant service and its CLI.
{
    lib,
    stdenvNoCC,
    makeWrapper,
    makeDesktopItem,
    copyDesktopItems,
    xdg-utils,
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-home";
    version = (lib.importTOML ../crates/home-service/Cargo.toml).package.version;

    dontUnpack = true;
    nativeBuildInputs = [makeWrapper copyDesktopItems];

    # The overview is part of the running shell, so its window has the shell's class.
    desktopItems = [
        (makeDesktopItem {
            name = "spectra-home";
            desktopName = "Spectra Home";
            genericName = "Home Assistant";
            comment = "Your rooms, lights and devices from Home Assistant";
            exec = "spectra-home open";
            icon = "spectra-home";
            categories = ["Utility"];
            keywords = ["lights" "rooms" "assistant" "smart home"];
            startupWMClass = "spectra";
        })
    ];

    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-home $out/bin/spectra-home
        install -Dm644 ${./spectra-home.svg} $out/share/icons/hicolor/scalable/apps/spectra-home.svg
        wrapProgram $out/bin/spectra-home \
          --set-default SPECTRA_HOME $out/bin/spectra-home \
          --prefix PATH : ${lib.makeBinPath [xdg-utils]}
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Home: the room this computer is in, from Home Assistant (service and CLI)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-home";
    };
}
