//! Which dashboard each client shows (088 dashboards round 2): the
//! service renders the templates of the dashboards any client shows.

use std::collections::HashMap;

#[derive(Default)]
pub struct Viewers(HashMap<u64, String>);

impl Viewers {
    /// Client `conn` shows `id` now (none: none, also when it left); true
    /// when the set of shown dashboards changed.
    pub fn set(&mut self, conn: u64, id: Option<String>) -> bool {
        let before = self.ids();
        match id {
            Some(id) => {
                self.0.insert(conn, id);
            }
            None => {
                self.0.remove(&conn);
            }
        }
        self.ids() != before
    }

    /// The dashboards shown, each once, sorted.
    pub fn ids(&self) -> Vec<String> {
        let mut v: Vec<String> = self.0.values().cloned().collect();
        v.sort();
        v.dedup();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_of_clients() {
        let mut v = Viewers::default();
        assert!(v.set(1, Some("garden".into())));
        assert!(!v.set(2, Some("garden".into())), "already shown");
        assert!(v.set(2, Some("music".into())));
        assert_eq!(v.ids(), ["garden", "music"]);
        assert!(!v.set(3, None), "a client showing nothing leaves");
        assert!(v.set(1, None));
        assert_eq!(v.ids(), ["music"]);
        assert!(v.set(2, None));
        assert!(v.ids().is_empty());
    }
}
