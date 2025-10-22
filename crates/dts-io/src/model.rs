#![allow(non_local_definitions)]
#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::schema::*;
use dts_ir::Model;
use hdf5::File;
use hdf5::types::VarLenUnicode;
use serde_json::Value;
use std::str::FromStr;

// Store model rows as JSON strings to avoid compound-type varlen issues in HDF5.
// Vertices dataset contains JSON objects: { "id": u64, "type": String, "attrs": Value }
// Hyperedges dataset contains JSON objects: { "id": u64, "type": String, "src": [u64], "dst": [u64], "attrs": Value }

pub fn write_model(path: &str, model: &Model) -> hdf5::Result<()> {
    let file = File::create(path)?;
    if file.group(GROUP_MODEL).is_err() {
        file.create_group(GROUP_MODEL)?;
    }

    // Pack vertices as JSON strings
    let vjson: Vec<VarLenUnicode> = model
        .vertices
        .iter()
        .map(|v| {
            // Build JSON object explicitly to avoid depending on Vertex serde traits
            let obj = serde_json::json!({
                "id": v.id,
                "type": v.vtype,
                "attrs": v.attrs
            });
            let s = serde_json::to_string(&obj).unwrap_or_else(|_| "null".to_string());
            VarLenUnicode::from_str(&s).unwrap()
        })
        .collect();

    // Pack hyperedges as JSON strings
    let ejson: Vec<VarLenUnicode> = model
        .edges
        .iter()
        .map(|e| {
            let obj = serde_json::json!({
                "id": e.id,
                "type": e.etype,
                "src": e.src,
                "dst": e.dst,
                "attrs": e.attrs
            });
            let s = serde_json::to_string(&obj).unwrap_or_else(|_| "null".to_string());
            VarLenUnicode::from_str(&s).unwrap()
        })
        .collect();

    // Create and write datasets
    {
        if vjson.is_empty() {
            // Create an empty dataset for vertices using type inferred from empty slice
            let empty: &[VarLenUnicode] = &[];
            let _ds = file
                .new_dataset_builder()
                .with_data(&empty)
                .create(DS_VERTICES)?;
        } else {
            let ds = file
                .new_dataset_builder()
                .with_data(&vjson)
                .chunk((vjson.len(),))
                .create(DS_VERTICES)?;
            ds.write(&vjson)?;
        }
    }
    {
        if ejson.is_empty() {
            // Create an empty dataset for hyperedges using type inferred from empty slice
            let empty: &[VarLenUnicode] = &[];
            let _ds = file
                .new_dataset_builder()
                .with_data(&empty)
                .create(DS_HYPEREDGES)?;
        } else {
            let ds = file
                .new_dataset_builder()
                .with_data(&ejson)
                .chunk((ejson.len(),))
                .create(DS_HYPEREDGES)?;
            ds.write(&ejson)?;
        }
    }

    Ok(())
}

pub fn read_model(path: &str) -> hdf5::Result<Model> {
    let file = File::open(path)?;
    let vds = file.dataset(DS_VERTICES)?;
    let eds = file.dataset(DS_HYPEREDGES)?;

    let vrows: Vec<VarLenUnicode> = vds.read_1d::<VarLenUnicode>()?.to_vec();
    let erows: Vec<VarLenUnicode> = eds.read_1d::<VarLenUnicode>()?.to_vec();

    let vertices = vrows
        .into_iter()
        .map(|vu| {
            let s = vu.to_string();
            let v: Value = serde_json::from_str(&s).unwrap_or(Value::Null);
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0);
            let vtype = v
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let attrs = v.get("attrs").cloned().unwrap_or(Value::Null);
            dts_ir::Vertex {
                id,
                vtype,
                attrs,
            }
        })
        .collect();

    let edges = erows
        .into_iter()
        .map(|eu| {
            let s = eu.to_string();
            let v: Value = serde_json::from_str(&s).unwrap_or(Value::Null);
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0);
            let etype = v
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let src: Vec<u64> = v
                .get("src")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_u64())
                        .map(|u| u as u64)
                        .collect()
                })
                .unwrap_or_default();
            let dst: Vec<u64> = v
                .get("dst")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_u64())
                        .map(|u| u as u64)
                        .collect()
                })
                .unwrap_or_default();
            let attrs = v.get("attrs").cloned().unwrap_or(Value::Null);
            dts_ir::Hyperedge {
                id,
                etype,
                src,
                dst,
                attrs,
            }
        })
        .collect();

    Ok(Model { vertices, edges, dialects: vec![] })
}
