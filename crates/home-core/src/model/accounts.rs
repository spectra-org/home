//! The accounts page's part of `state.home` (the accounts kit's wire
//! shapes): every account (`HomeAccountInfo`), the running sign-in
//! (`HomeSignIn`) and the last connection test (`HomeCheck`). Never a token.

use std::fmt;

use serde::{Deserialize, Serialize};

pub use spectra_accounts::wire::{CheckView as HomeCheck, SignInView as HomeSignIn};

use super::HomeInfo;

/// One account as the accounts page shows it (the kit's `AccountView`
/// fields, plus `adopted` and `active`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeAccountInfo {
    pub name: String,
    /// `homeassistant`.
    pub kind: String,
    /// Home Assistant's address and its host (empty for the daemon).
    pub url: String,
    pub host: String,
    /// `config` (managed by it, locked) or `app`.
    pub source: String,
    pub locked: Vec<String>,
    /// "home.toml" or "config.toml" for a config account.
    pub managed_by: String,
    /// Moved from the config into the app once.
    pub adopted: bool,
    /// `ok`, `needed` ("Sign in needed") or `expired` (refused).
    pub login: String,
    /// `connecting`, `ok`, `offline`, `error` or `off` (home off, or not
    /// the account in use).
    pub status: String,
    /// With `error`: a kind (`auth`, `keyring`, …).
    pub error: Option<String>,
    /// `browser` (HA's sign-in or a pasted token, in the keyring) or `file`
    /// (`token_file` / `token_command`: the app can't sign it in or out).
    pub auth: String,
    /// The account the service uses (the first usable one).
    pub active: bool,
}

/// What the add steps (or Sign in again) send. `method`: `browser` (HA's
/// sign-in; a long-lived token is made) or `token` (a pasted long-lived
/// token in `token`). `Debug` leaves out the token.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeAccountForm {
    pub kind: String,
    pub name: String,
    pub url: String,
    pub method: String,
    pub token: Option<String>,
}

impl fmt::Debug for HomeAccountForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HomeAccountForm")
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("url", &self.url)
            .field("method", &self.method)
            .field("token", &self.token.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

impl HomeInfo {
    /// For a host (Spectra's daemon): no addresses, no sign-in, no test.
    pub fn for_host(mut self) -> Self {
        for a in &mut self.accounts {
            a.url.clear();
            a.host.clear();
        }
        self.signin = None;
        self.check = None;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_hides_its_token() {
        let f: HomeAccountForm = serde_json::from_str(
            r#"{"kind":"homeassistant","name":"flat","url":"https://x","method":"token","token":"llat-secret"}"#,
        )
        .unwrap();
        assert_eq!(f.token.as_deref(), Some("llat-secret"));
        let d = format!("{f:?}");
        assert!(!d.contains("llat-secret") && d.contains("<hidden>"), "{d}");
    }

    #[test]
    fn a_host_gets_no_addresses() {
        let mut i = HomeInfo::default();
        i.accounts.push(HomeAccountInfo {
            name: "flat".into(),
            url: "https://ha.example".into(),
            host: "ha.example".into(),
            ..Default::default()
        });
        i.signin = Some(HomeSignIn::default());
        i.check = Some(HomeCheck::default());
        let h = i.for_host();
        assert_eq!(h.accounts[0].name, "flat");
        assert!(h.accounts[0].url.is_empty() && h.accounts[0].host.is_empty());
        assert!(h.signin.is_none() && h.check.is_none());
    }
}
