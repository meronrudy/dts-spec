#![deny(warnings)]
#![forbid(unsafe_code)]

pub const GROUP_MODEL: &str = "/model";
pub const DS_VERTICES: &str = "/model/vertices";
pub const DS_HYPEREDGES: &str = "/model/hyperedges";

pub const GROUP_TRACES: &str = "/traces";
pub const DS_EVENTS: &str = "/traces/events";
pub const DS_CAUSAL: &str = "/traces/causal";
pub const DS_RNG: &str = "/traces/rng";

/// Compile provenance
pub const GROUP_COMPILE: &str = "/compile";
pub const DS_RULES: &str = "/compile/rules";
pub const DS_SEQUENCE: &str = "/compile/sequence";

// Column names for model/vertices
pub const COL_V_ID: &str = "id";
pub const COL_V_TYPE: &str = "type";
pub const COL_V_ATTRS_JSON: &str = "attrs_json";

// Column names for model/hyperedges
pub const COL_E_ID: &str = "id";
pub const COL_E_TYPE: &str = "type";
pub const COL_E_SRC_IDS: &str = "src_ids";
pub const COL_E_DST_IDS: &str = "dst_ids";
pub const COL_E_ATTRS_JSON: &str = "attrs_json";

 // Column names for traces/events
pub const COL_T_EID: &str = "eid";
pub const COL_T_LOC_ID: &str = "loc_id";
pub const COL_T_T_OBS: &str = "t_obs_s";
pub const COL_T_T_MU: &str = "t_mu_s";
pub const COL_T_T_SIGMA: &str = "t_sigma_s";
pub const COL_T_VALID: &str = "valid_time";
pub const COL_T_TXN: &str = "txn_time";
pub const COL_T_STREAM: &str = "stream_id";

 // Column names for traces/causal
 pub const COL_C_PRE_EID: &str = "pre_eid";
 pub const COL_C_POST_EID: &str = "post_eid";
 pub const COL_C_DELTA_X_M: &str = "delta_x_m";
 pub const COL_C_C_MPS: &str = "c_mps";
 pub const COL_C_MU_DT_S: &str = "mu_dt_s";
 pub const COL_C_SIGMA_DT_S: &str = "sigma_dt_s";
 pub const COL_C_LAMBDA: &str = "lambda";
 pub const COL_C_TAU: &str = "tau";
 pub const COL_C_P_CAUSAL: &str = "p_causal";

 // Column names for traces/rng
 pub const COL_R_STREAM_ID: &str = "stream_id";
 pub const COL_R_ALGORITHM: &str = "algorithm";
 pub const COL_R_SEED64: &str = "seed64";
 pub const COL_R_CALL_INDEX: &str = "call_index";
