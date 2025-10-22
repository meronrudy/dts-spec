#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::{RngAlgorithm, RngStreamId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayEntry {
    pub stream_id: RngStreamId,
    pub algorithm: RngAlgorithm,
    pub seed64: u64,
    pub call_index: u64,
    pub op: &'static str,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ReplayLedger {
    entries: Vec<ReplayEntry>,
}

impl ReplayLedger {
    pub fn log_create(&mut self, stream_id: RngStreamId, algorithm: RngAlgorithm, seed64: u64) {
        self.entries.push(ReplayEntry {
            stream_id,
            algorithm,
            seed64,
            call_index: u64::MAX,
            op: "create",
        });
    }

    pub fn log_call(
        &mut self,
        stream_id: RngStreamId,
        algorithm: RngAlgorithm,
        seed64: u64,
        call_index: u64,
        op: &'static str,
    ) {
        self.entries.push(ReplayEntry { stream_id, algorithm, seed64, call_index, op });
    }

    pub fn entries(&self) -> &[ReplayEntry] {
        &self.entries
    }
}
