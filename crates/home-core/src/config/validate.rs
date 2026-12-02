//! Checks the home config; errors name the key.

use anyhow::{anyhow, bail};

use super::Config;
use super::react;

/// An account name: lower-case letters, digits, `-` and `_`.
pub fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// `domain.object_id`, lower-case like HA's.
pub fn valid_entity_id(id: &str) -> bool {
    let ok = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    id.split_once('.').is_some_and(|(d, o)| ok(d) && ok(o))
}

fn host_of(url: &str) -> Option<&str> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next()?,
        None => authority.split(':').next()?,
    };
    (!host.is_empty()).then_some(host)
}

/// Plain http only where nobody else is on the wire: this machine, a
/// private LAN address or an mDNS `.local` name (HA's usual
/// `http://homeassistant.local:8123`).
fn local_host(h: &str) -> bool {
    if h == "localhost" || h == "::1" || h.ends_with(".local") {
        return true;
    }
    let Ok(ip) = h.parse::<std::net::Ipv4Addr>() else {
        return false;
    };
    ip.is_loopback() || ip.is_private() || ip.is_link_local()
}

/// `https://…`, or `http://` to a local host (see `local_host`).
pub fn check_url(url: &str) -> Result<(), String> {
    let Some(host) = host_of(url) else {
        return Err(format!("{url:?} is not an http(s) address"));
    };
    if url.starts_with("https://") {
        return Ok(());
    }
    if url.starts_with("http://") {
        if local_host(host) {
            return Ok(());
        }
        return Err(format!(
            "{url:?}: plain http only to this machine or the local network; use https"
        ));
    }
    Err(format!("{url:?} is not an http(s) address"))
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        self.validate_inner().map_err(|e| anyhow!("home: {e}"))
    }

    fn validate_inner(&self) -> anyhow::Result<()> {
        if let Some(u) = &self.url {
            check_url(u).map_err(|e| anyhow!("url: {e}"))?;
        }
        if !valid_name(&self.name) {
            bail!("name {:?}: lower-case letters, digits, - and _", self.name);
        }
        if self
            .token_file
            .as_ref()
            .is_some_and(|p| p.as_os_str().is_empty())
        {
            bail!("token_file must not be empty");
        }
        if self
            .token_command
            .as_ref()
            .is_some_and(|c| c.trim().is_empty())
        {
            bail!("token_command must not be empty");
        }
        if self.area.as_ref().is_some_and(|a| a.trim().is_empty()) {
            bail!("area must not be empty");
        }
        let w = &self.widget;
        if w.monitor.is_empty() || w.monitor == "desc:" {
            bail!(
                "widget.monitor {:?} must be a role, a port or a desc: spec",
                w.monitor
            );
        }
        if let Some(m) = w
            .follow_monitors
            .iter()
            .find(|m| m.is_empty() || *m == "desc:")
        {
            bail!("widget.follow_monitors: {m:?} must be a role, a port or a desc: spec");
        }
        if !(200..=800).contains(&w.size) {
            bail!("widget.size must be 200-800, got {}", w.size);
        }
        if w.place == super::Place::Dock && w.position == super::Position::Center {
            bail!("widget.place = \"dock\" needs a corner position, not \"center\"");
        }
        let icon = &self.bar.icon;
        if icon.is_empty()
            || !icon
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            bail!("bar.icon {icon:?}: a Material Symbols name (lower-case, digits, _)");
        }
        if let Some(p) = self.facts.power.as_ref().filter(|p| !valid_entity_id(p)) {
            bail!("facts.power: {p:?} is not an entity id (domain.name)");
        }
        if let Some(p) = self
            .facts
            .house_power
            .as_ref()
            .filter(|p| !valid_entity_id(p))
        {
            bail!("facts.house_power: {p:?} is not an entity id (domain.name)");
        }
        let e = &self.entities;
        for (k, list) in [("pin", &e.pin), ("hide", &e.hide), ("order", &e.order)] {
            if let Some(id) = list.iter().find(|i| !valid_entity_id(i)) {
                bail!("entities.{k}: {id:?} is not an entity id (domain.name)");
            }
        }
        for (k, list) in [
            ("hide", &self.dashboards.hide),
            ("show", &self.dashboards.show),
        ] {
            if list.iter().any(|n| n.trim().is_empty()) {
                bail!("dashboards.{k}: a name must not be empty");
            }
        }
        for (id, name) in &e.rename {
            if !valid_entity_id(id) {
                bail!("entities.rename: {id:?} is not an entity id (domain.name)");
            }
            if name.trim().is_empty() {
                bail!("entities.rename: the name for {id} must not be empty");
            }
        }
        for (mode, r) in self.react.all() {
            let key = if mode == "locked" { "lock" } else { mode };
            if let Some(on) = &r.on {
                match react::parse(on).map_err(|e| anyhow!("react.{key}.on: {e}"))? {
                    react::ReactAction::Restore => {
                        bail!("react.{key}.on: \"restore\" only fits off")
                    }
                    react::ReactAction::Call(_) => {}
                }
            }
            if let Some(off) = &r.off {
                react::parse(off).map_err(|e| anyhow!("react.{key}.off: {e}"))?;
                if off.trim() == "restore" && r.on.is_none() {
                    bail!("react.{key}.off: \"restore\" needs an on action (its snapshot)");
                }
            }
        }
        Ok(())
    }
}
