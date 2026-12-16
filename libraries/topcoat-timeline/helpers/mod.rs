//! Interactive Gantt charts with task dependencies.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/timeline.css");
pub const JS: &str = include_str!("../assets/timeline.js");
use std::collections::{HashMap, VecDeque};
use time::Duration;
pub use time::{Date, Month};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub start: Date,
    pub days: u16,
    pub progress: u8,
    pub dependencies: Vec<u32>,
}
impl Task {
    pub fn new(id: u32, title: &str, start: Date, days: u16) -> Self {
        Self {
            id,
            title: title.into(),
            start,
            days,
            progress: 0,
            dependencies: vec![],
        }
    }
    pub fn after(mut self, id: u32) -> Self {
        self.dependencies.push(id);
        self
    }
    pub fn progress(mut self, percent: u8) -> Self {
        self.progress = percent;
        self
    }
    pub fn finish(&self) -> Option<Date> {
        self.start
            .checked_add(Duration::days(i64::from(self.days) - 1))
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum ScheduleError {
    Duplicate,
    InvalidTask,
    MissingDependency,
    Cycle,
    OutOfRange,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule(Vec<Task>);
impl Schedule {
    /// Preserve the display order. A successor can start the day after all predecessors finish.
    pub fn new(mut tasks: Vec<Task>) -> Result<Self, ScheduleError> {
        let mut index = HashMap::new();
        for (i, t) in tasks.iter().enumerate() {
            if t.days == 0 || t.title.trim().is_empty() || t.progress > 100 {
                return Err(ScheduleError::InvalidTask);
            }
            if index.insert(t.id, i).is_some() {
                return Err(ScheduleError::Duplicate);
            }
        }
        let mut pending = Vec::new();
        let mut ready = VecDeque::new();
        let mut children = vec![vec![]; tasks.len()];
        for (i, t) in tasks.iter().enumerate() {
            pending.push(t.dependencies.len());
            if t.dependencies.is_empty() {
                ready.push_back(i)
            }
            for d in &t.dependencies {
                let &j = index.get(d).ok_or(ScheduleError::MissingDependency)?;
                children[j].push(i);
            }
        }
        let mut visited = 0;
        while let Some(i) = ready.pop_front() {
            visited += 1;
            let finish = tasks[i].finish().ok_or(ScheduleError::OutOfRange)?;
            for &j in &children[i] {
                tasks[j].start = tasks[j]
                    .start
                    .max(finish.next_day().ok_or(ScheduleError::OutOfRange)?);
                pending[j] -= 1;
                if pending[j] == 0 {
                    ready.push_back(j)
                }
            }
        }
        if visited != tasks.len() {
            return Err(ScheduleError::Cycle);
        }
        Ok(Self(tasks))
    }
    pub fn tasks(&self) -> &[Task] {
        &self.0
    }
    pub fn reschedule(&mut self, id: u32, start: Date, days: u16) -> Result<(), ScheduleError> {
        let mut tasks = self.0.clone();
        let t = tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(ScheduleError::InvalidTask)?;
        t.start = start;
        t.days = days;
        *self = Self::new(tasks)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;
    fn task(id: u32) -> Task {
        Task::new(id, "Test", date!(2028 - 02 - 28), 2)
    }
    #[test]
    fn cascade() {
        let mut s =
            Schedule::new(vec![task(3).after(1).after(2), task(2).after(1), task(1)]).unwrap();
        assert_eq!(s.tasks()[0].start, date!(2028 - 03 - 03));
        s.reschedule(1, date!(2028 - 03 - 01), 3).unwrap();
        assert_eq!(s.tasks()[0].start, date!(2028 - 03 - 06))
    }
    #[test]
    fn rejects() {
        assert_eq!(
            Schedule::new(vec![task(1).after(2)]),
            Err(ScheduleError::MissingDependency)
        );
        assert_eq!(
            Schedule::new(vec![task(1).after(2), task(2).after(1)]),
            Err(ScheduleError::Cycle)
        );
        assert_eq!(
            Schedule::new(vec![task(1), task(1)]),
            Err(ScheduleError::Duplicate)
        )
    }
    #[test]
    fn atomic() {
        let mut s = Schedule::new(vec![task(1)]).unwrap();
        let old = s.clone();
        assert!(s.reschedule(1, Date::MAX, 2).is_err());
        assert!(s.reschedule(1, Date::MIN, 0).is_err());
        assert_eq!(s, old)
    }
}
