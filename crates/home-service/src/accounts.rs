//! Home's accounts in the app (the accounts kit): accounts added in
//! the app live in `<state>/home/accounts.json`; the config's `url` (with
//! `name`, `token_file`, `token_command`) is one account managed by it
//! (locked here). The service runs the accounts page's actions (`actor`,
//! `actions`, `keep`): sign-ins behind the kit's `LoginFlow` (`signin`:
//! HA's in the browser, or a pasted long-lived token), Test connection
//! behind `ConnectionTest` (`test`), and their part of `state.home`
//! (`view`). Tokens only in the keyring (`home/<name>`), or
//! where the config points. The service uses the first account; the
//! others wait (no account switch yet).

use std::path::{Path, PathBuf};

use spectra_accounts::Declared;
use spectra_accounts::adopt::at_start;
use spectra_accounts::adopt::earlier::{self as copies, Earlier, Parse};
#[cfg(test)]
use spectra_accounts::store;
use spectra_home_core::accounts::{self as core, declared};
use spectra_home_core::config::{Config, Source, parse_home_toml, parse_spectra_toml};

mod actions;
mod actor;
mod keep;
pub mod signin;
pub mod test;
pub mod view;

pub use actor::{Ctx, Handle, Msg, spawn};
pub use view::{AccountsState, compose};

/// Home ran here before: the service log has lines of an earlier run (it
/// is opened, empty, by whoever starts the service), or the overview
/// window remembered its place. Look before the service writes its first
/// line.
pub fn used_before(dir: &Path) -> bool {
    let log = std::fs::metadata(dir.join("service.log")).is_ok_and(|m| m.len() > 0);
    let window = dir
        .parent()
        .is_some_and(|p| p.join("home-window.json").exists());
    log || window
}

/// The one-time move of the config's account into the app, at the
/// service's start with a config that loaded. Never writes the config.
pub fn adopt_at_start(dir: &Path, cfg: &Config, src: &Source, used_before: bool) {
    at_start(
        "home",
        &core::file(dir),
        &declared(cfg),
        || earlier(src),
        used_before,
        &core::managed_by(src),
    );
}

/// The earlier copies of home.toml and config.toml next to `src`'s file
/// (e.g. home-manager's `*.hm-backup`), newest first.
pub fn earlier(src: &Source) -> Vec<Earlier> {
    let Some(dir) = src.path().and_then(Path::parent) else {
        return Vec::new();
    };
    let own = |t: &str| -> Result<Vec<Declared>, String> {
        parse_home_toml(t)
            .map(|c| declared(&c))
            .map_err(|e| format!("{e:#}"))
    };
    let spectra = |t: &str| -> Result<Vec<Declared>, String> {
        parse_spectra_toml(t)
            .map(|c| declared(&c))
            .map_err(|e| format!("{e:#}"))
    };
    let files: [(PathBuf, Parse<'_>); 2] = [
        (dir.join("home.toml"), &own),
        (dir.join("config.toml"), &spectra),
    ];
    copies::read("home", &files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_home_core::config::parse_home_toml;

    fn cfg() -> Config {
        parse_home_toml(
            "url = \"https://ha.example\"\nname = \"flat\"\ntoken_file = \"/run/secrets/ha\"\n",
        )
        .unwrap()
    }

    #[test]
    fn adopts_once_where_home_ran() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("home");
        std::fs::create_dir_all(&dir).unwrap();
        let src = Source::App(t.path().join("home.toml"));
        // A fresh install: the log is there but empty (just opened).
        std::fs::write(dir.join("service.log"), "").unwrap();
        assert!(!used_before(&dir));
        adopt_at_start(&dir, &cfg(), &src, used_before(&dir));
        let s = store::read(&core::file(&dir)).unwrap();
        assert!(s.adopted && s.added.is_empty(), "stays managed by config");

        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("home");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("service.log"), "home: service 1 on …\n").unwrap();
        assert!(used_before(&dir));
        adopt_at_start(&dir, &cfg(), &src, true);
        let s = store::read(&core::file(&dir)).unwrap();
        let a = s.find("flat").unwrap();
        assert!(a.adopted);
        assert_eq!(a.fields["url"], "https://ha.example");
        assert_eq!(a.fields["token_file"], "/run/secrets/ha");
        // The config no longer declares it: it carries on from the app.
        let e = core::effective(&Config::default(), &s);
        assert_eq!(e.name, "flat");
        assert_eq!(e.token_file.as_deref(), Some(Path::new("/run/secrets/ha")));
        // Never again.
        std::fs::write(core::file(&dir), "{\"version\":1,\"adopted\":true}").unwrap();
        adopt_at_start(&dir, &cfg(), &src, true);
        assert!(store::read(&core::file(&dir)).unwrap().added.is_empty());
    }

    /// home-manager replaced home.toml before adoption ran.
    #[test]
    fn a_lost_account_comes_back_from_the_hm_backup() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("home");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("service.log"), "home: service 1\n").unwrap();
        std::fs::write(core::file(&dir), "{\"version\":1,\"adopted\":true}").unwrap();
        std::fs::write(t.path().join("home.toml"), "area = \"bedroom\"\n").unwrap();
        std::fs::write(
            t.path().join("home.toml.hm-backup"),
            "url = \"https://ha.example\"\narea = \"bedroom\"\n",
        )
        .unwrap();
        let src = Source::App(t.path().join("home.toml"));
        let c = spectra_home_core::config::load(&src).unwrap();
        adopt_at_start(&dir, &c, &src, used_before(&dir));
        let s = store::read(&core::file(&dir)).unwrap();
        let a = s.find("default").unwrap();
        assert!(a.adopted && s.restored);
        assert_eq!(
            core::effective(&c, &s).url.as_deref(),
            Some("https://ha.example")
        );
    }

    #[test]
    fn the_window_counts_as_used() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("home");
        assert!(!used_before(&dir));
        std::fs::write(t.path().join("home-window.json"), "{}").unwrap();
        assert!(used_before(&dir));
    }
}
