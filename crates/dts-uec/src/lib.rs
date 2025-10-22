#![deny(warnings)]
#![forbid(unsafe_code)]

pub mod causal_table;
pub mod pcausal;

 // New runtime modules
pub mod engine;
pub mod replay;
pub mod rng;
pub mod runtime_ed;
pub mod runtime_fixed;
pub mod equiv;

pub use causal_table::{build_causal_records, CausalInputs, CausalRecord};
pub use pcausal::{p_causal, p_causal_batch};

 // Runtime re-exports
pub use engine::{
    Engine, EngineConfig, EngineMode, EngineOutcome, Event, EventKind, SimulationResult,
};
pub use replay::{ReplayEntry, ReplayLedger};
pub use rng::{RngAlgorithm, RngManager, RngStreamId};
pub use runtime_ed::EdEngine;
pub use runtime_fixed::FixedDtEngine;
pub use equiv::{EquivalenceReport, measure_equivalence};
