#![deny(warnings)]
#![forbid(unsafe_code)]

use dts_uec::{EdEngine, Engine, EngineConfig, EngineMode, FixedDtEngine};

fn normalize(ev: &dts_uec::Event) -> (u64, i64, u8, u64) {
    // Convert time to nanoseconds for exact comparison across runs
    let tn = (ev.t * 1e9).round() as i64;
    let kind = match ev.kind {
        dts_uec::EventKind::Spike => 1,
        dts_uec::EventKind::Timer => 2,
        dts_uec::EventKind::Custom(x) => 10 + x,
    };
    (ev.id.0, tn, kind, ev.payload)
}

#[test]
fn ed_parametric_is_deterministic_and_no_rng() {
    let mut e1 = EdEngine::new();
    let mut e2 = EdEngine::new();
    let cfg = EngineConfig { mode: EngineMode::Parametric, max_events: 100, dt: 1e-3 };
    let r1 = e1.run(cfg).expect("ed parametric run 1 ok");
    let r2 = e2.run(cfg).expect("ed parametric run 2 ok");

    assert!(r1.ledger.entries().is_empty());
    assert!(r2.ledger.entries().is_empty());
    assert_eq!(r1.events.len(), r2.events.len());
    for (a, b) in r1.events.iter().zip(r2.events.iter()) {
        assert_eq!(normalize(a), normalize(b));
    }
}

#[test]
fn ed_sampled_replay_is_identical() {
    let cfg = EngineConfig { mode: EngineMode::Sampled, max_events: 200, dt: 1e-3 };

    let mut e1 = EdEngine::new();
    let r1 = e1.run(cfg).expect("ed sampled run 1 ok");

    // Re-run should be identical because engines seed their streams deterministically in this scaffold
    let mut e2 = EdEngine::new();
    let r2 = e2.run(cfg).expect("ed sampled run 2 ok");

    assert_eq!(r1.ledger.entries(), r2.ledger.entries());
    assert_eq!(r1.events.len(), r2.events.len());
    for (a, b) in r1.events.iter().zip(r2.events.iter()) {
        assert_eq!(normalize(a), normalize(b));
    }
}

#[test]
fn fixed_dt_parametric_is_deterministic_and_no_rng() {
    let mut e1 = FixedDtEngine::new();
    let mut e2 = FixedDtEngine::new();
    let cfg = EngineConfig { mode: EngineMode::Parametric, max_events: 128, dt: 1e-4 };
    let r1 = e1.run(cfg).expect("fixed-dt parametric run 1 ok");
    let r2 = e2.run(cfg).expect("fixed-dt parametric run 2 ok");

    assert!(r1.ledger.entries().is_empty());
    assert!(r2.ledger.entries().is_empty());
    for (a, b) in r1.events.iter().zip(r2.events.iter()) {
        assert_eq!(normalize(a), normalize(b));
    }
}

#[test]
fn rng_ledger_hdf5_roundtrip() {
    use dts_io::{write_rng, RngRow};
    use tempfile::NamedTempFile;

    // Run sampled ED engine to generate RNG ledger
    let cfg = EngineConfig { mode: EngineMode::Sampled, max_events: 32, dt: 1e-3 };
    let mut eng = EdEngine::new();
    let res = eng.run(cfg).expect("ed sampled run ok");

    // Map ledger entries to IO rows
    let rows: Vec<RngRow> = res
        .ledger
        .entries()
        .iter()
        .map(|e| RngRow {
            stream_id: e.stream_id.0,
            algorithm: match e.algorithm {
                dts_uec::RngAlgorithm::Xoshiro256pp => "xoshiro256pp".to_string(),
            },
            seed64: e.seed64,
            call_index: e.call_index,
        })
        .collect();

    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    write_rng(path, &rows).expect("write rng ledger to hdf5");

    // Verify dataset size equals number of rows written
    let sz = hdf5::File::open(path)
        .and_then(|f| f.dataset(dts_io::schema::DS_RNG))
        .map(|ds| ds.size())
        .expect("open rng dataset");
    assert_eq!(sz, rows.len());
}
