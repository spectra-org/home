//! Home's accounts: those added in the app live in
//! `<state>/home/accounts.json` (the accounts kit's store); the config's
//! `url` / `name` / `token_file` / `token_command` (home.toml or `[home]`)
//! make one account managed by the config (its fields locked). `effective`
//! is the config the service runs with: the first account (account
//! switching is not built: the others wait in the list).

use std::path::{Path, PathBuf};

use serde_json::Value;
use spectra_accounts::{Account, Declared, Fields, Store, merge, store};

use crate::config::{Config, Source, check_url, valid_name};

/// The app's name for the kit (log lines, keyring keys `home/<name>`).
pub const APP: &str = "home";
/// The only kind.
pub const KIND: &str = "homeassistant";

pub fn file(dir: &Path) -> PathBuf {
    dir.join(store::FILE)
}

/// The config's account as the kit sees it: none without a `url`.
pub fn declared(c: &Config) -> Vec<Declared> {
    let Some(url) = c.url.clone() else {
        return Vec::new();
    };
    let mut fields = Fields::new();
    fields.insert("url".into(), Value::String(url));
    if let Some(f) = &c.token_file {
        fields.insert(
            "token_file".into(),
            Value::String(f.to_string_lossy().into()),
        );
    }
    if let Some(cmd) = &c.token_command {
        fields.insert("token_command".into(), Value::String(cmd.clone()));
    }
    vec![Declared {
        name: c.name.clone(),
        kind: KIND.into(),
        fields,
    }]
}

/// Every account, merged (the config's first, locked; then the app's).
pub fn merged(c: &Config, s: &Store) -> Vec<Account> {
    merge(&declared(c), s)
}

/// Whether the service can use it: a valid name and address.
pub fn usable(a: &Account) -> bool {
    valid_name(&a.name) && a.str("url").is_some_and(|u| check_url(u).is_ok())
}

/// The account the service uses: the first usable one.
pub fn active(list: &[Account]) -> Option<&Account> {
    list.iter().find(|a| usable(a))
}

/// The config with the active account's address and token source. An app
/// account that is not valid (a hand-edited file) is skipped with a log
/// line. Accounts added in the app turn home on unless the config says
/// `enable` itself.
pub fn effective(c: &Config, s: &Store) -> Config {
    let mut out = c.clone();
    let list = merged(c, s);
    for a in list.iter().filter(|a| !usable(a)) {
        eprintln!(
            "home: account {:?} in accounts.json is not valid; left out",
            a.name
        );
    }
    match active(&list) {
        Some(a) => {
            out.name = a.name.clone();
            out.url = a.str("url").map(Into::into);
            out.token_file = a.str("token_file").map(Into::into);
            out.token_command = a.str("token_command").map(Into::into);
        }
        None => out.url = None,
    }
    if !c.enable_set && !s.added.is_empty() {
        out.enable = true;
    }
    out
}

/// `effective` with the app's accounts read from the state dir (no dir, a
/// missing or broken file: the config's alone), for a client (Spectra's
/// daemon) that asks whether home is wanted.
pub fn effective_in(c: &Config, dir: Option<&Path>) -> Config {
    match dir.map(file) {
        Some(f) => effective(c, &store::read(&f).unwrap_or_default()),
        None => c.clone(),
    }
}

/// The file that manages the config's account, for the lock's words.
pub fn managed_by(src: &Source) -> String {
    match src {
        Source::App(p) => p
            .file_name()
            .map_or("home.toml".into(), |n| n.to_string_lossy().into_owned()),
        Source::Spectra(_) => "config.toml".into(),
        Source::Default => String::new(),
    }
}

/// How it signs in: `file` (a token file or command: not from the app),
/// else `browser` (HA's sign-in, or a pasted token).
pub fn auth_of(a: &Account) -> &'static str {
    if a.str("token_file").is_some() || a.str("token_command").is_some() {
        "file"
    } else {
        "browser"
    }
}

#[cfg(test)]
mod tests;
