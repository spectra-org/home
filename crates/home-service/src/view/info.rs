//! `state.home` from the config, the connection and the room.

use spectra_home_core::Config;
use spectra_home_core::config::Privacy;
use spectra_home_core::model::{
    HomeArea, HomeBarInfo, HomeEntity, HomeInfo, HomeOverviewInfo, HomeWidgetInfo,
};

use crate::discovery::kind;

/// The connection as the run loop knows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conn {
    /// `connecting`, `ok`, `away`, `auth`, `no_token`, `keyring` (waiting for it to unlock) …
    pub status: String,
    pub error: Option<String>,
    pub version: Option<String>,
    pub areas: Vec<HomeArea>,
    pub area: Option<HomeArea>,
}

/// Section order, then `[entities] order`, then name.
pub fn sorted(mut v: Vec<HomeEntity>, order: &[String]) -> Vec<HomeEntity> {
    let pos = |id: &str| order.iter().position(|o| o == id).unwrap_or(usize::MAX);
    v.sort_by(|a, b| {
        (kind::rank(&a.kind), pos(&a.id), a.name.to_lowercase()).cmp(&(
            kind::rank(&b.kind),
            pos(&b.id),
            b.name.to_lowercase(),
        ))
    });
    v
}

fn host(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    rest.split(['/', '?', '#']).next().map(Into::into)
}

fn hidden(cfg: &Config, modes: &[String]) -> bool {
    let on = |m: &str| modes.iter().any(|x| x == m);
    (on("sharing") && cfg.modes.sharing == Privacy::Hidden)
        || (on("gaming") && cfg.modes.gaming == Privacy::Hidden)
}

/// The computer's room at the top level (`entities`, `facts` …); `rooms`
/// and `house` are filled by the caller.
pub fn info(cfg: &Config, conn: &Conn, entities: Vec<HomeEntity>, modes: &[String]) -> HomeInfo {
    let p = super::room::parts(cfg, entities, cfg.facts.power.as_deref());
    let url = cfg.url.as_deref().map(|u| u.trim_end_matches('/'));
    let w = &cfg.widget;
    HomeInfo {
        enable: cfg.enable,
        status: if cfg.enable {
            conn.status.clone()
        } else {
            "off".into()
        },
        error: conn.error.clone(),
        host: url.and_then(host),
        version: conn.version.clone(),
        link: conn
            .area
            .as_ref()
            .and_then(|a| super::room::link(cfg, &a.id)),
        area: conn.area.clone(),
        areas: conn.areas.clone(),
        area_default: cfg.area_default.clone(),
        area_chosen: cfg.area_chosen,
        facts: p.facts,
        lights: p.lights,
        lights_on: p.lights_on,
        entities: p.entities,
        bar: HomeBarInfo {
            look: cfg.bar.look.as_str().into(),
            open: cfg.bar.open.as_str().into(),
            icon: cfg.bar.icon.clone(),
        },
        widget: HomeWidgetInfo {
            enable: w.enable,
            monitor: w.monitor.clone(),
            position: w.position.as_str().into(),
            size: w.size,
            follow: w.follow.as_str().into(),
            follow_monitors: w.follow_monitors.clone(),
            place: w.place.as_str().into(),
            dock: w.dock.as_str().into(),
            look: w.look.as_str().into(),
        },
        hidden: hidden(cfg, modes),
        rooms: Vec::new(),
        house: Default::default(),
        dashboards: Vec::new(),
        overview: HomeOverviewInfo {
            place: cfg.overview.place.as_str().into(),
            window: cfg.overview.window.as_str().into(),
            scrim: cfg.overview.scrim,
        },
        // The accounts side's part (service::feed).
        accounts: Vec::new(),
        signin: None,
        check: None,
    }
}
