/*!
Advanced DPO pattern language (typed, locality-limited).

- VertexPat: typed vertex with attribute predicates.
- HyperedgePat: typed hyperedge with src/dst variables and arity constraints.
- GraphPattern: collection with optional anchor and locality radius.
- Validation: structural checks with precise errors.

This module is separate from the minimal inline `pattern` in lib.rs.
*/

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;

/// Variable name wrapper used to bind matched graph entities.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Var(pub String);

impl Var {
    /// Borrow the variable name as &str.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Relational operators for attribute comparisons.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RelOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// JSON-like attribute value used in predicates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum AttrValue {
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
}

/// Attribute-level predicate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttrPred {
    /// Compare attribute at `key` with `value` via `op`
    KeyCmp { key: String, op: RelOp, value: AttrValue },
    /// Require attribute presence
    KeyExists { key: String },
    /// Require attribute value within `set`
    KeyIn { key: String, set: Vec<AttrValue> },
}

/// Typed vertex pattern with optional attribute predicates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VertexPat {
    /// Variable name that will be bound to a concrete vertex id.
    pub var: Var,
    /// Optional type name constraint (matches model vertex type).
    pub vtype: Option<String>,
    /// Attribute predicates that must all hold (conjunctive).
    #[serde(default)]
    pub attrs: Vec<AttrPred>,
}

/// Arity constraint helper for src/dst lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Arity {
    /// No constraint
    Any,
    /// Must equal N
    Exact(usize),
    /// Must be at least N
    AtLeast(usize),
    /// Must be within [min, max]
    Range { min: usize, max: usize },
}

impl Arity {
    /// Return true if an integer cardinality `n` satisfies this constraint.
    pub fn satisfied_by(&self, n: usize) -> bool {
        match self {
            Self::Any => true,
            Self::Exact(m) => n == *m,
            Self::AtLeast(m) => n >= *m,
            Self::Range { min, max } => n >= *min && n <= *max,
        }
    }
}

/// Helper for serde default on Arity fields.
fn arity_any() -> Arity {
    Arity::Any
}

/// Typed hyperedge pattern, binding variables for endpoints.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperedgePat {
    /// Variable name that will be bound to a concrete edge id.
    pub var: Var,
    /// Optional type name constraint (matches model edge type).
    pub etype: Option<String>,
    /// Ordered list of source vertex variables.
    #[serde(default)]
    pub src: Vec<Var>,
    /// Ordered list of destination vertex variables.
    #[serde(default)]
    pub dst: Vec<Var>,
    /// Arity constraint for sources.
    #[serde(default = "arity_any")]
    pub src_arity: Arity,
    /// Arity constraint for destinations.
    #[serde(default = "arity_any")]
    pub dst_arity: Arity,
    /// Attribute predicates that must all hold (conjunctive).
    #[serde(default)]
    pub attrs: Vec<AttrPred>,
}

/// Locality constraint: limit matching to neighborhoods around an anchor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Locality {
    /// Maximum path length (hops) from the anchor vertex.
    pub radius: usize,
}

/// Declarative graph pattern (typed, locality-limited).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GraphPattern {
    /// Declared vertex patterns.
    #[serde(default)]
    pub vertices: Vec<VertexPat>,
    /// Declared hyperedge patterns.
    #[serde(default)]
    pub edges: Vec<HyperedgePat>,
    /// Optional anchor vertex used to constrain search radius.
    pub anchor: Option<Var>,
    /// Optional locality constraint (number of hops).
    pub locality: Option<Locality>,
    /// Rule priority hint (higher executes earlier).
    #[serde(default)]
    pub priority: i32,
    /// Human-readable description for provenance.
    pub description: Option<String>,
}

/// Validation errors for ill-formed patterns.
#[derive(Debug, Error)]
pub enum PatternError {
    /// Duplicate variable name across vertex patterns.
    #[error("duplicate variable name: {0}")]
    DuplicateVar(String),
    /// Edge references an unknown vertex variable.
    #[error("edge '{edge}' references unknown vertex variable '{var}'")]
    UnknownVertex { edge: String, var: String },
    /// Anchor variable not declared among vertices.
    #[error("anchor references unknown vertex variable '{0}'")]
    UnknownAnchor(String),
    /// src/dst arity constraint does not match declared endpoints.
    #[error("arity constraint violated on edge '{0}'")]
    ArityViolation(String),
}

impl GraphPattern {
    /// Perform structural sanity checks.
    pub fn validate(&self) -> Result<(), PatternError> {
        let mut vset: HashSet<&str> = HashSet::new();
        for v in &self.vertices {
            if !vset.insert(v.var.as_str()) {
                return Err(PatternError::DuplicateVar(v.var.0.clone()));
            }
        }
        if let Some(anchor) = &self.anchor {
            if !vset.contains(anchor.as_str()) {
                return Err(PatternError::UnknownAnchor(anchor.0.clone()));
            }
        }
        for e in &self.edges {
            for s in &e.src {
                if !vset.contains(s.as_str()) {
                    return Err(PatternError::UnknownVertex {
                        edge: e.var.0.clone(),
                        var: s.0.clone(),
                    });
                }
            }
            for d in &e.dst {
                if !vset.contains(d.as_str()) {
                    return Err(PatternError::UnknownVertex {
                        edge: e.var.0.clone(),
                        var: d.0.clone(),
                    });
                }
            }
            if !e.src_arity.satisfied_by(e.src.len()) {
                return Err(PatternError::ArityViolation(e.var.0.clone()));
            }
            if !e.dst_arity.satisfied_by(e.dst.len()) {
                return Err(PatternError::ArityViolation(e.var.0.clone()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_ok() {
        let a = VertexPat {
            var: Var("a".into()),
            vtype: Some("Neuron".into()),
            attrs: vec![],
        };
        let b = VertexPat {
            var: Var("b".into()),
            vtype: Some("Neuron".into()),
            attrs: vec![],
        };
        let e = HyperedgePat {
            var: Var("e".into()),
            etype: Some("Syn".into()),
            src: vec![Var("a".into())],
            dst: vec![Var("b".into())],
            src_arity: Arity::Exact(1),
            dst_arity: Arity::Exact(1),
            attrs: vec![],
        };
        let pat = GraphPattern {
            vertices: vec![a, b],
            edges: vec![e],
            anchor: Some(Var("a".into())),
            locality: Some(Locality { radius: 2 }),
            priority: 0,
            description: None,
        };
        assert!(pat.validate().is_ok());
    }

    #[test]
    fn detect_duplicates() {
        let a1 = VertexPat {
            var: Var("a".into()),
            vtype: None,
            attrs: vec![],
        };
        let a2 = VertexPat {
            var: Var("a".into()),
            vtype: None,
            attrs: vec![],
        };
        let pat = GraphPattern {
            vertices: vec![a1, a2],
            ..Default::default()
        };
        let err = pat.validate().unwrap_err();
        match err {
            PatternError::DuplicateVar(n) => assert_eq!(n, "a"),
            _ => panic!("unexpected error"),
        }
    }
}