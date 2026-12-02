//! The state the clients read (106): the run loop's (`HomeInfo`) with the
//! accounts side's part (`accounts::compose`), sent on when either changes.

use spectra_home_core::model::HomeInfo;
use spectra_rt::sync::watch;

use crate::accounts::{AccountsState, compose};

/// Composes `from_loop` and `accounts` into `out` until both are gone.
pub async fn feed(
    mut from_loop: watch::Receiver<HomeInfo>,
    mut accounts: watch::Receiver<AccountsState>,
    out: watch::Sender<HomeInfo>,
) {
    loop {
        let i = compose(
            &from_loop.borrow_and_update(),
            &accounts.borrow_and_update(),
        );
        out.send_if_modified(|old| {
            let changed = *old != i;
            if changed {
                *old = i;
            }
            changed
        });
        let alive = spectra_rt::select! {
            r = from_loop.changed() => r.is_ok(),
            r = accounts.changed() => r.is_ok(),
        };
        if !alive {
            return;
        }
    }
}
