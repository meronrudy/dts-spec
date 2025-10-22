#![allow(non_local_definitions)]
#![deny(warnings)]

use crate::schema::*;
use hdf5::H5Type;
use hdf5::File;
use hdf5::types::{VarLenArray, VarLenUnicode};
use std::str::FromStr;

#[allow(non_local_definitions)]
#[derive(H5Type, Clone, Copy, Debug)]
#[repr(C)]
pub struct EventRow {
    pub eid: u64,
    pub loc_id: u64,
    pub t_obs_s: f64,
    pub t_mu_s: f64,
    pub t_sigma_s: f64,
    pub valid_time: u8, // 0/1
    pub txn_time: u64,
    pub stream_id: u64,
}

pub fn write_events(path: &str, rows: &[EventRow]) -> hdf5::Result<()> {
    // Open rw if exists, otherwise create new file
    let file = match File::open_rw(path) {
        Ok(f) => f,
        Err(_) => File::create(path)?,
    };

    // Ensure /traces group exists
    if file.group(GROUP_TRACES).is_err() {
        file.create_group(GROUP_TRACES)?;
    }

    // If dataset exists and we are going to change its length, remove it to avoid shape mismatches.
    let ds_exists = file.dataset(DS_EVENTS).is_ok();

    // Empty write: ensure empty dataset exists
    if rows.is_empty() {
        if ds_exists {
            // Recreate as empty to normalize state
            let _ = file.unlink(DS_EVENTS);
        }
        let empty: &[VarLenArray<f64>] = &[];
        file.new_dataset_builder()
            .with_data(&empty)
            .create(DS_EVENTS)?;
        return Ok(());
    }

    // Non-empty: pack rows as varlen arrays
    let packed: Vec<VarLenArray<f64>> = rows
        .iter()
        .map(|r| {
            let arr = [
                r.eid as f64,
                r.loc_id as f64,
                r.t_obs_s,
                r.t_mu_s,
                r.t_sigma_s,
                r.valid_time as f64,
                r.txn_time as f64,
                r.stream_id as f64,
            ];
            VarLenArray::from_slice(&arr)
        })
        .collect();

    if ds_exists {
        file.unlink(DS_EVENTS)?;
    }

    file.new_dataset_builder()
        .with_data(&packed)
        .chunk((std::cmp::max(1, packed.len()),))
        .create(DS_EVENTS)?;
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub struct CausalRow {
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

pub fn write_causal(path: &str, rows: &[CausalRow]) -> hdf5::Result<()> {
    // Open rw if exists, otherwise create new file
    let file = match File::open_rw(path) {
        Ok(f) => f,
        Err(_) => File::create(path)?,
    };

    // Ensure /traces group exists
    if file.group(GROUP_TRACES).is_err() {
        file.create_group(GROUP_TRACES)?;
    }

    let ds_exists = file.dataset(DS_CAUSAL).is_ok();

    if rows.is_empty() {
        if ds_exists {
            let _ = file.unlink(DS_CAUSAL);
        }
        let empty: &[VarLenArray<f64>] = &[];
        file.new_dataset_builder()
            .with_data(&empty)
            .create(DS_CAUSAL)?;
        return Ok(());
    }

    // Pack rows into a 1D varlen array dataset to avoid compound-type issues
    let packed: Vec<VarLenArray<f64>> = rows
        .iter()
        .map(|r| {
            let arr = [
                r.pre_eid as f64,
                r.post_eid as f64,
                r.delta_x_m,
                r.c_mps,
                r.mu_dt_s,
                r.sigma_dt_s,
                r.lambda,
                r.tau,
                r.p_causal,
            ];
            VarLenArray::from_slice(&arr)
        })
        .collect();

    if ds_exists {
        file.unlink(DS_CAUSAL)?;
    }

    file.new_dataset_builder()
        .with_data(&packed)
        .chunk((std::cmp::max(1, packed.len()),))
        .create(DS_CAUSAL)?;
    Ok(())
}

/// RNG ledger row (used for API surface; IO is JSON-per-row via VarLenUnicode)
#[derive(Clone, Debug)]
pub struct RngRow {
    pub stream_id: u64,
    pub algorithm: String,
    pub seed64: u64,
    pub call_index: u64,
}

pub fn write_rng(path: &str, rows: &[RngRow]) -> hdf5::Result<()> {
    // Open rw if exists, otherwise create new file
    let file = match File::open_rw(path) {
        Ok(f) => f,
        Err(_) => File::create(path)?,
    };

    // Ensure /traces group exists
    if file.group(GROUP_TRACES).is_err() {
        file.create_group(GROUP_TRACES)?;
    }

    // Pack rows as JSON strings to avoid compound+varlen issues
    let json_rows: Vec<VarLenUnicode> = rows
        .iter()
        .map(|r| {
            let obj = serde_json::json!({
                "stream_id": r.stream_id,
                "algorithm": r.algorithm,
                "seed64": r.seed64,
                "call_index": r.call_index
            });
            let s = serde_json::to_string(&obj).unwrap_or_else(|_| "null".to_string());
            VarLenUnicode::from_str(&s).unwrap()
        })
        .collect();

    // Create dataset if not exists, else overwrite its data
    let ds = match file.dataset(DS_RNG) {
        Ok(ds) => ds,
        Err(_) => {
            if json_rows.is_empty() {
                let empty: &[VarLenUnicode] = &[];
                file.new_dataset_builder()
                    .with_data(&empty)
                    .create(DS_RNG)?
            } else {
                file.new_dataset_builder()
                    .with_data(&json_rows)
                    .chunk((std::cmp::max(1, json_rows.len()),))
                    .create(DS_RNG)?
            }
        }
    };

    if !json_rows.is_empty() {
        ds.write(&json_rows)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn causal_write_and_count_rows() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap();

        let rows = vec![
            CausalRow {
                pre_eid: 1,
                post_eid: 2,
                delta_x_m: 0.01,
                c_mps: 1.0,
                mu_dt_s: 0.02,
                sigma_dt_s: 0.005,
                lambda: (0.02_f64 / 0.005_f64).powi(2),
                tau: (0.01 / 1.0) / 0.005,
                p_causal: 0.9,
            },
            CausalRow {
                pre_eid: 2,
                post_eid: 3,
                delta_x_m: 0.02,
                c_mps: 1.0,
                mu_dt_s: 0.03,
                sigma_dt_s: 0.010,
                lambda: (0.03_f64 / 0.010_f64).powi(2),
                tau: (0.02 / 1.0) / 0.010,
                p_causal: 0.7,
            },
            CausalRow {
                pre_eid: 3,
                post_eid: 4,
                delta_x_m: 0.03,
                c_mps: 1.0,
                mu_dt_s: 0.04,
                sigma_dt_s: 0.020,
                lambda: (0.04_f64 / 0.020_f64).powi(2),
                tau: (0.03 / 1.0) / 0.020,
                p_causal: 0.5,
            },
        ];

        // Write causal rows
        write_causal(path, &rows).unwrap();

        // Verify dataset exists and row count matches
        let size = hdf5::File::open(path)
            .and_then(|f| f.dataset(crate::schema::DS_CAUSAL))
            .map(|ds| ds.size())
            .unwrap();
        assert_eq!(size, rows.len());

        // Read back and verify some fields
        let read_rows: Vec<VarLenArray<f64>> = File::open(path)
            .and_then(|f| f.dataset(crate::schema::DS_CAUSAL))
            .unwrap()
            .read_1d()
            .unwrap()
            .to_vec();

        assert_eq!(read_rows.len(), rows.len());
        let r0 = read_rows[0].as_slice();
        let r1 = read_rows[1].as_slice();
        assert_eq!(r0.len(), 9);
        assert_eq!(r1.len(), 9);
        // pre_eid, post_eid are stored as f64 for IO; cast back for checks
        assert_eq!(r0[0] as u64, 1);
        assert_eq!(r1[1] as u64, 3);
        assert!((0.0..=1.0).contains(&r0[8]));
    }
}


#[cfg(test)]
mod rng_tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn rng_write_and_count_rows() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap();

        let rows = vec![
            RngRow { stream_id: 42, algorithm: "xoshiro256**".to_string(), seed64: 0xDEADBEEF, call_index: 0 },
            RngRow { stream_id: 42, algorithm: "xoshiro256**".to_string(), seed64: 0xDEADBEEF, call_index: 1 },
        ];

        write_rng(path, &rows).unwrap();

        let size = hdf5::File::open(path)
            .and_then(|f| f.dataset(crate::schema::DS_RNG))
            .map(|ds| ds.size())
            .unwrap();

        assert_eq!(size, rows.len());
    }
}
