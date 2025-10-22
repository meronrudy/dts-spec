#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::{
    engine::EventId, Engine, EngineConfig, EngineMode, Event, EventKind, RngAlgorithm, RngManager,
    RngStreamId, SimulationResult,
};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Clone)]
struct QItem(Event);

// Min-heap by time, then by id for deterministic tie-breaking
impl PartialEq for QItem {
    fn eq(&self, other: &Self) -> bool {
        self.0.t == other.0.t && self.0.id == other.0.id
    }
}
impl Eq for QItem {}
impl PartialOrd for QItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for QItem {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse for min-heap using BinaryHeap (max-heap)
        other
            .0
            .t
            .partial_cmp(&self.0.t)
            .unwrap_or(Ordering::Equal)
            .then_with(|| other.0.id.cmp(&self.0.id))
    }
}

pub struct EdEngine {
    pub rng: RngManager,
}

impl EdEngine {
    pub fn new() -> Self {
        Self { rng: RngManager::new() }
    }
}

impl Engine for EdEngine {
    fn run(&mut self, cfg: EngineConfig) -> crate::EngineOutcome {
        let mut heap = BinaryHeap::<QItem>::new();
        // Seed initial event
        heap.push(QItem(Event { id: EventId(1), t: 0.0, kind: EventKind::Timer, payload: 0 }));

        // Ensure default rng stream exists if sampling mode
        if matches!(cfg.mode, EngineMode::Sampled) {
            self.rng.ensure_stream(RngStreamId(0), RngAlgorithm::Xoshiro256pp, 0xDEADBEEFCAFEBABE);
        }

        let mut events = Vec::with_capacity(1024);
        while let Some(QItem(ev)) = heap.pop() {
            events.push(ev.clone());
            if events.len() >= cfg.max_events {
                break;
            }

            // Deterministic scheduling: produce one next event
            // If sampled mode, use rng to jitter next time; otherwise fixed +0.01
            let next_dt = if matches!(cfg.mode, EngineMode::Sampled) {
                // small jitter in [0, 1e-3)
                1e-3 * self.rng.next_f64(RngStreamId(0))
            } else {
                1e-2
            };
            let next = Event {
                id: EventId(ev.id.0 + 1),
                t: ev.t + next_dt,
                kind: EventKind::Timer,
                payload: 0,
            };
            heap.push(QItem(next));
        }

        let ledger = self.rng.ledger.clone();
        Ok(SimulationResult { events, ledger, eps_num: 0.0, sigma_sched: 0.0 })
    }
}

impl Default for EdEngine {
    fn default() -> Self {
        Self::new()
    }
}
