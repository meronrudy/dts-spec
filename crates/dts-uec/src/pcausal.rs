#![deny(warnings)]
#![forbid(unsafe_code)]

use dts_ir::units::units::{meter, meter_per_second, second};
use dts_ir::{Length, Time, Velocity};
use rayon::prelude::*;
use statrs::distribution::{ContinuousCDF, Normal};

#[inline]
fn safe_ratio(n: f64, d: f64, eps: f64) -> f64 {
    if d.abs() < eps {
        n / eps.copysign(d)
    } else {
        n / d
    }
}

/// Compute lambda and tau (unitless) from unitful inputs.
#[inline]
fn lambda_tau(mu_dt: Time, sigma_dt: Time, delta_x: Length, c: Velocity) -> (f64, f64) {
    let sigma = sigma_dt.get::<second>();
    let mu = mu_dt.get::<second>();
    let dx = delta_x.get::<meter>();
    let vc = c.get::<meter_per_second>();
    let eps = 1e-15;
    let tau = safe_ratio(safe_ratio(dx, vc, eps), sigma, eps); // (dx/c)/sigma
    let lambda = safe_ratio(mu, sigma, eps).powi(2);
    (lambda, tau)
}

#[inline]
/// p_causal as survival of noncentral chi-square with df=1 at x=tau^2:
/// For df=1 and noncentrality lambda=(mu/sigma)^2 with signed k=mu/sigma,
/// the survival has closed form: 2 - Phi(tau - k) - Phi(tau + k).
pub fn p_causal(mu_dt: Time, sigma_dt: Time, delta_x: Length, c: Velocity) -> f64 {
    let (_, tau) = lambda_tau(mu_dt, sigma_dt, delta_x, c);
    let sigma = sigma_dt.get::<second>();
    let mu = mu_dt.get::<second>();
    let eps = 1e-15;
    let s = if sigma.abs() < eps { eps.copysign(sigma) } else { sigma };
    let k = mu / s;

    let a = tau - k;
    let b = tau + k;

    let std_norm = Normal::new(0.0, 1.0).expect("valid params");
    let cdf_a = std_norm.cdf(a);
    let cdf_b = std_norm.cdf(b);
    let p = 2.0 - cdf_a - cdf_b;
    if p.is_nan() {
        0.0
    } else {
        p.clamp(0.0, 1.0)
    }
}

/// Vectorized batch version.
pub fn p_causal_batch(
    mu_dt: &[Time],
    sigma_dt: &[Time],
    delta_x: &[Length],
    c: &[Velocity],
) -> Vec<f64> {
    assert!(
        mu_dt.len() == sigma_dt.len() && mu_dt.len() == delta_x.len() && mu_dt.len() == c.len()
    );
    (0..mu_dt.len())
        .into_par_iter()
        .map(|i| p_causal(mu_dt[i], sigma_dt[i], delta_x[i], c[i]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use dts_ir::units::units::{meter, meter_per_second, second};
    use rand::distributions::Distribution as RandDistribution;
    use rand::SeedableRng;
    use rand_distr::Normal as RNormal;
    use rand_xoshiro::Xoshiro256PlusPlus;

    // Monte Carlo estimator for df=1 noncentral chi-square survival at x = tau^2:
    // P(|T| >= dx/c) where T ~ N(mu, sigma) <=> P(|Z + k| >= tau) with k=mu/sigma, tau=(dx/c)/sigma.
    fn mc_p_causal(mu: f64, sigma: f64, dx: f64, vc: f64, n: usize, seed: u64) -> f64 {
        let mut rng = Xoshiro256PlusPlus::seed_from_u64(seed);
        let target = dx / vc;
        let mut count = 0usize;
        let normal = RNormal::new(mu, sigma).unwrap();
        for _ in 0..n {
            let t: f64 = normal.sample(&mut rng);
            if t.abs() >= target {
                count += 1;
            }
        }
        (count as f64) / (n as f64)
    }

    #[test]
    fn scalar_vs_mc_common_ranges() {
        // Typical ranges
        let cases: [(f64, f64, f64, f64); 3] = [
            (0.003_f64, 0.001_f64, 0.3_f64, 100.0_f64),
            (0.010_f64, 0.002_f64, 0.5_f64, 200.0_f64),
            (-0.002_f64, 0.001_f64, 0.15_f64, 150.0_f64),
        ];
        for (mu, sigma, dx, vc) in cases {
            let mu_t = Time::new::<second>(mu);
            let sg_t = Time::new::<second>(sigma.max(1e-6_f64)); // sigma >= 1e-6
            let dx_l = Length::new::<meter>(dx);
            let c_v = Velocity::new::<meter_per_second>(vc);
            let p = p_causal(mu_t, sg_t, dx_l, c_v);
            let pmc = mc_p_causal(mu, sigma.max(1e-6_f64), dx, vc, 200_000, 1234);
            assert_abs_diff_eq!(p, pmc, epsilon = 1e-3);
        }
    }

    #[test]
    fn batch_matches_scalar() {
        let mu = [0.003, 0.010, -0.002].map(Time::new::<second>);
        let sg = [0.001, 0.002, 0.001].map(Time::new::<second>);
        let dx = [0.3, 0.5, 0.15].map(Length::new::<meter>);
        let vc = [100.0, 200.0, 150.0].map(Velocity::new::<meter_per_second>);
        let out = p_causal_batch(&mu, &sg, &dx, &vc);
        for i in 0..out.len() {
            let s = p_causal(mu[i], sg[i], dx[i], vc[i]);
            assert_abs_diff_eq!(out[i], s, epsilon = 1e-12);
        }
    }
}
