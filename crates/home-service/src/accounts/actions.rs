//! The accounts page's actions, each answered `home_done`: add (its
//! sign-in starts), test, sign in (again), answer, cancel, sign out,
//! remove. A finished sign-in keeps the token in the keyring and a new
//! account in accounts.json (`keep`); nothing ever goes to the config.

use std::sync::Arc;

use spectra_accounts::check::ConnectionTest;
use spectra_accounts::flow::{Form, Input, LoginFlow};
use spectra_accounts::secret::{SecretRef, sign_out};
use spectra_accounts::store::{self, Stored};
use spectra_accounts::{Fields, Login, Source as From};
use spectra_home_core::accounts::{self as core, APP, KIND};
use spectra_home_core::config::{check_url, valid_name};
use spectra_home_core::model::{HomeAccountForm, HomeCheck};
use spectra_home_core::protocol::{ClientMsg, ServerMsg};
use spectra_rt::sync::mpsc::UnboundedSender;

use super::actor::{Actor, Msg, Pending};
use super::signin::{Browser, Token};
use super::test::HaTest;

type Res = Result<(), &'static str>;

/// The address as kept: trimmed, no trailing slash.
fn clean(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

/// The kit's form from the page's.
fn kit_form(f: &HomeAccountForm, name: &str, url: &str) -> Form {
    let mut k = Form {
        kind: KIND.into(),
        name: name.into(),
        ..Default::default()
    };
    k.fields.insert("url".into(), url.into());
    if let Some(t) = f.token.as_deref().filter(|t| !t.trim().is_empty()) {
        k.secrets.insert("token".into(), t.trim().into());
    }
    k
}

impl Actor {
    pub(super) async fn on_request(&mut self, m: ClientMsg, out: &UnboundedSender<ServerMsg>) {
        let (req, r) = match m {
            ClientMsg::AccountAdd { req, form } => (req, self.add(&form)),
            ClientMsg::AccountTest { req, account, form } => (req, self.test(account, form).await),
            ClientMsg::AccountLogin { req, account, form } => (req, self.login(&account, form)),
            ClientMsg::AccountAnswer {
                req,
                address,
                code,
                field,
                secret,
            } => {
                let i = match (address, code, field.zip(secret)) {
                    (Some(a), _, _) => Some(Input::Paste(a)),
                    (_, Some(c), _) => Some(Input::Code(c)),
                    (_, _, Some((field, value))) => Some(Input::Secret { field, value }),
                    _ => None,
                };
                let r = match (&self.running, i) {
                    (Some(x), Some(i)) => x.run.answer(i).then_some(()).ok_or("bad_request"),
                    _ => Err("bad_request"),
                };
                (req, r)
            }
            ClientMsg::AccountCancel { req } => {
                // Dropping the run cancels it.
                self.running = None;
                self.signin = None;
                (req, Ok(()))
            }
            ClientMsg::AccountLogout { req, account } => (req, self.logout(&account).await),
            ClientMsg::AccountRemove { req, account } => (req, self.remove(&account).await),
            _ => return,
        };
        let _ = out.send(ServerMsg::HomeDone {
            req,
            ok: r.is_ok(),
            error: r.err().map(Into::into),
        });
    }

    /// The flow for a form's `method`: `browser` (default) or `token`.
    fn flow(&self, f: &HomeAccountForm) -> Result<Arc<dyn LoginFlow>, &'static str> {
        match f.method.as_str() {
            "" | "browser" => Ok(Arc::new(Browser {
                client: self.ctx.client.clone(),
            })),
            "token" if f.token.as_deref().is_some_and(|t| !t.trim().is_empty()) => {
                Ok(Arc::new(Token))
            }
            "token" => Err("empty"),
            _ => Err("bad_method"),
        }
    }

    fn add(&mut self, f: &HomeAccountForm) -> Res {
        if !(f.kind.is_empty() || f.kind == KIND) {
            return Err("bad_kind");
        }
        let name = f.name.trim();
        if !valid_name(name) {
            return Err("bad_name");
        }
        if self.find(name).is_some() {
            return Err("taken");
        }
        let url = clean(&f.url);
        check_url(&url).map_err(|_| "bad_url")?;
        let flow = self.flow(f)?;
        let mut fields = Fields::new();
        fields.insert("url".into(), url.clone().into());
        let stored = Stored {
            name: name.into(),
            kind: KIND.into(),
            adopted: false,
            fields,
        };
        self.start(flow, kit_form(f, name, &url), Pending::Add(stored));
        Ok(())
    }

    fn login(&mut self, name: &str, f: Option<HomeAccountForm>) -> Res {
        let a = self.find(name).ok_or("not_found")?;
        if core::auth_of(a) == "file" {
            return Err("not_keyring");
        }
        let url = a.str("url").ok_or("bad_url")?.to_string();
        let f = f.unwrap_or_default();
        let flow = self.flow(&f)?;
        self.start(flow, kit_form(&f, name, &url), Pending::Again);
        Ok(())
    }

    async fn test(&mut self, account: Option<String>, f: Option<HomeAccountForm>) -> Res {
        let form = match (account, f) {
            (_, Some(f)) => kit_form(&f, f.name.trim(), &clean(&f.url)),
            (Some(name), None) => {
                let a = self.find(&name).ok_or("not_found")?.clone();
                let mut k = kit_form(
                    &HomeAccountForm::default(),
                    &name,
                    a.str("url").unwrap_or_default(),
                );
                let r = SecretRef::of(APP, &a, "token", None);
                if let Ok(t) = r.resolve(&self.ctx.secrets).await {
                    k.secrets.insert("token".into(), t);
                }
                k
            }
            (None, None) => return Err("bad_request"),
        };
        self.check_round += 1;
        let round = self.check_round;
        self.check = Some(HomeCheck {
            account: form.name.clone(),
            step: "checking".into(),
            ..Default::default()
        });
        let tx = self.tx.clone();
        spectra_rt::spawn(async move {
            let o = HaTest.test(&form).await;
            let _ = tx.send(Msg::Checked(round, o.view(&form.name)));
        });
        Ok(())
    }

    async fn logout(&mut self, name: &str) -> Res {
        let a = self.find(name).ok_or("not_found")?;
        if core::auth_of(a) == "file" {
            return Err("not_keyring");
        }
        sign_out(&self.ctx.secrets, APP, name, &[])
            .await
            .map_err(|_| "keyring")?;
        eprintln!("home: {name} signed out");
        self.logins.insert(name.into(), Login::Needed);
        (self.ctx.changed)();
        Ok(())
    }

    async fn remove(&mut self, name: &str) -> Res {
        let a = self.find(name).ok_or("not_found")?;
        if a.source == From::Config {
            return Err("in_config");
        }
        let file = core::file(&self.ctx.dir);
        store::edit(&file, |s| s.remove(name)).map_err(|_| "store")?;
        let _ = sign_out(&self.ctx.secrets, APP, name, &[]).await;
        eprintln!("home: {name} removed");
        self.reload().await;
        (self.ctx.changed)();
        Ok(())
    }
}
