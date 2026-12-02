//! Talking to the running service (088): status, entities, areas, open, quit.
//! service that does not answer is started when home is on.

use std::time::Duration;

use anyhow::{Context, bail};
use spectra_home_core::model::HomeInfo;
use spectra_home_core::protocol::{ClientMsg, ServerMsg};
use spectra_home_core::{config, launch, paths};

use spectra_servicekit::link::{Link, connect_or_start};

async fn connect() -> std::io::Result<Link> {
    Link::connect(&super::socket().map_err(std::io::Error::other)?).await
}

/// The next state the service sends.
async fn state(l: &mut Link) -> anyhow::Result<HomeInfo> {
    l.until(|m| match m {
        ServerMsg::State { home } => Some(*home),
        _ => None,
    })
    .await
}

fn start() -> anyhow::Result<()> {
    let cfg = config::load(&config::source(&paths::env))?;
    if !cfg.enable {
        bail!("home is off (set enable = true in home.toml or [home]) and no service runs");
    }
    let bin = launch::service_binary(&paths::env, launch::own_dir().as_deref());
    let log = paths::state_dir(&paths::env)
        .context("HOME is unset")?
        .join("service.log");
    launch::start_service(&paths::env, &bin, &["serve"], &log)?;
    Ok(())
}

async fn link() -> anyhow::Result<Link> {
    connect_or_start(&super::socket()?, start).await
}

/// The state once the connection settled (up to 5 s).
async fn settled() -> anyhow::Result<HomeInfo> {
    let mut l = link().await?;
    let mut s = state(&mut l).await?;
    let until = spectra_rt::time::Instant::now() + Duration::from_secs(5);
    while s.status == "connecting" {
        let left = until.saturating_duration_since(spectra_rt::time::Instant::now());
        match spectra_rt::time::timeout(left, state(&mut l)).await {
            Ok(n) => s = n?,
            Err(_) => break,
        }
    }
    Ok(s)
}

pub async fn status() -> anyhow::Result<()> {
    let s = settled().await?;
    let host = s.host.as_deref().unwrap_or("-");
    match s.status.as_str() {
        "ok" => println!(
            "connected   {host} (HA {})",
            s.version.as_deref().unwrap_or("?")
        ),
        other => println!(
            "{other:<11} {host}{}",
            s.error.map(|e| format!(": {e}")).unwrap_or_default()
        ),
    }
    let count = |k: &str| s.entities.iter().filter(|e| e.kind == k).count();
    match &s.area {
        Some(a) => println!(
            "area        {} · {} lights ({} on) · {} selects · {} sensors (live)",
            a.name,
            s.lights,
            s.lights_on,
            count("select"),
            count("temperature") + count("humidity") + count("power") + count("energy")
        ),
        None if s.status == "no_area" => println!(
            "area        none matches; choose one on the Accounts page or with `spectra-home area <id>`: {}",
            s.areas
                .iter()
                .map(|a| a.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        None => {}
    }
    Ok(())
}

pub async fn entities() -> anyhow::Result<()> {
    let s = settled().await?;
    for e in &s.entities {
        println!(
            "{:<34} {:<12} {:<20} {}{}",
            e.id,
            e.kind,
            e.state,
            e.name,
            if e.pinned { " (pinned)" } else { "" }
        );
    }
    Ok(())
}

pub async fn areas() -> anyhow::Result<()> {
    for a in settled().await?.areas {
        println!("{:<24} {}", a.id, a.name);
    }
    Ok(())
}

pub async fn quit() -> anyhow::Result<()> {
    match connect().await {
        Ok(mut l) => {
            l.send(&ClientMsg::Quit).await?;
            // Until `bye` (or the end): a client gone at once may never be read.
            l.within(Duration::from_secs(3), |m| {
                matches!(m, ServerMsg::Bye).then_some(())
            })
            .await;
            Ok(())
        }
        Err(_) => {
            println!("no service runs");
            Ok(())
        }
    }
}

/// The overview in the shell (the "Spectra Home" launcher entry): the
/// service passes `open` on to the shell. It lives in the shell, so with
/// none running nothing opens (an error says so).
pub async fn open() -> anyhow::Result<()> {
    let mut l = link().await?;
    l.send(&ClientMsg::Open).await?;
    let opened = l
        .within(Duration::from_secs(3), |m| match m {
            ServerMsg::Opened { apps } => Some(apps),
            _ => None,
        })
        .await;
    match opened {
        Some(0) => bail!(
            "no Spectra shell runs: the overview is part of the shell (start it with `spectra shell`)"
        ),
        Some(_) => Ok(()),
        _ => bail!("the service did not answer"),
    }
}

/// Chooses the computer's room in the app (121; `None`: back to the
/// config's `area`), then prints the room as the service resolved it.
pub async fn set_area(area: Option<String>) -> anyhow::Result<()> {
    let mut l = link().await?;
    state(&mut l).await?;
    let chosen = area.is_some();
    l.send(&ClientMsg::Area { area }).await?;
    let s = l
        .within(Duration::from_secs(3), |m| match m {
            ServerMsg::State { home } if home.area_chosen == chosen => Some(*home),
            _ => None,
        })
        .await;
    match s.as_ref().and_then(|s| s.area.as_ref()) {
        Some(a) => println!(
            "room        {} ({})",
            a.name,
            if chosen {
                "chosen in the app"
            } else {
                "the config's default"
            }
        ),
        None => println!("room        none matches (see `spectra-home areas`)"),
    }
    Ok(())
}
