//! Group, filter and export a project activity history.
pub const JS: &str = include_str!("../assets/activity.js");
pub const CSS: &str = include_str!("../assets/activity.css");
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Created,
    Moved,
    Commented,
    Resolved,
    Reopened,
    Reacted,
}
impl Action {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Created => "Created",
            Self::Moved => "Moved",
            Self::Commented => "Commented",
            Self::Resolved => "Resolved",
            Self::Reopened => "Reopened",
            Self::Reacted => "Reacted",
        }
    }
}
#[derive(Debug, Clone)]
pub struct Event {
    pub id: String,
    pub actor: String,
    pub action: Action,
    pub target: String,
    pub time: u64,
}
#[derive(Default, Debug, Clone)]
pub struct Feed(Vec<Event>);
impl Feed {
    /// Insert a unique event with a timestamp in Unix milliseconds.
    pub fn record(
        &mut self,
        id: &str,
        actor: &str,
        action: Action,
        target: &str,
        time: u64,
    ) -> bool {
        if [id, actor, target].iter().any(|s| s.trim().is_empty())
            || time > 8_640_000_000_000_000
            || self.0.iter().any(|e| e.id == id)
        {
            return false;
        }
        let pos = self.0.partition_point(|e| e.time >= time);
        self.0.insert(
            pos,
            Event {
                id: id.into(),
                actor: actor.into(),
                action,
                target: target.into(),
                time,
            },
        );
        true
    }
    pub fn events(&self) -> &[Event] {
        &self.0
    }
    pub fn filter(&self, actor: Option<&str>, action: Option<Action>) -> Vec<&Event> {
        self.0
            .iter()
            .filter(|e| {
                actor.is_none_or(|a| e.actor == a) && action.as_ref().is_none_or(|a| e.action == *a)
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order() {
        let mut f = Feed::default();
        assert!(f.record("1", "Lee", Action::Created, "Cover", 1));
        assert!(!f.record("1", "Lee", Action::Moved, "Cover", 3));
        assert!(f.record("2", "Ana", Action::Moved, "Cover", 2));
        assert_eq!(f.events()[0].actor, "Ana");
        assert_eq!(f.filter(Some("Lee"), Some(Action::Created)).len(), 1)
    }
    #[test]
    fn invalid() {
        assert!(!Feed::default().record("", "", Action::Created, "", 0));
    }
}
