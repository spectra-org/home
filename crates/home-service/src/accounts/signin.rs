//! Home Assistant's sign-ins for the app, behind the kit's
//! `LoginFlow`: `Browser` runs HA's OAuth in the browser (the loopback
//! listener of `spectra-home login`), then makes a long-lived token
//! "Spectra (<host>)" and ends the short session; `Token` checks a pasted
//! long-lived token. Either way the token goes to the keyring (the kit's
//! `keep`) and what answered comes back ("Home Assistant 2026.11.0").

use spectra_accounts::flow::{FlowError, Form, Io, LoginFlow, Method, SignedIn, Step};
use spectra_rt::BoxFuture;

use crate::homeassistant::login as ha;

/// A login error as a kind the page words (never server text).
pub fn kind(e: &anyhow::Error) -> &'static str {
    let t = format!("{e:#}");
    if t.contains("token refused") {
        "auth"
    } else if t.contains("login refused") {
        "denied"
    } else if t.contains("within 5 minutes") {
        "timed_out"
    } else if t.contains("unreachable") || t.contains("TLS") || t.contains("Connection") {
        "network"
    } else {
        "server"
    }
}

fn url(form: &Form) -> Result<String, FlowError> {
    let u = form.field("url").ok_or(FlowError("empty"))?;
    spectra_home_core::config::check_url(u).map_err(|_| FlowError("bad_url"))?;
    Ok(u.trim_end_matches('/').to_string())
}

/// Checks `token` with HA: what answered.
async fn checked(base: &str, token: String) -> Result<SignedIn, FlowError> {
    let c = ha::check(base, &token)
        .await
        .map_err(|e| FlowError(kind(&e)))?;
    Ok(SignedIn {
        secrets: vec![(None, token)],
        fields: Default::default(),
        server: Some(match c.version {
            Some(v) => format!("Home Assistant {v}"),
            None => "Home Assistant".into(),
        }),
    })
}

/// A pasted long-lived token (HA: Profile → Security).
pub struct Token;

impl LoginFlow for Token {
    fn methods(&self) -> Vec<Method> {
        vec![Method::Token]
    }

    fn run<'a>(&'a self, form: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>> {
        Box::pin(async move {
            io.show(Step::Checking);
            let base = url(&form)?;
            let token = form.secret("token").ok_or(FlowError("empty"))?.trim();
            checked(&base, token.to_string()).await
        })
    }
}

/// HA's sign-in in the browser; `client`: the long-lived token's name.
pub struct Browser {
    pub client: String,
}

impl LoginFlow for Browser {
    fn methods(&self) -> Vec<Method> {
        vec![Method::Browser]
    }

    fn run<'a>(&'a self, form: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>> {
        Box::pin(async move {
            io.show(Step::Checking);
            let base = url(&form)?;
            let pending = ha::start(&base).await.map_err(|e| FlowError(kind(&e)))?;
            io.show(Step::Browser {
                url: pending.url.clone(),
                redirect: None,
                paste: false,
            });
            // Cancel (or the app gone) while the browser is out.
            let cancelled = async {
                loop {
                    if let Err(e) = io.next().await {
                        return e;
                    }
                }
            };
            let tokens = spectra_rt::select! {
                t = pending.finish() => t.map_err(|e| FlowError(kind(&e)))?,
                e = cancelled => return Err(e),
            };
            io.show(Step::Checking);
            let long = ha::long_lived(&base, &tokens.access, &self.client)
                .await
                .map_err(|e| FlowError(kind(&e)))?;
            let _ = ha::revoke(&base, &tokens.refresh).await;
            checked(&base, long).await
        })
    }
}

/// "Spectra (<this computer>)", the long-lived token's name in HA.
pub fn client_name() -> String {
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    format!("Spectra ({host})")
}
