#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::schema::*;
use hdf5::File;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchemaError {
    #[error("missing dataset: {0}")]
    MissingDataset(&'static str),
    #[error("invalid dataset rank or dtype: {0}")]
    InvalidDataset(&'static str),
    #[error("hdf5 error: {0}")]
    Hdf5(#[from] hdf5::Error),
}

pub fn validate(path: &str) -> Result<(), SchemaError> {
    let file = File::open(path)?;

    // Required datasets for PR3 scope
    for ds in [DS_VERTICES, DS_HYPEREDGES] {
        let d = file.dataset(ds).map_err(|_| SchemaError::MissingDataset(ds))?;
        // Must be 1D table-like dataset
        if d.ndim() != 1 {
            return Err(SchemaError::InvalidDataset(ds));
        }
    }

    // Optional traces/events: if present, ensure 1D
    if let Ok(ds) = file.dataset(DS_EVENTS) {
        if ds.ndim() != 1 {
            return Err(SchemaError::InvalidDataset(DS_EVENTS));
        }
    }
    // Optional traces/causal: if present, ensure 1D
    if let Ok(ds) = file.dataset(DS_CAUSAL) {
        if ds.ndim() != 1 {
            return Err(SchemaError::InvalidDataset(DS_CAUSAL));
        }
    }
    // Optional traces/rng: if present, ensure 1D
    if let Ok(ds) = file.dataset(DS_RNG) {
        if ds.ndim() != 1 {
            return Err(SchemaError::InvalidDataset(DS_RNG));
        }
    }
    // Optional compile/rules and /compile/sequence: if present, ensure 1D
    if let Ok(ds) = file.dataset(DS_RULES) {
        if ds.ndim() != 1 {
            return Err(SchemaError::InvalidDataset(DS_RULES));
        }
    }
    if let Ok(ds) = file.dataset(DS_SEQUENCE) {
        if ds.ndim() != 1 {
            return Err(SchemaError::InvalidDataset(DS_SEQUENCE));
        }
    }
    
    Ok(())
}
