//! What is chosen in the app, not in the config (121): the computer's
//! room per account, in `<state>/home/choices.json` beside accounts.json.
//! The config's `area` is only the default.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Config;

pub const FILE: &str = "choices.json";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choices {
    /// The room (an HA area id) by account name.
    #[serde(default)]
    pub areas: BTreeMap<String, String>,
}

pub fn file(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

impl Choices {
    /// The file's text; a broken file: nothing chosen (logged), never a stop.
    pub fn parse(text: Option<&str>) -> Self {
        match text.map(serde_json::from_str::<Self>) {
            Some(Ok(c)) => c,
            Some(Err(e)) => {
                eprintln!("home: {FILE}: {e}; nothing chosen");
                Self::default()
            }
            None => Self::default(),
        }
    }

    pub fn load(path: &Path) -> Self {
        Self::parse(std::fs::read_to_string(path).ok().as_deref())
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).unwrap_or_default();
        spectra_servicekit::fsutil::write_atomic(path, &text)
    }

    /// Sets (`Some`) or forgets (`None`: back to the config's) an account's room.
    pub fn set_area(&mut self, account: &str, area: Option<&str>) {
        match area.map(str::trim).filter(|a| !a.is_empty()) {
            Some(a) => {
                self.areas.insert(account.into(), a.into());
            }
            None => {
                self.areas.remove(account);
            }
        }
    }

    /// The config with the room chosen for its account (`cfg.name`, the
    /// one in use); the config's own `area` kept as `area_default`.
    pub fn apply(&self, cfg: &Config) -> Config {
        let mut out = cfg.clone();
        out.area_default = cfg.area.clone();
        out.area_chosen = false;
        if let Some(a) = self.areas.get(&cfg.name) {
            out.area = Some(a.clone());
            out.area_chosen = true;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(name: &str, area: Option<&str>) -> Config {
        Config {
            name: name.into(),
            area: area.map(Into::into),
            ..Config::default()
        }
    }

    #[test]
    fn the_app_choice_wins_over_the_config_default() {
        let mut c = Choices::default();
        let out = c.apply(&cfg("default", Some("bedroom")));
        assert_eq!(out.area.as_deref(), Some("bedroom"));
        assert_eq!(out.area_default.as_deref(), Some("bedroom"));
        assert!(!out.area_chosen);

        c.set_area("default", Some("office"));
        let out = c.apply(&cfg("default", Some("bedroom")));
        assert_eq!(out.area.as_deref(), Some("office"));
        assert_eq!(out.area_default.as_deref(), Some("bedroom"));
        assert!(out.area_chosen);

        // Another account's choice is not this one's.
        let out = c.apply(&cfg("work", None));
        assert_eq!(out.area, None);

        c.set_area("default", None);
        assert!(c.areas.is_empty());
        c.set_area("default", Some("  "));
        assert!(c.areas.is_empty(), "blank = forget");
    }

    #[test]
    fn file_round_trip_and_broken_file() {
        let t = tempfile::tempdir().unwrap();
        let p = file(t.path());
        assert_eq!(Choices::load(&p), Choices::default());
        let mut c = Choices::default();
        c.set_area("default", Some("office"));
        c.save(&p).unwrap();
        assert_eq!(Choices::load(&p), c);
        assert!(
            std::fs::read_to_string(&p)
                .unwrap()
                .contains("\"default\": \"office\"")
        );
        std::fs::write(&p, "{not json").unwrap();
        assert_eq!(Choices::load(&p), Choices::default());
    }
}
