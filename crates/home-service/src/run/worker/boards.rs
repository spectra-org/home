//! The worker's dashboards: which ones to
//! show, and the templates of the ones a client shows now, rendered by HA
//! while shown (subscribed when a client opens one, unsubscribed when the
//! last one leaves it).

use super::Worker;
use crate::dashboards::board::{self, Listed};
use crate::provider::{Command, Template};

fn list_sidebar(list: &[Listed], id: &str) -> bool {
    list.iter().any(|l| l.url_path == id && l.sidebar)
}

impl Worker {
    /// The dashboards are in: keep the listed ones with something to
    /// show, watch their entities too.
    pub(super) fn dashboards(&mut self, list: Vec<Listed>) {
        let d = &self.cfg.dashboards;
        let base = self.cfg.url.as_deref();
        self.boards = list
            .iter()
            .filter(|_| d.enable)
            .filter_map(|l| board::convert(l, base))
            .filter(|b| d.listed(&b.dash.id, &b.dash.title, list_sidebar(&list, &b.dash.id)))
            .collect();
        if let Some(c) = &self.commands {
            let _ = c.send(Command::Watch(self.watched()));
        }
        self.templates();
        self.publish();
    }

    /// The dashboards clients show now (ids, any number of clients).
    pub fn viewing(&mut self, ids: Vec<String>) {
        if ids == self.viewing {
            return;
        }
        self.viewing = ids;
        self.templates();
        self.publish();
    }

    /// Asks HA for the templates of the dashboards shown now (none: every
    /// subscription ends); results of others are dropped.
    fn templates(&mut self) {
        let mut want: Vec<Template> = Vec::new();
        for b in self
            .boards
            .iter()
            .filter(|b| self.viewing.contains(&b.dash.id))
        {
            for t in &b.templates {
                if !want.iter().any(|w| w.key == t.key) {
                    want.push(t.clone());
                }
            }
        }
        self.rendered
            .retain(|k, _| want.iter().any(|t| &t.key == k));
        if let Some(c) = &self.commands {
            let _ = c.send(Command::Templates(want));
        }
    }

    pub(super) fn template(&mut self, key: String, value: Result<Option<String>, String>) {
        match value {
            Ok(Some(v)) => {
                self.rendered.insert(key, v);
            }
            Ok(None) => {
                self.rendered.remove(&key);
            }
            Err(e) => {
                eprintln!("home: a dashboard template failed: {e}");
                self.rendered.remove(&key);
            }
        }
        self.publish();
    }
}
