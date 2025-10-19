use serde::Deserialize;

/// JSON input format for a graph.
///
/// Expected format:
/// ```json
/// {
///   "nodes": ["api", "auth", "db"],
///   "edges": [
///     { "from": "api", "to": "auth", "latency_ms": 5.2 }
///   ]
/// }
/// ```
#[derive(Debug, Deserialize)]
pub(crate) struct GraphInput {
    /// List of node names
    pub(crate) nodes: Vec<String>,
    /// List of directed edges with latencies
    pub(crate) edges: Vec<EdgeInput>,
}

/// Represents a directed edge in the input graph.
#[derive(Debug, Deserialize, Clone)]
pub (crate) struct EdgeInput {
    /// Source node name
    pub(crate) from: String,
    /// Destination node name
    pub(crate) to: String,
    /// Edge weight/latency in milliseconds
    pub(crate) latency_ms: f32,
}