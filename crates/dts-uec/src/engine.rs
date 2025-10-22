#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::ReplayLedger;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineMode {
    Parametric, // default: no sampling; events are computed deterministically
    Sampled,    // sampling allowed; rng manager must be used for randomness
}

#[derive(Debug, Clone, Copy)]
pub struct EngineConfig {
    pub mode: EngineMode,
    pub max_events: usize,
    pub dt: f64, // only used by Fixed-Δt
}

impl Default for EngineConfig {
    fn default() -> Self {
        EngineConfig { mode: EngineMode::Parametric, max_events: 100_000, dt: 1e-3 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    Spike,
    Timer,
    Custom(u8),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub id: EventId,
    pub t: f64, // simulation time (seconds)
    pub kind: EventKind,
    pub payload: u64, // placeholder for entity id
}

#[derive(Debug, Clone)]
pub struct SimulationResult {
    pub events: Vec<Event>,
    pub ledger: ReplayLedger,
    // Equivalence scaffolding metrics (placeholders; ED emits zeros)
    pub eps_num: f64,
    pub sigma_sched: f64,
}

pub trait Engine {
    fn run(&mut self, cfg: EngineConfig) -> EngineOutcome;
}

pub type EngineOutcome = Result<SimulationResult, String>;
