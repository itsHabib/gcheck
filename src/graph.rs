use crate::input::GraphInput;
use std::collections::{HashMap, HashSet};
use crate::error::{GraphBuildError, PathError};
use crate::path::Path;

#[derive(Clone, Debug)]
pub(crate) struct NodeId(pub u32);

pub(crate) struct Graph {
    // id -> name
    pub(crate) to_name: Vec<String>,
    // name -> id
    pub(crate) to_id: HashMap<String, NodeId>,
    // adjacency list of (v, weight_ms)
    pub(crate) adj: Vec<Vec<(NodeId, u32)>>,
}

impl Graph {
    pub fn shortest_path(&self, from: NodeId, to: NodeId) -> Result<Path,PathError> {

    }
}

impl TryFrom<GraphInput> for Graph {
    type Error = GraphBuildError;
    fn try_from(src: GraphInput) -> Result<Self, Self::Error> {
        let mut nodes: HashSet<String> = HashSet::new();
        let mut to_name: Vec<String> = Vec::new();
        let mut to_id: HashMap<String, NodeId> = HashMap::new();

        for n in src.nodes.iter() {
            if nodes.contains(n) {
                return Err(GraphBuildError::DuplicateNode(n.to_string()));
            }

            nodes.insert(n.to_string());
            to_name.push(n.to_string());
            to_id.insert(n.clone(), NodeId((to_name.len()-1) as u32));
        }

        let mut adj: Vec<Vec<(NodeId, u32)>> = vec![Vec::new(); nodes.len()];
        for edge in src.edges.into_iter() {
            if !nodes.contains(&edge.from) {
                return Err(GraphBuildError::UnknownFrom(edge.from));
            }

            if !nodes.contains(&edge.to) {
                return Err(GraphBuildError::UnknownTo(edge.to));
            }

            if edge.latency_ms < 0.0 {
                return Err(GraphBuildError::NegativeLatency { from: edge.from, to: edge.to, latency_ms: edge.latency_ms });
            }

            let from = to_id.get(&edge.from).unwrap();
            let to = to_id.get(&edge.to).unwrap();

            adj[from.0 as usize].push((to.clone(), edge.latency_ms as u32));
        }

        Ok(Graph{
            adj,
            to_name,
            to_id,
        })

    }
}