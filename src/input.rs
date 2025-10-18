use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct GraphInput {
    pub(crate) nodes: Vec<String>,
    pub(crate) edges: Vec<EdgeInput>,
}


#[derive(Debug, Deserialize, Clone)]
pub (crate) struct EdgeInput {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) latency_ms: f32,
}