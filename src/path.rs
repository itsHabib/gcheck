use crate::graph::NodeId;

/// Represents a path through the graph with its total cost.
///
/// Returned by `Graph::shortest_path()` to indicate the sequence of nodes
/// and the total latency in milliseconds.
pub(crate) struct Path {
    /// Sequence of nodes from source to destination
    pub(crate) path: Vec<NodeId>,
    /// Total latency in milliseconds
    pub(crate) cost: u32,
    // Edge with the highest latency along the path
    pub(crate) bottleneck: Option<Edge>,
}


/// Represents a directed edge in the graph with its latency.
pub(crate) struct Edge {
    /// Source node name
    pub(crate) from: String,
    /// Destination node name
    pub(crate) to: String,
    /// Edge latency/weight in milliseconds
    pub(crate) latency_ms: u32,
}