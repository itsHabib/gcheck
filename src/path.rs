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
}