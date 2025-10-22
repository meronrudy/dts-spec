#![deny(warnings)]
#![forbid(unsafe_code)]

use hdf5::types::VarLenUnicode;
use hdf5::File;
use crate::schema::{GROUP_COMPILE, DS_RULES, DS_SEQUENCE};
use std::path::Path;
use std::str::FromStr;

/// Row type for /compile/rules logical API (we serialize each row to JSON VarLenUnicode)
#[derive(Clone, Debug)]
pub struct RuleRecord {
    pub rule_id: String,
    pub lhs_json: serde_json::Value,
    pub rhs_json: serde_json::Value,
    pub side_conditions: serde_json::Value,
    pub version: String,
}

/// Row type for /compile/sequence logical API (we serialize each row to JSON VarLenUnicode)
#[derive(Clone, Debug)]
pub struct SequenceRecord {
    pub idx: u64,
    pub rule_id: String,
    pub match_ids: Vec<u64>,
    pub created_ids: Vec<u64>,
    pub deleted_ids: Vec<u64>,
    pub timestamp: u64,
}

/// Write /compile/rules as JSON-per-row VarLenUnicode.
/// Safe for empty->nonempty and nonempty->empty transitions by recreating the dataset.
pub fn write_compile_rules(path: &str, rows: &[RuleRecord]) -> hdf5::Result<()> {
    // Open rw if exists (avoid H5Fcreate while another handle is open), otherwise create new file
    let file = if Path::new(path).exists() {
        File::open_rw(path)?
    } else {
        File::create(path)?
    };

    // Ensure /compile group exists (schema constant)
    if file.group(GROUP_COMPILE).is_err() {
        file.create_group(GROUP_COMPILE)?;
    }
    
    // Prepare dataset path (schema constant)

    // Map rows -> JSON strings
    let json_rows: Vec<VarLenUnicode> = rows
        .iter()
        .map(|r| {
            let obj = serde_json::json!({
                "rule_id": r.rule_id,
                "lhs_json": r.lhs_json,
                "rhs_json": r.rhs_json,
                "side_conditions": r.side_conditions,
                "version": r.version
            });
            let s = serde_json::to_string(&obj).unwrap_or_else(|_| "null".to_string());
            VarLenUnicode::from_str(&s).unwrap()
        })
        .collect();

    // If dataset exists and length change is needed, unlink and recreate to avoid shape mismatch
    let ds_exists = file.dataset(DS_RULES).is_ok();

    if rows.is_empty() {
        if ds_exists {
            let _ = file.unlink(DS_RULES);
        }
        let empty: &[VarLenUnicode] = &[];
        file.new_dataset_builder().with_data(&empty).create(DS_RULES)?;
        return Ok(());
    }

    if ds_exists {
        file.unlink(DS_RULES)?;
    }

    file.new_dataset_builder()
        .with_data(&json_rows)
        .chunk((std::cmp::max(1, json_rows.len()),))
        .create(DS_RULES)?;
    Ok(())
}

/// Write /compile/sequence as JSON-per-row VarLenUnicode.
/// Safe for empty->nonempty and nonempty->empty transitions by recreating the dataset.
pub fn write_compile_sequence(path: &str, rows: &[SequenceRecord]) -> hdf5::Result<()> {
    // Open rw if exists (avoid H5Fcreate while another handle is open), otherwise create new file
    let file = if Path::new(path).exists() {
        File::open_rw(path)?
    } else {
        File::create(path)?
    };

    // Ensure /compile group exists (schema constant)
    if file.group(GROUP_COMPILE).is_err() {
        file.create_group(GROUP_COMPILE)?;
    }
    
    // Prepare dataset path (schema constant)

    // Map rows -> JSON strings
    let json_rows: Vec<VarLenUnicode> = rows
        .iter()
        .map(|r| {
            let obj = serde_json::json!({
                "idx": r.idx,
                "rule_id": r.rule_id,
                "match_ids": r.match_ids,
                "created_ids": r.created_ids,
                "deleted_ids": r.deleted_ids,
                "timestamp": r.timestamp
            });
            let s = serde_json::to_string(&obj).unwrap_or_else(|_| "null".to_string());
            VarLenUnicode::from_str(&s).unwrap()
        })
        .collect();

    // If dataset exists and length change is needed, unlink and recreate to avoid shape mismatch
    let ds_exists = file.dataset(DS_SEQUENCE).is_ok();

    if rows.is_empty() {
        if ds_exists {
            let _ = file.unlink(DS_SEQUENCE);
        }
        let empty: &[VarLenUnicode] = &[];
        file.new_dataset_builder().with_data(&empty).create(DS_SEQUENCE)?;
        return Ok(());
    }

    if ds_exists {
        file.unlink(DS_SEQUENCE)?;
    }

    file.new_dataset_builder()
        .with_data(&json_rows)
        .chunk((std::cmp::max(1, json_rows.len()),))
        .create(DS_SEQUENCE)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn compile_rules_empty_then_nonempty() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap();

        // empty
        write_compile_rules(path, &[]).unwrap();
        {
            let file = hdf5::File::open(path).unwrap();
            let ds = file.dataset("/compile/rules").unwrap();
            assert_eq!(ds.size(), 0);
        } // drop read-only handle before writing again

        // non-empty
        let rows = vec![RuleRecord {
            rule_id: "rule-1".to_string(),
            lhs_json: serde_json::json!({"lhs":"pattern"}),
            rhs_json: serde_json::json!({"rhs":"pattern"}),
            side_conditions: serde_json::json!({"typed":true}),
            version: "v1".to_string(),
        }];
        write_compile_rules(path, &rows).unwrap();
        let file = hdf5::File::open(path).unwrap();
        let ds = file.dataset("/compile/rules").unwrap();
        assert_eq!(ds.size(), rows.len());
    }

    #[test]
    fn compile_sequence_empty_then_nonempty() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap();

        // empty
        write_compile_sequence(path, &[]).unwrap();
        {
            let file = hdf5::File::open(path).unwrap();
            let ds = file.dataset("/compile/sequence").unwrap();
            assert_eq!(ds.size(), 0);
        } // drop read-only handle before writing again

        // non-empty
        let rows = vec![SequenceRecord {
            idx: 0,
            rule_id: "rule-1".to_string(),
            match_ids: vec![1, 2, 3],
            created_ids: vec![10, 11],
            deleted_ids: vec![5],
            timestamp: 123456789,
        }];
        write_compile_sequence(path, &rows).unwrap();
        let file = hdf5::File::open(path).unwrap();
        let ds = file.dataset("/compile/sequence").unwrap();
        assert_eq!(ds.size(), rows.len());
    }
}