#![deny(warnings)]
#![forbid(unsafe_code)]

use dts_uec::{build_causal_records, CausalInputs};
use dts_ir::units::units::{meter, meter_per_second, second};
use dts_ir::{Length, Time, Velocity};
use dts_io::{write_causal, CausalRow};
use tempfile::NamedTempFile;
use hdf5::File;

#[test]
fn export_causal_end_to_end() {
    let inputs = vec![
        CausalInputs {
            pre_eid: 1,
            post_eid: 2,
            delta_x: Length::new::<meter>(0.03),
            c: Velocity::new::<meter_per_second>(200.0),
            mu_dt: Time::new::<second>(0.004),
            sigma_dt: Time::new::<second>(0.001),
        },
        CausalInputs {
            pre_eid: 2,
            post_eid: 3,
            delta_x: Length::new::<meter>(0.05),
            c: Velocity::new::<meter_per_second>(150.0),
            mu_dt: Time::new::<second>(0.007),
            sigma_dt: Time::new::<second>(0.002),
        },
        CausalInputs {
            pre_eid: 3,
            post_eid: 4,
            delta_x: Length::new::<meter>(0.02),
            c: Velocity::new::<meter_per_second>(250.0),
            mu_dt: Time::new::<second>(-0.002),
            sigma_dt: Time::new::<second>(0.001),
        },
    ];

    let recs = build_causal_records(&inputs);
    let rows: Vec<CausalRow> = recs
        .iter()
        .map(|r| CausalRow {
            pre_eid: r.pre_eid,
            post_eid: r.post_eid,
            delta_x_m: r.delta_x_m,
            c_mps: r.c_mps,
            mu_dt_s: r.mu_dt_s,
            sigma_dt_s: r.sigma_dt_s,
            lambda: r.lambda,
            tau: r.tau,
            p_causal: r.p_causal,
        })
        .collect();

    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();
    write_causal(path, &rows).unwrap();

    let size = File::open(path)
        .and_then(|f| f.dataset(dts_io::schema::DS_CAUSAL))
        .map(|ds| ds.size())
        .unwrap();
    assert_eq!(size, rows.len());
}