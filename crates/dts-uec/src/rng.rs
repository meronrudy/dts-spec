#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::ReplayLedger;
use rand::{RngCore, SeedableRng};
use rand_xoshiro::Xoshiro256PlusPlus;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RngStreamId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RngAlgorithm {
    Xoshiro256pp,
}

#[derive(Debug)]
struct Stream {
    alg: RngAlgorithm,
    seed: u64,
    engine: Xoshiro256PlusPlus,
    call_index: u64,
}

#[derive(Debug, Default)]
pub struct RngManager {
    streams: HashMap<RngStreamId, Stream>,
    pub ledger: ReplayLedger,
}

impl RngManager {
    pub fn new() -> Self {
        Self { streams: HashMap::new(), ledger: ReplayLedger::default() }
    }

    pub fn ensure_stream(&mut self, id: RngStreamId, alg: RngAlgorithm, seed: u64) {
        self.streams.entry(id).or_insert_with(|| {
            let engine = Xoshiro256PlusPlus::seed_from_u64(seed);
            self.ledger.log_create(id, alg, seed);
            Stream { alg, seed, engine, call_index: 0 }
        });
    }

    pub fn next_u64(&mut self, id: RngStreamId) -> u64 {
        let s = self.streams.get_mut(&id).expect("stream must exist");
        let v = s.engine.next_u64();
        self.ledger.log_call(id, s.alg, s.seed, s.call_index, "next_u64");
        s.call_index += 1;
        v
    }

    pub fn next_f64(&mut self, id: RngStreamId) -> f64 {
        // Produce uniform in [0,1)
        let bits = self.next_u64(id) >> 11;
        (bits as f64) * (1.0 / (1u64 << 53) as f64)
    }
}
