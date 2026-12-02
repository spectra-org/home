//! `spectra-home` (088): the service and its command line. Arguments are
//! read by hand (a handful of words, as `spectra-music`).

mod control;
mod dashboards;
mod login;

use anyhow::{Context, bail};
use spectra_home_core::paths;

pub const USAGE: &str = "\
spectra-home: Spectra's Home Assistant app and its service (088)

usage: spectra-home <command>
  serve                    run the service (Spectra starts it)
  login <url> [--name <n>] [--token]
                           sign in to Home Assistant in the browser (or
                           paste a long-lived token with --token); stores a
                           token in the keyring as home/<n> and adds the
                           account to the app (home/accounts.json in the
                           state dir; never writes the config)
  logout [<name>]          delete the token from the keyring
  status                   connection and room
  entities                 the room's entities (ids for [entities])
  areas                    Home Assistant's areas
  area <id|name>|--default the computer's room, kept in the app (home/choices.json
                           in the state dir); --default: back to the config's
                           `area`
  dashboards [--json]      the dashboards HA has: views, card types (read only)
  open                     open the overview in the Spectra shell (the
                           Spectra Home launcher entry; needs the shell)
  quit                     stop the service

config: SPECTRA_HOME_CONFIG, else ~/.config/spectra/home.toml, else the
[home] table of Spectra's ~/.config/spectra/config.toml
";

#[derive(Debug, PartialEq)]
pub enum Cmd {
    Serve,
    Login {
        url: String,
        name: String,
        token: bool,
    },
    Logout {
        name: String,
    },
    Status,
    Entities,
    Areas,
    /// `None`: back to the config's `area`.
    Area(Option<String>),
    Dashboards {
        json: bool,
    },
    Open,
    Quit,
    Help,
}

pub fn parse(args: Vec<String>) -> anyhow::Result<Cmd> {
    let mut it = args.into_iter();
    let Some(cmd) = it.next() else {
        return Ok(Cmd::Help);
    };
    let c = match cmd.as_str() {
        "-h" | "--help" | "help" => Cmd::Help,
        "serve" => Cmd::Serve,
        "login" => {
            let mut url = None;
            let mut name = "default".to_string();
            let mut token = false;
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--name" => name = it.next().context("--name needs a value")?,
                    "--token" => token = true,
                    s if s.starts_with('-') => bail!("login: unknown option {s}"),
                    _ if url.is_none() => url = Some(a),
                    _ => bail!("login: one address only"),
                }
            }
            Cmd::Login {
                url: url.context("login needs Home Assistant's address")?,
                name,
                token,
            }
        }
        "logout" => Cmd::Logout {
            name: it.next().unwrap_or_else(|| "default".into()),
        },
        "status" => Cmd::Status,
        "entities" => Cmd::Entities,
        "areas" => Cmd::Areas,
        "area" => match it.next() {
            Some(a) if a == "--default" => Cmd::Area(None),
            Some(a) if !a.starts_with('-') => Cmd::Area(Some(a)),
            _ => bail!("area needs an area id or name (see `spectra-home areas`), or --default"),
        },
        "dashboards" => match it.next().as_deref() {
            None => Cmd::Dashboards { json: false },
            Some("--json") => Cmd::Dashboards { json: true },
            Some(o) => bail!("dashboards: unknown option {o}"),
        },
        "open" => Cmd::Open,
        "quit" => Cmd::Quit,
        other => bail!("unknown command {other:?}\n\n{USAGE}"),
    };
    if let Some(extra) = it.next() {
        bail!("{cmd}: unexpected {extra:?}");
    }
    Ok(c)
}

/// The service's socket.
pub fn socket() -> anyhow::Result<std::path::PathBuf> {
    paths::socket(&paths::env).context("XDG_RUNTIME_DIR is unset (or set SPECTRA_SOCKET)")
}

/// The state dir (accounts.json, the service log).
pub fn state_dir() -> anyhow::Result<std::path::PathBuf> {
    paths::state_dir(&paths::env).context("neither XDG_STATE_HOME nor HOME is set")
}

pub async fn run(cmd: Cmd) -> anyhow::Result<()> {
    match cmd {
        Cmd::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Cmd::Serve => bail!("serve runs in main"),
        Cmd::Login { url, name, token } => login::login(&url, &name, token).await,
        Cmd::Logout { name } => login::logout(&name).await,
        Cmd::Status => control::status().await,
        Cmd::Entities => control::entities().await,
        Cmd::Areas => control::areas().await,
        Cmd::Area(a) => control::set_area(a).await,
        Cmd::Dashboards { json } => dashboards::dashboards(json).await,
        Cmd::Open => control::open().await,
        Cmd::Quit => control::quit().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(a: &[&str]) -> anyhow::Result<Cmd> {
        parse(a.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn commands_parse() {
        assert_eq!(p(&[]).unwrap(), Cmd::Help);
        assert_eq!(p(&["serve"]).unwrap(), Cmd::Serve);
        assert_eq!(
            p(&["login", "https://h", "--name", "flat", "--token"]).unwrap(),
            Cmd::Login {
                url: "https://h".into(),
                name: "flat".into(),
                token: true
            }
        );
        assert_eq!(
            p(&["logout"]).unwrap(),
            Cmd::Logout {
                name: "default".into()
            }
        );
        assert_eq!(p(&["entities"]).unwrap(), Cmd::Entities);
        assert_eq!(p(&["open"]).unwrap(), Cmd::Open);
        assert_eq!(
            p(&["area", "office"]).unwrap(),
            Cmd::Area(Some("office".into()))
        );
        assert_eq!(p(&["area", "--default"]).unwrap(), Cmd::Area(None));
        assert!(p(&["area"]).is_err());
        assert!(p(&["area", "-x"]).is_err());
        assert_eq!(
            p(&["dashboards", "--json"]).unwrap(),
            Cmd::Dashboards { json: true }
        );
        assert!(p(&["dashboards", "-x"]).is_err());
        assert!(p(&["login"]).is_err());
        assert!(p(&["status", "x"]).is_err());
        assert!(p(&["dance"]).is_err());
    }
}
