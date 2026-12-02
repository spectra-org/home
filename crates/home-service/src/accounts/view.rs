//! `state.home` with the accounts page's part: the run loop's state
//! (the connection of the account in use) with what the accounts side
//! knows (every account, source, lock, sign-in), the running sign-in and
//! the last test. The account in use gets the loop's status; the others
//! are `off` (not used now).

use spectra_home_core::model::{HomeAccountInfo, HomeCheck, HomeInfo, HomeSignIn};

/// What the accounts side publishes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccountsState {
    /// In order (the config's first); no status yet.
    pub accounts: Vec<HomeAccountInfo>,
    pub signin: Option<HomeSignIn>,
    pub check: Option<HomeCheck>,
}

/// The account in use: the loop's status in the kit's words, with the
/// error kind and what it says about the sign-in.
fn status(a: &mut HomeAccountInfo, info: &HomeInfo) {
    let (status, error) = match info.status.as_str() {
        "off" | "no_url" => ("off", None),
        "connecting" => ("connecting", None),
        // Waiting for the keyring to unlock: quiet.
        "keyring" => ("keyring", None),
        "ok" | "no_area" => ("ok", None),
        "away" => ("offline", None),
        "auth" => {
            a.login = "expired".into();
            ("error", Some("auth"))
        }
        "no_token" if a.login == "needed" => ("error", Some("needed")),
        "no_token" if a.auth == "file" => ("error", Some("token_file")),
        "no_token" => ("error", Some("keyring")),
        _ => ("error", Some("server")),
    };
    a.status = status.into();
    a.error = error.map(Into::into);
}

pub fn compose(info: &HomeInfo, acc: &AccountsState) -> HomeInfo {
    let mut out = info.clone();
    out.accounts = acc
        .accounts
        .iter()
        .map(|m| {
            let mut a = m.clone();
            if a.active && info.enable {
                status(&mut a, info);
            } else {
                a.status = "off".into();
                a.error = None;
            }
            a
        })
        .collect();
    out.signin = acc.signin.clone();
    out.check = acc.check.clone();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(name: &str, active: bool, login: &str) -> HomeAccountInfo {
        HomeAccountInfo {
            name: name.into(),
            kind: "homeassistant".into(),
            url: "https://ha.example".into(),
            host: "ha.example".into(),
            source: "config".into(),
            locked: vec!["name".into(), "kind".into(), "url".into()],
            managed_by: "home.toml".into(),
            login: login.into(),
            auth: "browser".into(),
            active,
            ..Default::default()
        }
    }

    fn info(status: &str) -> HomeInfo {
        HomeInfo {
            enable: true,
            status: status.into(),
            ..Default::default()
        }
    }

    #[test]
    fn the_account_in_use_gets_the_loop_status() {
        let acc = AccountsState {
            accounts: vec![meta("flat", true, "ok"), meta("cabin", false, "ok")],
            ..Default::default()
        };
        let i = compose(&info("ok"), &acc);
        assert_eq!(i.accounts[0].status, "ok");
        assert_eq!(i.accounts[1].status, "off", "not used now");
        let i = compose(&info("away"), &acc);
        assert_eq!(i.accounts[0].status, "offline");
        let i = compose(&info("auth"), &acc);
        assert_eq!(
            (i.accounts[0].status.as_str(), i.accounts[0].login.as_str()),
            ("error", "expired")
        );
        assert_eq!(i.accounts[0].error.as_deref(), Some("auth"));
        let mut off = info("ok");
        off.enable = false;
        assert_eq!(compose(&off, &acc).accounts[0].status, "off");
    }

    #[test]
    fn sign_in_needed_on_a_fresh_install() {
        let acc = AccountsState {
            accounts: vec![meta("flat", true, "needed")],
            signin: Some(HomeSignIn {
                account: "flat".into(),
                step: "browser".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let i = compose(&info("no_token"), &acc);
        assert_eq!(i.accounts[0].login, "needed");
        assert_eq!(i.accounts[0].error.as_deref(), Some("needed"));
        assert_eq!(i.signin.unwrap().step, "browser");
    }
}
