#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::pcausal::p_causal;
use dts_ir::units::units::{meter, meter_per_second, second};
use dts_ir::{Length, Time, Velocity};

#[derive(Debug, Clone)]
pub struct CausalInputs {
    pub pre_eid: u64,
    pub post_eid: u64,
    pub delta_x: Length,
    pub c: Velocity,
    pub mu_dt: Time,
    pub sigma_dt: Time,
}

#[derive(Debug, Clone)]
pub struct CausalRecord {
    pub pre_eid: u64,
    pub post_eid: u64,
    pub delta_x_m: f64,
    pub c_mps: f64,
    pub mu_dt_s: f64,
    pub sigma_dt_s: f64,
    pub lambda: f64,
    pub tau: f64,
    pub p_causal: f64,
}

pub fn build_causal_records(inputs: &[CausalInputs]) -> Vec<CausalRecord> {
    inputs
        .iter()
        .map(|i| {
            let sigma = i.sigma_dt.get::<second>().max(1e-12);
            let mu = i.mu_dt.get::<second>();
            let dx = i.delta_x.get::<meter>();
            let vc = i.c.get::<meter_per_second>();
            let tau = (dx / vc) / sigma;
            let lambda = (mu / sigma).powi(2);
            let p = p_causal(i.mu_dt, i.sigma_dt, i.delta_x, i.c);
            CausalRecord {
                pre_eid: i.pre_eid,
                post_eid: i.post_eid,
                delta_x_m: dx,
                c_mps: vc,
                mu_dt_s: mu,
                sigma_dt_s: sigma,
                lambda,
                tau,
                p_causal: p,
            }
        })
        .collect()
}
