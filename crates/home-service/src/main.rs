//! `spectra-home` (088): see `cli::USAGE`.

use std::sync::Arc;

use spectra_home::cli::{self, Cmd};
use spectra_home::{homeassistant, run, service};
use spectra_home_core::{config, paths};

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = cli::parse(args).and_then(|cmd| {
        spectra_rt::block_on(async move {
            match cmd {
                Cmd::Serve => serve().await,
                other => cli::run(other).await,
            }
        })
    });
    match r {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("spectra-home: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn serve() -> anyhow::Result<()> {
    let secrets: Arc<dyn spectra_secret::SecretStore> =
        Arc::new(spectra_secret::Keyring::session("Spectra home"));
    let provider: Arc<dyn spectra_home::HomeProvider> = Arc::new(homeassistant::HaProvider);
    service::serve(service::Opts {
        socket: cli::socket()?,
        deps: Box::new(move || run::Deps {
            provider: provider.clone(),
            secrets: secrets.clone(),
        }),
        source: Box::new(|| config::source(&paths::env)),
        dir: cli::state_dir()?,
        shutdown: spectra_servicekit::signal::shutdown()?,
    })
    .await
}
