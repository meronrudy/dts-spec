#![deny(warnings)]
#![forbid(unsafe_code)]

//! DPO compiler skeleton: typed pattern matcher, rule executor, and provenance glue.
//!
//! This crate currently provides:
//! - A minimal typed pattern representation (neighborhood-limited)
//! - A simple deterministic matcher scaffold
//! - A rule/executor structure with beam-like limits placeholder
//! - Optional provenance writers to canonical HDF5 (/compile/*) via dts-io (feature: "io")

use serde::{Deserialize, Serialize};

/// Rich graph pattern language (separate module with advanced types).
pub mod pattern_lang;
pub mod typed_matcher;
pub mod pattern {
    use super::*;

    /// Identifier of a vertex or hyperedge in the model.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Id(pub u64);

    /// Bound on search neighborhood radius (in hops).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Radius(pub u8);

    /// Type predicates for vertices/edges (typed patterns).
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub enum TypePred {
        VertexType(String),
        EdgeType(String),
    }

    /// Attribute predicate placeholder (JSON path or key equals literal).
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct AttrPred {
        pub key: String,
        pub equals: serde_json::Value,
    }

    /// A typed, neighborhood-limited pattern with optional attribute predicates.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct Pattern {
        pub name: String,
        pub radius: Radius,
        pub preds: Vec<TypePred>,
        pub attr_preds: Vec<AttrPred>,
    }

    impl Pattern {
        pub fn new(name: impl Into<String>) -> Self {
            Self {
                name: name.into(),
                radius: Radius(1),
                preds: Vec::new(),
                attr_preds: Vec::new(),
            }
        }

        pub fn with_radius(mut self, r: u8) -> Self {
            self.radius = Radius(r);
            self
        }

        pub fn with_type(mut self, ty: TypePred) -> Self {
            self.preds.push(ty);
            self
        }

        pub fn with_attr_eq(mut self, key: impl Into<String>, equals: serde_json::Value) -> Self {
            self.attr_preds.push(AttrPred { key: key.into(), equals });
            self
        }
    }

    /// A pattern match over a model: subset of vertices and edges.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Match {
        pub vertices: Vec<Id>,
        pub edges: Vec<Id>,
    }

    impl Match {
        pub fn empty() -> Self {
            Self { vertices: Vec::new(), edges: Vec::new() }
        }
    }
}

pub mod matcher {
    use super::pattern;

    /// Pattern matcher trait. Implementations must be deterministic.
    pub trait Matcher {
        fn find(&self, model: &dts_ir::Model, pat: &pattern::Pattern) -> Vec<pattern::Match>;
    }

    /// A simple, deterministic matcher scaffold that does not yet perform real graph matching.
    /// It validates the pattern and returns an empty result.
    #[derive(Debug, Default)]
    pub struct SimpleMatcher;

    impl Matcher for SimpleMatcher {
        fn find(&self, _model: &dts_ir::Model, _pat: &pattern::Pattern) -> Vec<pattern::Match> {
            // TODO: implement typed, neighborhood-limited matching over the hypergraph.
            Vec::new()
        }
    }
}

pub mod executor {
    use super::{matcher::Matcher, pattern};

    /// Rule priority: higher runs first when conflicts arise.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Priority(pub i32);

    /// A DPO rewrite rule consisting of LHS and RHS patterns with optional side conditions.
    #[derive(Debug, Clone)]
    pub struct Rule {
        pub id: String,
        pub lhs: pattern::Pattern,
        pub rhs: pattern::Pattern,
        pub priority: Priority,
        pub version: String,
        /// Side conditions expressed as JSON for now (typed predicates to be added).
        pub side_conditions: serde_json::Value,
    }

    impl Rule {
        pub fn new(id: impl Into<String>, lhs: pattern::Pattern, rhs: pattern::Pattern) -> Self {
            Self {
                id: id.into(),
                lhs,
                rhs,
                priority: Priority(0),
                version: "v1".to_string(),
                side_conditions: serde_json::json!({}),
            }
        }

        pub fn with_priority(mut self, p: i32) -> Self {
            self.priority = Priority(p);
            self
        }
    }

    /// A single application of a rule with match details and resulting diffs (placeholder).
    #[derive(Debug, Clone)]
    pub struct RuleApplication {
        pub rule_id: String,
        pub matched_vertices: Vec<u64>,
        pub matched_edges: Vec<u64>,
        /// Placeholder for created/deleted ids (to be populated by actual executor).
        pub created_ids: Vec<u64>,
        pub deleted_ids: Vec<u64>,
    }

