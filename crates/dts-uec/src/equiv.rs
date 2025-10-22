#![deny(warnings)]
#![forbid(unsafe_code)]

/// ED↔Δt equivalence scaffolding: report structure and measurer.
use crate::SimulationResult;

#[derive(Debug, Clone, PartialEq)]
pub struct EquivalenceReport {
    pub ed_events: usize,
    pub dt_events: usize,
    pub length_equal: bool,
    pub max_time_diff_ns: i64,
    pub eps_num: f64,
    pub sigma_sched: f64,
}

/// Measure simple equivalence between an ED and a Δt SimulationResult.
/// - Compares aligned events by index, computing maximum absolute time delta in ns.
/// - Carries through epsilon (numeric) and scheduler variance from the Δt run.
/// This is a scaffold; future versions will compare payloads and kinds.
pub fn measure_equivalence(ed: &SimulationResult, dt: &SimulationResult) -> EquivalenceReport {
    let ed_len = ed.events.len();
    let dt_len = dt.events.len();
    let min_len = core::cmp::min(ed_len, dt_len);
    let mut max_diff_ns: i64 = 0;
    for i in 0..min_len {
        let a = ed.events[i].t;
        let b = dt.events[i].t;
        let dn = ((a - b) * 1e9).round() as i64;
        let ad = dn.abs();
        if ad > max_diff_ns {
            max_diff_ns = ad;
        }
    }
    EquivalenceReport {
        ed_events: ed_len,
        dt_events: dt_len,
        length_equal: ed_len == dt_len,
        max_time_diff_ns: max_diff_ns,
        eps_num: dt.eps_num,
        sigma_sched: dt.sigma_sched,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, EngineConfig, EngineMode, EdEngine, FixedDtEngine};

    #[test]
    fn ed_fixed_dt_equivalence_parametric_zero_diff_with_matched_dt() {
        // Configure both engines to advance by 10ms per event
        let cfg = EngineConfig { mode: EngineMode::Parametric, max_events: 256, dt: 1e-2 };
        let mut ed = EdEngine::new();
        let mut fx = FixedDtEngine::new();
        let ed_res = ed.run(cfg).expect("ed run ok");
        let fx_res = fx.run(cfg).expect("fixed dt run ok");

        let rep = measure_equivalence(&ed_res, &fx_res);
        assert!(rep.length_equal, "event count mismatch: {} vs {}", rep.ed_events, rep.dt_events);
        assert_eq!(rep.max_time_diff_ns, 0, "expected identical timelines when dt matches ED step");
        assert_eq!(rep.eps_num, 0.0);
        assert_eq!(rep.sigma_sched, 0.0);
    }
}