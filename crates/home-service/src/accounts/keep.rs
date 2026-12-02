//! A finished sign-in: the token to the keyring (`home/<name>`) and a new
//! account to accounts.json (the kit's `keep`), then the service reconnects
//! with it.

use spectra_accounts::Login;
use spectra_accounts::flow::run::keep;
use spectra_accounts::flow::{FlowError, SignedIn, Step};
use spectra_home_core::accounts::{self as core, APP};

use super::actor::{Actor, Pending};

impl Actor {
    pub(super) async fn on_done(&mut self, round: u64, r: Result<SignedIn, FlowError>) {
        let Some(running) = self.running.take_if(|x| x.round == round) else {
            return;
        };
        let name = running.form.name.clone();
        let kept = match r {
            Err(e) => Err(e.0),
            Ok(signed) => {
                // The name first: a config account of that name may have come.
                let add = match running.pending {
                    Pending::Add(a) if self.find(&a.name).is_some() => Err("taken"),
                    Pending::Add(a) => Ok(Some(a)),
                    Pending::Again => Ok(None),
                };
                let file = core::file(&self.ctx.dir);
                match add {
                    Ok(add) => keep(APP, &file, &self.ctx.secrets, &running.form, &signed, add)
                        .await
                        .map(|()| signed.server),
                    Err(e) => Err(e),
                }
            }
        };
        let step = match kept {
            Ok(server) => {
                eprintln!("home: {name} signed in");
                self.reload().await;
                self.logins.insert(name.clone(), Login::Ok);
                (self.ctx.changed)();
                Step::Done { server }
            }
            Err(kind) => {
                eprintln!("home: sign-in of {name} failed: {kind}");
                Step::Error { kind: kind.into() }
            }
        };
        if let Some(v) = &mut self.signin {
            v.apply(&step);
        }
    }
}
