#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::{
    engine::EventId, Engine, EngineConfig, EngineMode, Event, EventKind, RngAlgorithm, RngManager,
    RngStreamId, SimulationResult,
};

pub struct FixedDtEngine {
    pub rng: RngManager,
    pub sigma_sched: f64, // placeholder for accumulated discretization variance
    pub eps_num: f64,     // placeholder for numeric epsilon budget
}

impl FixedDtEngine {
    pub fn new() -> Self {
        Self { rng: RngManager::new(), sigma_sched: 0.0, eps_num: 0.0 }
    }
}

impl Engine for FixedDtEngine {
    fn run(&mut self, cfg: EngineConfig) -> crate::EngineOutcome {
        let mut t = 0.0_f64;
        let mut events = Vec::with_capacity(1024);

        if matches!(cfg.mode, EngineMode::Sampled) {
            self.rng.ensure_stream(
                RngStreamId(1),
                RngAlgorithm::Xoshiro256pp,
                0xA11CE55A1D5EED_u64,
            );
        }

        for i in 0..cfg.max_events {
            events.push(Event {
                id: EventId((i as u64) + 1),
                t,
                kind: EventKind::Timer,
                payload: 0,
            });

            // In sampled mode, allow tiny random perturbation around dt to simulate scheduler noise contribution
            let jitter = if matches!(cfg.mode, EngineMode::Sampled) {
                1e-4 * (self.rng.next_f64(RngStreamId(1)) - 0.5)
            } else {
                0.0
            };
            t += cfg.dt + jitter;

            // Track placeholders (no real numerics yet)
            self.sigma_sched += jitter * jitter;
            self.eps_num += jitter.abs();
        }

        let ledger = self.rng.ledger.clone();
        Ok(SimulationResult { events, ledger, eps_num: self.eps_num, sigma_sched: self.sigma_sched })
    }
}

impl Default for FixedDtEngine {
    fn default() -> Self {
        Self::new()
    }
}
