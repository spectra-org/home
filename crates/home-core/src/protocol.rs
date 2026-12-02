//! The service protocol: line JSON over the service's Unix socket
//! (`paths::socket`), every message an object with a `type`. See
//! docs/protocol.md, "Home service".

use serde::{Deserialize, Serialize};

use crate::model::{HomeAccountForm, HomeAction, HomeInfo};

/// Bumped on any change a peer of another version could misread.
pub const VERSION: u32 = 1;

/// Client → service.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Optional; `client` names it in the log ("shell", "spectra", "cli").
    Hello {
        #[serde(default)]
        client: String,
    },
    /// Act on an entity of the room; no reply (the state follows), a
    /// failure comes back as `home_failed` to the asker.
    Home(HomeAction),
    /// From a host (the Spectra daemon): the modes on now (`gaming`,
    /// `sharing`, `locked`). `[react]` runs on their changes and
    /// `[modes]` hides while one is on. Kept until a host says otherwise.
    Host { modes: Vec<String> },
    /// The dashboard this client shows now (`id`; none: none). While any
    /// client shows one, HA renders its template cards; a client that
    /// goes away shows none.
    Dashboard {
        #[serde(default)]
        id: Option<String>,
    },
    /// The computer's room for the account in use (an HA area id or
    /// name), kept in the app's state (121); `null`: back to the
    /// config's `area`. No reply: the state follows.
    Area {
        #[serde(default)]
        area: Option<String>,
    },
    /// Open the overview (the "Spectra Home" launcher entry,
    /// `spectra-home open`): passed on as `open` to every app client (the
    /// shell); the asker gets `opened` with how many there were.
    Open,
    /// Stop the service.
    Quit,
    /// The accounts page (each answered `home_done`, to the asker
    /// only; what they start shows in `state.home.signin` / `check`).
    /// Add an account: its sign-in starts (HA's in the browser, or the
    /// pasted token checked), then it is kept.
    AccountAdd {
        #[serde(default)]
        req: String,
        form: HomeAccountForm,
    },
    /// Test a form's server (nothing saved), or an account's.
    AccountTest {
        #[serde(default)]
        req: String,
        #[serde(default)]
        account: Option<String>,
        #[serde(default)]
        form: Option<HomeAccountForm>,
    },
    /// Sign an account in (again): "Sign in needed", "Sign in again".
    AccountLogin {
        #[serde(default)]
        req: String,
        account: String,
        #[serde(default)]
        form: Option<HomeAccountForm>,
    },
    /// An answer to the running sign-in: a pasted `address`, a `code`, a
    /// `secret` for `field`.
    AccountAnswer {
        #[serde(default)]
        req: String,
        #[serde(default)]
        address: Option<String>,
        #[serde(default)]
        code: Option<String>,
        #[serde(default)]
        field: Option<String>,
        #[serde(default)]
        secret: Option<String>,
    },
    AccountCancel {
        #[serde(default)]
        req: String,
    },
    /// Removes its token from the keyring ("Sign out").
    AccountLogout {
        #[serde(default)]
        req: String,
        account: String,
    },
    /// Removes an account added in the app (and its token); a config one:
    /// `in_config`.
    AccountRemove {
        #[serde(default)]
        req: String,
        account: String,
    },
}

impl ClientMsg {
    /// One of the accounts page's requests.
    pub fn is_account(&self) -> bool {
        matches!(
            self,
            Self::AccountAdd { .. }
                | Self::AccountTest { .. }
                | Self::AccountLogin { .. }
                | Self::AccountAnswer { .. }
                | Self::AccountCancel { .. }
                | Self::AccountLogout { .. }
                | Self::AccountRemove { .. }
        )
    }
}

/// Service → client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// First on every connection. `build`: which executable runs it.
    Hello {
        version: u32,
        pid: u32,
        #[serde(default)]
        build: String,
        /// The real executable: another install (store path, dev
        /// checkout) differs; see `spectra_build`.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        exe: String,
    },
    /// The whole home state, on connect and on every change.
    State { home: Box<HomeInfo> },
    /// An action asked by this client failed in Home Assistant.
    HomeFailed { entity: String, error: String },
    /// The answer to an `account_*` request: started or done (`ok`),
    /// else why not (`error`: a kind).
    HomeDone {
        req: String,
        ok: bool,
        #[serde(default)]
        error: Option<String>,
    },
    /// An app client (the shell): open the overview (asked by `open`).
    Open,
    /// The answer to `open`: how many app clients were told (0: no shell
    /// runs, nothing opens).
    Opened { apps: usize },
    /// The service stops because someone asked: clients don't start it
    /// again on their own.
    Bye,
}

pub fn line<T: Serialize>(m: &T) -> String {
    let mut s = serde_json::to_string(m).unwrap_or_default();
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_shapes() {
        let m: ClientMsg = serde_json::from_str(
            r#"{"type":"home","action":"select","entity":"select.scene","value":"Gaming"}"#,
        )
        .unwrap();
        assert_eq!(
            m,
            ClientMsg::Home(HomeAction::Select {
                entity: "select.scene".into(),
                value: "Gaming".into()
            })
        );
        assert_eq!(
            line(&ClientMsg::Host {
                modes: vec!["sharing".into()]
            }),
            "{\"type\":\"host\",\"modes\":[\"sharing\"]}\n"
        );
        assert_eq!(
            serde_json::from_str::<ClientMsg>(r#"{"type":"quit"}"#).unwrap(),
            ClientMsg::Quit
        );
        assert_eq!(
            serde_json::from_str::<ClientMsg>(r#"{"type":"dashboard","id":"garden"}"#).unwrap(),
            ClientMsg::Dashboard {
                id: Some("garden".into())
            }
        );
        assert_eq!(
            serde_json::from_str::<ClientMsg>(r#"{"type":"dashboard"}"#).unwrap(),
            ClientMsg::Dashboard { id: None }
        );
        assert_eq!(
            serde_json::from_str::<ClientMsg>(r#"{"type":"area","area":"office"}"#).unwrap(),
            ClientMsg::Area {
                area: Some("office".into())
            }
        );
        assert_eq!(
            serde_json::from_str::<ClientMsg>(r#"{"type":"area"}"#).unwrap(),
            ClientMsg::Area { area: None }
        );
        let s = line(&ServerMsg::State {
            home: Box::default(),
        });
        assert!(
            s.starts_with("{\"type\":\"state\",\"home\":{\"enable\":false"),
            "{s}"
        );
        assert_eq!(
            line(&ServerMsg::HomeFailed {
                entity: "light.x".into(),
                error: "unavailable".into()
            }),
            "{\"type\":\"home_failed\",\"entity\":\"light.x\",\"error\":\"unavailable\"}\n"
        );
        assert_eq!(line(&ServerMsg::Bye), "{\"type\":\"bye\"}\n");
        assert_eq!(
            serde_json::from_str::<ClientMsg>(r#"{"type":"open"}"#).unwrap(),
            ClientMsg::Open
        );
        assert_eq!(line(&ServerMsg::Open), "{\"type\":\"open\"}\n");
        assert_eq!(
            line(&ServerMsg::Opened { apps: 1 }),
            "{\"type\":\"opened\",\"apps\":1}\n"
        );
        assert!(serde_json::from_str::<ClientMsg>(r#"{"type":"dance"}"#).is_err());
    }
}
