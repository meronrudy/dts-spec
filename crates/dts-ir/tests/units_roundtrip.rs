#![deny(warnings)]
#![forbid(unsafe_code)]

use approx::assert_abs_diff_eq;
use dts_ir::{units::units as U, *};

#[test]
fn roundtrip_time_quantity() {
    let t = Time::new::<U::second>(1.2345);
    let q = Quantity::from_uom(t);
    assert_eq!(q.unit, Unit::Second);
    let t2 = q.to_time().expect("time");
    assert_abs_diff_eq!(t2.value, 1.2345, epsilon = 1e-12);
}

#[test]
fn roundtrip_length_quantity() {
    let x = Length::new::<U::meter>(3.5);
    let q = Quantity::from_uom(x);
    assert_eq!(q.unit, Unit::Meter);
    let x2 = q.to_length().expect("length");
    assert_abs_diff_eq!(x2.value, 3.5, epsilon = 1e-12);
}

#[test]
fn model_serde_roundtrip() {
    let v = Vertex { id: 1, vtype: "neuron".into(), attrs: serde_json::json!({"thresh": 1.0}) };
    let e = Hyperedge {
        id: 2,
        etype: "syn".into(),
        src: vec![1],
        dst: vec![1],
        attrs: serde_json::json!({"w": 0.5}),
    };
    let m = Model { vertices: vec![v], edges: vec![e], dialects: vec!["uec-core".into()] };
    let s = serde_json::to_string_pretty(&m).unwrap();
    let m2: Model = serde_json::from_str(&s).unwrap();
    assert_eq!(m, m2);
}
