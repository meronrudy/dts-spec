#![deny(warnings)]
#![forbid(unsafe_code)]

use dts_io::{read_model, validate, write_model};
use dts_ir::{Hyperedge, Model, Vertex};
use tempfile::NamedTempFile;

#[test]
fn model_roundtrip_and_validate() {
    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    let m = Model {
        vertices: vec![
            Vertex { id: 1, vtype: "neuron".into(), attrs: serde_json::json!({ "thresh": 1.0 }) },
            Vertex { id: 2, vtype: "sensor".into(), attrs: serde_json::json!({}) },
        ],
        edges: vec![Hyperedge {
            id: 10,
            etype: "syn".into(),
            src: vec![1],
            dst: vec![2],
            attrs: serde_json::json!({ "w": 0.5 }),
        }],
        dialects: vec!["uec-core".into()],
    };

    write_model(path, &m).unwrap();
    validate(path).unwrap();
    let m2 = read_model(path).unwrap();
    assert_eq!(m.vertices, m2.vertices);
    assert_eq!(m.edges, m2.edges);
}

#[test]
fn validate_fails_when_missing_required_dataset() {
    // Create a file with only vertices to force a failure on /model/hyperedges
    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    let m = Model {
        vertices: vec![Vertex { id: 1, vtype: "only_vertex".into(), attrs: serde_json::json!({}) }],
        edges: vec![],
        dialects: vec![],
    };

    // Manually create file and write only vertices dataset by calling write_model then deleting hyperedges
    // Simpler approach: write full model then delete hyperedges dataset via low-level HDF5 API.
    write_model(path, &m).unwrap();

    // Remove the hyperedges dataset to simulate missing required dataset
    {
        let file = hdf5::File::open_rw(path).unwrap();
        if let Ok(eds) = file.dataset("/model/hyperedges") {
            // Unlink the dataset from the file
            let _ = file.unlink(&eds.name());
        }
    }

    let err = validate(path).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("missing dataset") || msg.contains("Missing"),
        "unexpected error message: {msg}"
    );
}


use dts_io::{write_events, write_causal, EventRow, CausalRow};
use hdf5::File;


#[test]
fn events_empty_zero_len_dataset() {
    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    let rows: Vec<EventRow> = Vec::new();
    write_events(path, &rows).unwrap();

    let file = File::open(path).unwrap();
    let ds = file.dataset("/traces/events").unwrap();
    let sz = ds.size();
    assert_eq!(sz, 0, "expected zero-length events dataset; got {sz}");
}

#[test]
fn causal_empty_zero_len_dataset() {
    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    let rows: Vec<CausalRow> = Vec::new();
    write_causal(path, &rows).unwrap();

    let file = File::open(path).unwrap();
    let ds = file.dataset("/traces/causal").unwrap();
    let sz = ds.size();
    assert_eq!(sz, 0, "expected zero-length causal dataset; got {sz}");
}

#[test]
fn events_empty_then_nonempty_rewrite_works() {
    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    // First write empty
    let empty: Vec<EventRow> = Vec::new();
    write_events(path, &empty).unwrap();

    // Then write a single event row
    let one = vec![EventRow {
        eid: 42,
        loc_id: 7,
        t_obs_s: 0.123,
        t_mu_s: 0.123,
        t_sigma_s: 0.0,
        valid_time: 1u8,
        txn_time: 0u64,
        stream_id: 0u64,
    }];
    write_events(path, &one).unwrap();

    let file = File::open(path).unwrap();
    let ds = file.dataset("/traces/events").unwrap();
    let sz = ds.size();
    assert_eq!(sz, 1, "expected dataset to grow after non-empty rewrite; got {sz}");
}

#[test]
fn causal_empty_then_nonempty_rewrite_works() {
    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap();

    // First write empty
    let empty: Vec<CausalRow> = Vec::new();
    write_causal(path, &empty).unwrap();

    // Then write a single causal row
    let one = vec![CausalRow {
        pre_eid: 1,
        post_eid: 2,
        delta_x_m: 0.01,
        c_mps: 1.0,
        mu_dt_s: 0.02,
        sigma_dt_s: 0.005,
        lambda: (0.02_f64 / 0.005_f64).powi(2),
        tau: (0.01 / 1.0) / 0.005,
        p_causal: 0.9,
    }];
    write_causal(path, &one).unwrap();

    let file = File::open(path).unwrap();
    let ds = file.dataset("/traces/causal").unwrap();
    let sz = ds.size();
    assert_eq!(sz, 1, "expected dataset to grow after non-empty rewrite; got {sz}");
}
