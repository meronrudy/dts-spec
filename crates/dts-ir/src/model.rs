#![deny(warnings)]
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Vertex {
    pub id: u64,
    pub vtype: String,
    pub attrs: JsonValue,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Hyperedge {
    pub id: u64,
    pub etype: String,
    pub src: Vec<u64>,
    pub dst: Vec<u64>,
    pub attrs: JsonValue,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Model {
    pub vertices: Vec<Vertex>,
    pub edges: Vec<Hyperedge>,
    pub dialects: Vec<String>,
}