    /// Executor configuration with a beam-like limit (placeholder).
    #[derive(Debug, Clone)]
    pub struct ExecConfig {
        pub max_applications: usize,
    }

    impl Default for ExecConfig {
        fn default() -> Self {
            Self { max_applications: 1024 }
        }
    }

    /// Apply a sequence of rules deterministically according to priority, returning the provenance
    /// of applications. This scaffold does not mutate the model; it records matches only.
    pub fn apply_rules<M: Matcher>(
        matcher: &M,
        model: &dts_ir::Model,
        rules: &[Rule],
        cfg: ExecConfig,
    ) -> Vec<RuleApplication> {
        let mut apps = Vec::new();
        // Sort rules by priority descending, then by id for stability.
        let mut ordered: Vec<&Rule> = rules.iter().collect();
        ordered.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));

        'outer: for r in ordered {
            let matches = matcher.find(model, &r.lhs);
            for m in matches {
                let app = RuleApplication {
                    rule_id: r.id.clone(),
                    matched_vertices: m.vertices.iter().map(|x| x.0).collect(),
                    matched_edges: m.edges.iter().map(|x| x.0).collect(),
                    created_ids: Vec::new(),
                    deleted_ids: Vec::new(),
                };
                apps.push(app);
                if apps.len() >= cfg.max_applications {
                    break 'outer;
                }
            }
        }
        apps
    }
}

#[cfg(feature = "io")]
pub mod prov {
    use super::executor::{Rule, RuleApplication};
    use serde_json::json;

    /// Write compile provenance (/compile/rules and /compile/sequence) to canonical HDF5 via dts-io.
    /// Returns Err(String) if writing fails.
    pub fn write_provenance(path: &str, rules: &[Rule], seq: &[RuleApplication]) -> Result<(), String> {
        // Map rules to dts-io RuleRecord
        let rr: Vec<dts_io::RuleRecord> = rules
            .iter()
            .map(|r| dts_io::RuleRecord {
                rule_id: r.id.clone(),
                lhs_json: json!({"name": r.lhs.name, "preds": r.lhs.preds, "attr_preds": r.lhs.attr_preds, "radius": r.lhs.radius.0}),
                rhs_json: json!({"name": r.rhs.name, "preds": r.rhs.preds, "attr_preds": r.rhs.attr_preds, "radius": r.rhs.radius.0}),
                side_conditions: r.side_conditions.clone(),
                version: r.version.clone(),
            })
            .collect();

        // Map sequence to dts-io SequenceRecord
        let sr: Vec<dts_io::SequenceRecord> = seq
            .iter()
            .enumerate()
            .map(|(idx, s)| dts_io::SequenceRecord {
                idx: idx as u64,
                rule_id: s.rule_id.clone(),
                match_ids: {
                    // Synthesize a simple match id list by concatenating vertices and edges.
                    let mut v = s.matched_vertices.clone();
                    v.extend_from_slice(&s.matched_edges);
                    v
                },
                created_ids: s.created_ids.clone(),
                deleted_ids: s.deleted_ids.clone(),
                timestamp: 0,
            })
            .collect();

        dts_io::write_compile_rules(path, &rr).map_err(|e| e.to_string())?;
        dts_io::write_compile_sequence(path, &sr).map_err(|e| e.to_string())?;
        Ok(())
    }
}

// Re-exports
pub use executor::{apply_rules, ExecConfig, Rule, RuleApplication};
pub use matcher::{Matcher, SimpleMatcher};
pub use pattern::{AttrPred, Match, Pattern, Radius, TypePred};

#[cfg(test)]
mod tests {
    use super::*;
    use dts_ir::Model;
    use serde_json::json;

    #[test]
    fn simple_matcher_returns_empty_on_empty_model() {
        let m = Model { vertices: vec![], edges: vec![], dialects: vec![] };
        let pat = Pattern::new("noop").with_radius(1).with_type(TypePred::VertexType("Neuron".into()));
        let finder = SimpleMatcher::default();
        let res = finder.find(&m, &pat);
        assert!(res.is_empty());
    }

    #[test]
    fn executor_produces_no_apps_with_empty_matcher() {
        let m = Model { vertices: vec![], edges: vec![], dialects: vec![] };
        let lhs = Pattern::new("lhs").with_radius(1).with_attr_eq("k", json!(1));
        let rhs = Pattern::new("rhs").with_radius(1);
        let rule = Rule::new("R1", lhs, rhs).with_priority(10);
        let apps = apply_rules(&SimpleMatcher::default(), &m, &[rule], ExecConfig::default());
        assert!(apps.is_empty());
    }
}