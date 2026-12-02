//! `spectra-home login|logout`: a long-lived HA token into the keyring
//! (`home/<name>`); the account goes to the app's accounts
//! (`<state>/home/accounts.json`). One the config declares stays the
//! config's (only the keyring changes). Never writes the config.

use std::path::Path;
use std::sync::Arc;

use spectra_accounts::store::{self, Stored};
use spectra_home_core::accounts::{self, KIND};
use spectra_home_core::config::{self, Config, check_url, key, valid_name};
use spectra_home_core::paths;
use spectra_secret::SecretStore;

use crate::accounts::signin::client_name;
use crate::homeassistant::login as ha;
use spectra_servicekit::prompt::prompt;

fn keyring() -> Arc<dyn SecretStore> {
    Arc::new(spectra_secret::Keyring::session("Spectra home"))
}

fn open(url: &str) -> std::io::Result<()> {
    eprintln!("Opening the browser to sign in …\n(if it does not open: {url})");
    std::process::Command::new("xdg-open")
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
}

/// Where a login's account went.
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    /// The config declares it: managed there, only the keyring changed.
    Config,
    /// The app had it already: signed in again.
    Again,
    /// Added to the app's accounts.
    Added,
}

/// Keeps a login's account in the app's file.
pub fn keep(dir: &Path, cfg: &Config, name: &str, url: &str) -> std::io::Result<Kept> {
    if accounts::declared(cfg).iter().any(|d| d.name == name) {
        return Ok(Kept::Config);
    }
    store::edit(&accounts::file(dir), |s| {
        if s.find(name).is_some() {
            return Kept::Again;
        }
        let mut fields = spectra_accounts::Fields::new();
        fields.insert("url".into(), url.into());
        let _ = s.add(Stored {
            name: name.into(),
            kind: KIND.into(),
            adopted: false,
            fields,
        });
        Kept::Added
    })
}

pub async fn login(url: &str, name: &str, paste: bool) -> anyhow::Result<()> {
    let base = url.trim_end_matches('/');
    check_url(base).map_err(anyhow::Error::msg)?;
    if !valid_name(name) {
        anyhow::bail!("--name: lower-case letters, digits, - and _");
    }
    let dir = super::state_dir()?;
    let src = config::source(&paths::env);
    let cfg = config::load(&src)?;
    let token = if paste {
        let t = prompt("Long-lived token (HA: Profile → Security): ", true)?;
        t.trim().to_string()
    } else {
        let t = ha::browser_login(base, open).await?;
        let client = client_name();
        let long = ha::long_lived(base, &t.access, &client).await?;
        let _ = ha::revoke(base, &t.refresh).await;
        eprintln!("Created token {client:?} (10 years; revoke it in HA: Profile → Security).");
        long
    };
    let c = ha::check(base, &token).await?;
    if let Some(u) = &c.user {
        eprintln!("Signed in as {u}.");
    }
    spectra_secret::store_new(keyring().as_ref(), &key(name), &token)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    eprintln!("Stored in the keyring as {}.", key(name));
    match keep(&dir, &cfg, name, base)? {
        Kept::Config => println!(
            "\"{name}\" is managed by {}; nothing else changed.",
            accounts::managed_by(&src)
        ),
        Kept::Again => println!("\"{name}\" was in the home app already: signed in again."),
        Kept::Added => println!(
            "Added \"{name}\" to the home app ({}); the service picks it up by itself.",
            accounts::file(&dir).display()
        ),
    }
    if cfg.area.is_none() {
        let areas: Vec<_> = c.areas.iter().map(|a| a.id.as_str()).collect();
        println!("Areas: {} (set `area` in home.toml)", areas.join(", "));
    }
    Ok(())
}

pub async fn logout(name: &str) -> anyhow::Result<()> {
    let had = keyring()
        .delete(&key(name))
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    if had {
        println!(
            "Deleted {} from the keyring; revoke the token in HA: Profile → Security.",
            key(name)
        );
    } else {
        println!("No token {} in the keyring.", key(name));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_home_core::config::parse_home_toml;

    #[test]
    fn a_login_lands_in_the_app_unless_the_config_has_it() {
        let t = tempfile::tempdir().unwrap();
        let cfg = parse_home_toml("url = \"https://ha.example\"\nname = \"flat\"\n").unwrap();
        assert_eq!(
            keep(t.path(), &cfg, "flat", "https://ha.example").unwrap(),
            Kept::Config
        );
        assert!(!accounts::file(t.path()).exists(), "nothing written");
        assert_eq!(
            keep(t.path(), &cfg, "cabin", "https://cabin.example").unwrap(),
            Kept::Added
        );
        assert_eq!(
            keep(t.path(), &cfg, "cabin", "https://cabin.example").unwrap(),
            Kept::Again
        );
        let s = store::read(&accounts::file(t.path())).unwrap();
        assert_eq!(
            s.find("cabin").unwrap().fields["url"],
            "https://cabin.example"
        );
        // No url in the config: no config account, the login is the app's.
        let none = Config::default();
        assert_eq!(
            keep(t.path(), &none, "flat", "https://ha.example").unwrap(),
            Kept::Added
        );
    }
}
