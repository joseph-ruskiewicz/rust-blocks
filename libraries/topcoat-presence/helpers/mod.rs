//! Show online teammates, live cursors and editing status.
pub const JS: &str = include_str!("../assets/presence.js");
pub const CSS: &str = include_str!("../assets/presence.css");
use std::collections::BTreeMap;
#[derive(Debug, Clone)]
pub struct Room {
    pub name: String,
    pub user: String,
}
impl Room {
    pub fn new(name: &str, user: &str) -> Self {
        Self {
            name: name.into(),
            user: user.into(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Peer {
    pub name: String,
    pub cursor: Option<(f64, f64)>,
    pub editing: bool,
}
#[derive(Default)]
pub struct Roster(BTreeMap<String, (u64, Peer)>);
impl Roster {
    /// Use monotonic server time in seconds for both methods.
    pub fn heartbeat(&mut self, id: &str, now: u64, peer: Peer) -> bool {
        if id.is_empty()
            || peer.name.trim().is_empty()
            || peer
                .cursor
                .is_some_and(|(x, y)| !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y))
            || self.0.get(id).is_some_and(|(last, _)| *last > now)
        {
            return false;
        }
        self.0.insert(id.into(), (now, peer));
        true
    }
    pub fn online(&mut self, now: u64) -> impl Iterator<Item = (&str, &Peer)> {
        self.0.retain(|_, (t, _)| now.saturating_sub(*t) < 12);
        self.0.iter().map(|(id, (_, peer))| (id.as_str(), peer))
    }
    pub fn leave(&mut self, id: &str) {
        self.0.remove(id);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn peer(x: f64) -> Peer {
        Peer {
            name: "Mara".into(),
            cursor: Some((x, 0.2)),
            editing: false,
        }
    }
    #[test]
    fn expiry() {
        let mut r = Roster::default();
        assert!(r.heartbeat("a", 9, peer(0.5)));
        assert!(!r.heartbeat("a", 7, peer(0.1)));
        assert_eq!(r.online(20).count(), 1);
        assert_eq!(r.online(21).count(), 0)
    }
    #[test]
    fn bounds() {
        let mut r = Roster::default();
        assert!(!r.heartbeat("a", 1, peer(f64::NAN)));
        assert!(r.heartbeat("a", 1, peer(1.)));
        r.leave("a");
        assert_eq!(r.online(1).count(), 0)
    }
}
