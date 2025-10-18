use crate::graph::NodeId;

#[derive(thiserror::Error, Debug)]
pub enum GraphBuildError {
    #[error("duplicate node name: {0}")]
    DuplicateNode(String),
    #[error("unknown node in edge 'from': {0}")]
    UnknownFrom(String),
    #[error("unknown node in edge 'to': {0}")]
    UnknownTo(String),
    #[error("negative latency on edge {from}->{to}: {latency_ms}")]
    NegativeLatency { from: String, to: String, latency_ms: f32 },
    #[error("self loop detected on node {node}")]
    SelfLoop{node: String},
}

#[derive(thiserror::Error, Debug)]
pub enum PathError{
    #[error("node not found: {0}")]
    NodeNotFound(String),
    #[error("path not found {from}->{to}")]
    PathNotFound{from: String, to: String},
}
