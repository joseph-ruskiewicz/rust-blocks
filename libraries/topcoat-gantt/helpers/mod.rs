//! Plan tasks with dependencies, milestones and progress.
pub const JS: &str = include_str!("../assets/gantt.js");
pub const CSS: &str = include_str!("../assets/gantt.css");
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub name: String,
    pub start: u32,
    pub days: u32,
    pub progress: u8,
    pub after: Vec<usize>,
}
impl Task {
    pub fn new(name: &str, start: u32, days: u32, progress: u8, after: &[usize]) -> Self {
        Self {
            name: name.into(),
            start,
            days,
            progress,
            after: after.to_vec(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule(Vec<Task>);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    Dependency,
    Progress,
    Range,
    Unknown,
}
impl Schedule {
    /// Pass tasks in dependency order. A zero-day task is a milestone.
    /// The interactive chart supports a ten-year planning horizon (3650 days).
    pub fn new(mut tasks: Vec<Task>) -> Result<Self, PlanError> {
        for i in 0..tasks.len() {
            let (prior, rest) = tasks.split_at_mut(i);
            let t = &mut rest[0];
            if t.progress > 100 {
                return Err(PlanError::Progress);
            }
            for &id in &t.after {
                let prev = prior.get(id).ok_or(PlanError::Dependency)?;
                t.start = t.start.max(prev.start + prev.days)
            }
            if t.start.checked_add(t.days).is_none_or(|n| n > 3650) {
                return Err(PlanError::Range);
            }
        }
        Ok(Self(tasks))
    }
    pub fn tasks(&self) -> &[Task] {
        &self.0
    }
    pub fn update(
        &mut self,
        index: usize,
        start: u32,
        days: u32,
        progress: u8,
    ) -> Result<(), PlanError> {
        let mut copy = self.0.clone();
        let t = copy.get_mut(index).ok_or(PlanError::Unknown)?;
        t.start = start;
        t.days = days;
        t.progress = progress;
        *self = Self::new(copy)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cascade() {
        let mut s = Schedule::new(vec![
            Task::new("A", 0, 3, 0, &[]),
            Task::new("B", 1, 2, 0, &[]),
            Task::new("C", 0, 1, 0, &[0, 1]),
            Task::new("Open", 0, 0, 0, &[2]),
        ])
        .unwrap();
        s.update(0, 6, 5, 50).unwrap();
        assert_eq!(s.tasks()[3].start, 12);
        assert_eq!(s.tasks()[1].start, 1);
        let old = s.clone();
        assert_eq!(s.update(0, 3649, 1, 0), Err(PlanError::Range));
        assert_eq!(s, old)
    }
    #[test]
    fn reject() {
        assert_eq!(
            Schedule::new(vec![Task::new("", 0, 0, 0, &[0])]),
            Err(PlanError::Dependency)
        );
        assert!(Schedule::new(vec![Task::new("", 0, 0, 101, &[])]).is_err());
        assert!(Schedule::new(vec![Task::new("", u32::MAX, 3, 0, &[])]).is_err())
    }
}
