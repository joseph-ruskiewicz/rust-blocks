//! Directed workflow diagrams. The layout and validation code needs no browser or framework.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const FLOW_CSS: &str = include_str!("../assets/flow.css");
pub const FLOW_JS: &str = include_str!("../assets/flow.js");
pub const WIDTH: i32 = 204;
pub const HEIGHT: i32 = 84;
const STEP_X: i32 = WIDTH + 80;
const STEP_Y: i32 = HEIGHT + 64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Idle,
    Running,
    Complete,
    Failed,
}
impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Running => "Running",
            Self::Complete => "Complete",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub status: Status,
    pub x: i32,
    pub y: i32,
}
impl Node {
    pub fn new(id: impl Into<String>, title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: detail.into(),
            status: Status::Idle,
            x: 0,
            y: 0,
        }
    }
    pub fn at(mut self, x: i32, y: i32) -> Self {
        self.x = x;
        self.y = y;
        self
    }
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: String,
    pub to: String,
}
impl Edge {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowError {
    EmptyId,
    DuplicateId(String),
    UnknownId(String),
    DuplicateEdge,
    Cycle,
}
impl fmt::Display for FlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => write!(f, "node ID is empty"),
            Self::DuplicateId(id) => write!(f, "duplicate node ID {id}"),
            Self::UnknownId(id) => write!(f, "unknown node ID {id}"),
            Self::DuplicateEdge => write!(f, "duplicate edge"),
            Self::Cycle => write!(f, "workflow contains a cycle"),
        }
    }
}
impl std::error::Error for FlowError {}

#[derive(Debug, Clone)]
pub struct Flow {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    endpoints: Vec<(usize, usize)>,
    layers: Vec<Vec<usize>>,
}

impl Flow {
    /// Build a DAG, preserving explicit coordinates. Use auto_layout for automatic placement.
    pub fn new(nodes: Vec<Node>, edges: Vec<Edge>) -> Result<Self, FlowError> {
        let mut ids = BTreeMap::new();
        for (i, n) in nodes.iter().enumerate() {
            if n.id.trim().is_empty() {
                return Err(FlowError::EmptyId);
            }
            if ids.insert(n.id.as_str(), i).is_some() {
                return Err(FlowError::DuplicateId(n.id.clone()));
            }
        }
        let index = |id: &String| {
            ids.get(id.as_str())
                .copied()
                .ok_or_else(|| FlowError::UnknownId(id.clone()))
        };
        let mut remaining = vec![0; nodes.len()];
        let mut outgoing = vec![Vec::new(); nodes.len()];
        let mut seen = BTreeSet::new();
        let mut endpoints = Vec::new();
        for edge in &edges {
            let (a, b) = (index(&edge.from)?, index(&edge.to)?);
            if !seen.insert((a, b)) {
                return Err(FlowError::DuplicateEdge);
            }
            endpoints.push((a, b));
            outgoing[a].push(b);
            remaining[b] += 1;
        }
        let mut ready: Vec<usize> = (0..nodes.len()).filter(|i| remaining[*i] == 0).collect();
        let mut layers = Vec::new();
        let mut visited = 0;
        while !ready.is_empty() {
            let mut next = Vec::new();
            for &i in &ready {
                visited += 1;
                for &j in &outgoing[i] {
                    remaining[j] -= 1;
                    if remaining[j] == 0 {
                        next.push(j)
                    }
                }
            }
            layers.push(ready);
            next.sort_unstable();
            ready = next;
        }
        if visited != nodes.len() {
            return Err(FlowError::Cycle);
        }
        Ok(Self {
            nodes,
            edges,
            endpoints,
            layers,
        })
    }
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
    /// Groups of node indices that can run together, in dependency order.
    pub fn layers(&self) -> &[Vec<usize>] {
        &self.layers
    }
    pub fn auto_layout(mut self) -> Self {
        let rows = self.layers.iter().map(Vec::len).max().unwrap_or(0);
        for (col, layer) in self.layers.iter().enumerate() {
            for (row, &i) in layer.iter().enumerate() {
                self.nodes[i].x = col as i32 * STEP_X;
                self.nodes[i].y = row as i32 * STEP_Y + (rows - layer.len()) as i32 * (STEP_Y / 2);
            }
        }
        self
    }
    pub fn connections(&self) -> impl Iterator<Item = (&Node, &Node)> {
        self.endpoints
            .iter()
            .map(|&(a, b)| (&self.nodes[a], &self.nodes[b]))
    }
}

/// SVG cubic Bézier from the output on the right to the input on the left.
pub fn path(a: &Node, b: &Node) -> String {
    let x = i64::from(a.x) + i64::from(WIDTH);
    let y = i64::from(a.y) + i64::from(HEIGHT / 2);
    let u = i64::from(b.x);
    let v = i64::from(b.y) + i64::from(HEIGHT / 2);
    let k = ((u - x).abs() / 2).max(48);
    format!("M{x} {y} C{} {y} {} {v} {u} {v}", x + k, u - k)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn graph(ids: &str, edges: &[(&str, &str)]) -> Result<Flow, FlowError> {
        Flow::new(
            ids.split(',').map(|id| Node::new(id, id, "")).collect(),
            edges.iter().map(|&(a, b)| Edge::new(a, b)).collect(),
        )
    }
    #[test]
    fn reject_invalid_graphs() {
        assert_eq!(graph("", &[]).unwrap_err(), FlowError::EmptyId);
        assert_eq!(
            graph("a,a", &[]).unwrap_err(),
            FlowError::DuplicateId("a".into())
        );
        assert_eq!(
            graph("a", &[("a", "b")]).unwrap_err(),
            FlowError::UnknownId("b".into())
        );
        assert_eq!(
            graph("a,b", &[("a", "b"), ("a", "b")]).unwrap_err(),
            FlowError::DuplicateEdge
        );
    }
    #[test]
    fn cycle_even_in_separate_component() {
        assert_eq!(
            graph("a,b,c", &[("b", "c"), ("c", "b")]).unwrap_err(),
            FlowError::Cycle
        );
        assert_eq!(graph("a", &[("a", "a")]).unwrap_err(), FlowError::Cycle);
    }
    #[test]
    fn branches_and_join() {
        let g = graph("a,b,c,d", &[("a", "c"), ("a", "b"), ("b", "d"), ("c", "d")])
            .unwrap()
            .auto_layout();
        assert_eq!(g.layers(), [vec![0], vec![1, 2], vec![3]]);
        let n = g.nodes();
        assert_eq!(n[1].x, n[2].x);
        assert_eq!(n[0].y, n[3].y);
        assert_eq!(path(&n[0], &n[1]), "M204 116 C252 116 236 42 284 42");
    }
    #[test]
    fn empty_and_disconnected() {
        assert!(
            Flow::new(vec![], vec![])
                .unwrap()
                .auto_layout()
                .nodes()
                .is_empty()
        );
        assert_eq!(
            graph("a,b,c", &[("a", "b")]).unwrap().layers(),
            [vec![0, 2], vec![1]]
        );
    }
}
