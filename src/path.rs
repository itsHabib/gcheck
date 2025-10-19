use crate::graph::NodeId;
use serde::Serialize;

/// Represents a path through the graph with its total cost.
///
/// Returned by `Graph::shortest_path()` to indicate the sequence of nodes
/// and the total latency in milliseconds.
pub(crate) struct Path {
    /// Source node
    pub(crate) from: NodeId,
    /// Destination node
    pub(crate) to: NodeId,
    /// Sequence of nodes from source to destination
    pub(crate) path: Vec<NodeId>,
    /// Total latency in milliseconds
    pub(crate) cost: u32,
    /// Edge with the highest latency along the path
    pub(crate) bottleneck: Option<Edge>,
}

/// Represents a directed edge in the graph with its latency.
pub(crate) struct Edge {
    /// Source node name
    pub(crate) from: NodeId,
    /// Destination node name
    pub(crate) to: NodeId,
    /// Edge latency/weight in milliseconds
    pub(crate) latency_ms: u32,
}

/// JSON-serializable path output with human-readable node names.
///
/// Suitable for CLI output and API responses.
#[derive(Serialize)]
pub struct PathOutput {
    /// Source node name
    pub from: String,
    /// Destination node name
    pub to: String,
    /// Sequence of node names from source to destination
    pub path: Vec<String>,
    /// Total latency in milliseconds
    pub total_latency_ms: u32,
    /// Edge with the highest latency (bottleneck)
    pub bottleneck: Option<EdgeOutput>,
}

/// JSON-serializable edge with human-readable node names.
#[derive(Serialize)]
pub struct EdgeOutput {
    /// Source node name
    pub from: String,
    /// Destination node name
    pub to: String,
    /// Edge latency in milliseconds
    pub latency_ms: u32,
}
