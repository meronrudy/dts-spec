# DTS APEC (Actions, Policies, Entities, Contracts) Map

This document consolidates the current DTS audit and establishes precise traceability from implementation to formal specification artifacts to be authored next. All references below are clickable anchors into the codebase and will serve as the authoritative scaffold for the upcoming spec-first work.

## Entities (Domain Model, with traceability)

- Graph/IR
  - Vertex: role is a typed node in the hypergraph; referenced by edges; serialized to HDF5 as JSON rows via model IO.
    - Declaration: [dts-ir.model.Vertex.declaration()](dts/crates/dts-ir/src/model.rs:7)
    - Key fields: id u64; vtype string (domain type); attrs JSON object.
    - Related: Hyperedge src/dst reference Vertex ids; [dts-io.model.write_model()](dts/crates/dts-io/src/model.rs:16)
  - Hyperedge: typed hyperedge connecting sets of vertex ids with attributes.
    - Declaration: [dts-ir.model.Hyperedge.declaration()](dts/crates/dts-ir/src/model.rs:15)
    - Key fields: id u64; etype string; src Vec<u64>; dst Vec<u64>; attrs JSON.
    - Related: serialized to HDF5 as JSON rows; [dts-io.model.read_model()](dts/crates/dts-io/src/model.rs:94)
  - Model: container of vertices, edges, and dialects.
    - Declaration: [dts-ir.model.Model.declaration()](dts/crates/dts-ir/src/model.rs:24)
    - Key fields: vertices Vec<Vertex>; edges Vec<Hyperedge>; dialects Vec<String>.

- Units/Quantities
  - Time: [dts-ir.units.Time.declaration()](dts/crates/dts-ir/src/units.rs:6)
  - Length: [dts-ir.units.Length.declaration()](dts/crates/dts-ir/src/units.rs:7)
  - Quantity: JSON-serializable value+unit pair for cross-boundary IO.
    - Declaration: [dts-ir.quantity.Quantity.declaration()](dts/crates/dts-ir/src/quantity.rs:24)

- Traces
  - EventRow: event trace row stored as 1D VarLenArray<f64> with fixed logical length 8.
    - Declaration: [dts-io.traces.EventRow.declaration()](dts/crates/dts-io/src/traces.rs:13)
    - Field order: [eid, loc_id, t_obs_s, t_mu_s, t_sigma_s, valid_time, txn_time, stream_id]
    - Relationship: produced from SimulationResult.events; see CLI Simulate mapping; [dts-cli.main.Simulate branch](dts/tools/dts-cli/src/main.rs:95)
  - CausalRow: causal link row stored as 1D VarLenArray<f64> with fixed logical length 9.
    - Declaration: [dts-io.traces.CausalRow.declaration()](dts/crates/dts-io/src/traces.rs:82)
    - Field order: [pre_eid, post_eid, delta_x_m, c_mps, mu_dt_s, sigma_dt_s, lambda, tau, p_causal]
    - Relationship: derived from CausalRecord; [dts-uec.causal_table.build_causal_records()](dts/crates/dts-uec/src/causal_table.rs:31)
  - RngRow: RNG ledger entry; IO is JSON-per-row string.
    - Declaration: [dts-io.traces.RngRow.declaration()](dts/crates/dts-io/src/traces.rs:151)
    - Fields: stream_id u64; algorithm string identifier; seed64 u64; call_index u64.
    - Relationship: derived from ReplayLedger entries; [dts-uec.replay.ReplayLedger.declaration()](dts/crates/dts-uec/src/replay.rs:15)

- Compile/Provenance
  - RuleRecord: JSON-per-row representation of a compiler rule.
    - Declaration: [dts-io.compile.RuleRecord.declaration()](dts/crates/dts-io/src/compile.rs:12)
  - SequenceRecord: JSON-per-row representation of a rule-application step.
    - Declaration: [dts-io.compile.SequenceRecord.declaration()](dts/crates/dts-io/src/compile.rs:22)

- Runtime (UEC, for use-case discovery only)
  - EngineConfig: run parameters including mode, max_events, and dt (for fixed-dt engine).
    - Declaration: [dts-uec.engine.EngineConfig.declaration()](dts/crates/dts-uec/src/engine.rs:13)
  - SimulationResult: events and RNG replay ledger plus placeholders for equivalence metrics.
    - Declaration: [dts-uec.engine.SimulationResult.declaration()](dts/crates/dts-uec/src/engine.rs:44)
  - ReplayLedger: append-only RNG provenance used to reconstruct stochastic runs.
    - Declaration: [dts-uec.replay.ReplayLedger.declaration()](dts/crates/dts-uec/src/replay.rs:15)

- DPO
  - Pattern: typed, neighborhood-limited pattern for matching on the model.
    - Declaration: [dts-dpo.pattern.Pattern.declaration()](dts/crates/dts-dpo/src/lib.rs:45)
  - Match: subset of vertices/edges satisfying a pattern.
    - Declaration: [dts-dpo.pattern.Match.declaration()](dts/crates/dts-dpo/src/lib.rs:79)

## Actions (capabilities/operations)

- IO
  - Model
    - Write model: [dts-io.model.write_model()](dts/crates/dts-io/src/model.rs:16)
      - Inputs: path string; Model struct.
      - Outputs: HDF5 file with /model datasets [DS_VERTICES, DS_HYPEREDGES].
      - Side effects: creates file; creates /model group; creates/chunks 1D VarLenUnicode datasets; writes JSON rows.
      - Preconditions: writable path.
      - Postconditions: datasets exist; validate(path) passes rank checks.
    - Read model: [dts-io.model.read_model()](dts/crates/dts-io/src/model.rs:94)
      - Inputs: path string; expects DS_VERTICES and DS_HYPEREDGES present.
      - Outputs: Model reconstructed from JSON objects.
      - Failure modes: JSON parse fallback to nulls; missing datasets cause hdf5::Error.
  - Traces
    - Write events: [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:24)
      - Inputs: path string; &[EventRow].
      - Outputs: /traces/events 1D dataset of VarLenArray<f64>, one row per EventRow (len 8).
      - Side effects: ensures /traces group; unlink+recreate on size change; handles empty by creating zero-length dataset.
      - Fixed layout evidence: packing at [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:53)
    - Write causal: [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:94)
      - Inputs: path string; &[CausalRow].
      - Outputs: /traces/causal 1D dataset of VarLenArray<f64>, one row per CausalRow (len 9).
      - Side effects: ensures /traces group; unlink+recreate on size change; handles empty by creating zero-length dataset.
      - Fixed layout evidence: packing at [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:120)
    - Write RNG: [dts-io.traces.write_rng()](dts/crates/dts-io/src/traces.rs:158)
      - Inputs: path string; &[RngRow].
      - Outputs: /traces/rng 1D VarLenUnicode dataset of JSON strings.
      - Side effects: creates dataset if missing; else writes in-place without unlink when non-empty.
  - Compile provenance
    - Write rules: [dts-io.compile.write_compile_rules()](dts/crates/dts-io/src/compile.rs:33)
      - Inputs: path string; &[RuleRecord] serialized as per-row JSON.
      - Side effects: ensures /compile group; unlink+recreate on size change; supports zero-length dataset.
    - Write sequence: [dts-io.compile.write_compile_sequence()](dts/crates/dts-io/src/compile.rs:89)
      - Inputs: path string; &[SequenceRecord] per-row JSON.
      - Side effects: ensures /compile group; unlink+recreate on size change; supports zero-length dataset.
  - Validation
    - Validate HDF5: [dts-io.validate.validate()](dts/crates/dts-io/src/validate.rs:18)
      - Inputs: path string.
      - Behavior: enforces presence and 1D rank for required /model datasets; if present, /traces and /compile datasets must be 1D.
      - Errors: stringly error messages via thiserror; MissingDataset or InvalidDataset.

- Runtime workflows (informative)
  - Event-driven engine: [dts-uec.runtime_ed.EdEngine.run()](dts/crates/dts-uec/src/runtime_ed.rs:49)
    - Inputs: EngineConfig.
    - Outputs: SimulationResult with events and RNG ledger.
    - Determinism: parametric mode is deterministic; sampled mode seeds a default stream deterministically.
  - Fixed-Δt engine: [dts-uec.runtime_fixed.FixedDtEngine.run()](dts/crates/dts-uec/src/runtime_fixed.rs:22)
    - Inputs: EngineConfig (dt used).
    - Outputs: SimulationResult; accumulates placeholder metrics sigma_sched/eps_num.
  - Causal table: [dts-uec.causal_table.build_causal_records()](dts/crates/dts-uec/src/causal_table.rs:31)
    - Inputs: CausalInputs with unitful quantities; Outputs: CausalRecord rows.
  - Causal probability: [dts-uec.pcausal.p_causal()](dts/crates/dts-uec/src/pcausal.rs:35)
    - Behavior: closed-form survival of noncentral chi-square specialized to df=1; clamps to [0,1].

- DPO
  - Apply rules: [dts-dpo.executor.apply_rules()](dts/crates/dts-dpo/src/lib.rs:175)
    - Inputs: Matcher, Model, Rules, ExecConfig.
    - Outputs: Vec<RuleApplication> (provenance only in scaffold).
    - Determinism: sorts by priority then id; depends on matcher determinism.
  - Write provenance: [dts-dpo.prov.write_provenance()](dts/crates/dts-dpo/src/lib.rs:212)
    - Effect: writes /compile/{rules,sequence} via dts-io feature; per-row JSON.
  - Typed matcher: [dts-dpo.typed_matcher.TypedMatcher.find()](dts/crates/dts-dpo/src/typed_matcher.rs:45)
    - Current behavior: validates pattern; returns empty set deterministically.

- CLI
  - Entry point: [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:56)
    - Validate: [branch](dts/tools/dts-cli/src/main.rs:59)
      - I/O: reads HDF5; writes OK to stdout; on error prints to stderr and exits with code 1.
    - Simulate: [branch](dts/tools/dts-cli/src/main.rs:69)
      - I/O: runs engine; writes /traces/events and /traces/rng; prints summary.
      - Exit codes: 0 on success; 1 on engine or IO error.
    - Print: [branch](dts/tools/dts-cli/src/main.rs:130)
      - I/O: reads requested sections and prints counts and simple stats; nonexistence reported to stderr.

## Policies (invariants, constraints, behaviors)

- Dataset presence and rank checks: [dts-io.validate.validate()](dts/crates/dts-io/src/validate.rs:18)
  - Required: /model/{vertices,hyperedges} present and 1D.
  - Optional if present: /traces/{events,causal,rng} and /compile/{rules,sequence} must be 1D.
- VarLenArray fixed-length semantics (inferred)
  - Events rows pack exactly 8 f64s: [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:53)
  - Causal rows pack exactly 9 f64s: [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:120)
- JSON row encoding for Model, RNG, Compile
  - Model rows are JSON strings: [dts-io.model.write_model()](dts/crates/dts-io/src/model.rs:22)
  - RNG rows are JSON strings: [dts-io.traces.write_rng()](dts/crates/dts-io/src/traces.rs:170)
  - Compile rows are JSON strings: [dts-io.compile.write_compile_rules()](dts/crates/dts-io/src/compile.rs:49)
- Dataset lifecycle (unlink/recreate on size change)
  - Events unlink before recreate: [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:71)
  - Causal unlink before recreate: [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:139)
  - Sequence unlink before recreate: [dts-io.compile.write_compile_sequence()](dts/crates/dts-io/src/compile.rs:133)
- Determinism/replay policies
  - Engines deterministic in Parametric mode; Sampled mode seeds deterministic streams; verified by test: [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs:18)
  - RNG ledger roundtrip size equality: [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs:67)
- Error behavior
  - Library run outcomes use stringly-typed errors: [dts-uec.engine.EngineOutcome.declaration()](dts/crates/dts-uec/src/engine.rs:56)
  - CLI returns exit code 1 on error: [dts-cli.main error branches](dts/tools/dts-cli/src/main.rs:65)
- HDF5 linking/bundling
  - Build script hints at bundled HDF5 via hdf5-src: [dts-io.build.rs](dts/crates/dts-io/build.rs:10)
  - CLI explicitly depends on hdf5-src: [dts-cli/Cargo.toml](dts/tools/dts-cli/Cargo.toml:13)
- TBDs (spec decisions required)
  - Numeric ranges and units validation for time/length/velocity values (NaN/Inf handling) — inferred but not enforced; see packing points above.
  - RNG algorithm identifiers vocab and versioning — currently free-form strings in RngRow; tests cover only xoshiro256pp.
  - Schema versioning and migration strategy for /model and /traces datasets — constants do not embed versions.
  - Concurrency/atomicity of dataset updates — unlink+recreate semantics may race under concurrent writers.
  - JSON encoding stability (key order, floating serialization) and character encoding (UTF-8 assumed).
  - Cross-platform determinism of floating-jitter in Sampled mode and rounding in tests.

## Contracts (interfaces and data contracts)

- HDF5 layout (groups and datasets)
  - Model: [dts-io.schema.GROUP_MODEL](dts/crates/dts-io/src/schema.rs:4), [dts-io.schema.DS_VERTICES](dts/crates/dts-io/src/schema.rs:5), [dts-io.schema.DS_HYPEREDGES](dts/crates/dts-io/src/schema.rs:6)
  - Traces: [dts-io.schema.GROUP_TRACES](dts/crates/dts-io/src/schema.rs:8), [dts-io.schema.DS_EVENTS](dts/crates/dts-io/src/schema.rs:9), [dts-io.schema.DS_CAUSAL](dts/crates/dts-io/src/schema.rs:10), [dts-io.schema.DS_RNG](dts/crates/dts-io/src/schema.rs:11)
  - Compile: [dts-io.schema.GROUP_COMPILE](dts/crates/dts-io/src/schema.rs:14), [dts-io.schema.DS_RULES](dts/crates/dts-io/src/schema.rs:15), [dts-io.schema.DS_SEQUENCE](dts/crates/dts-io/src/schema.rs:16)
- Row contracts
  - EventRow: 8-field f64 order and meaning as listed under Entities/Traces; packed by writer at [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:53)
  - CausalRow: 9-field f64 order and meaning; packed by writer at [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:120)
  - RngRow: JSON object per row with keys stream_id, algorithm, seed64, call_index; writer at [dts-io.traces.write_rng()](dts/crates/dts-io/src/traces.rs:170)
  - Compile rows: JSON objects per row; writers at [dts-io.compile.write_compile_rules()](dts/crates/dts-io/src/compile.rs:49) and [dts-io.compile.write_compile_sequence()](dts/crates/dts-io/src/compile.rs:104)
- CLI contracts
  - Commands and exit codes defined in [dts-cli.main()](dts/tools/dts-cli/src/main.rs:56); nonzero on errors, zero on success; stdout for summaries, stderr for errors.
- Library contracts (public exports)
  - dts-io exports: [dts-io.lib exports](dts/crates/dts-io/src/lib.rs:10)
  - dts-uec exports: [dts-uec.lib exports](dts/crates/dts-uec/src/lib.rs:19)
  - dts-dpo exports: [dts-dpo.lib exports](dts/crates/dts-dpo/src/lib.rs:251)

## Traceability to tests and usage

- IO schema and model roundtrip
  - Model JSON roundtrip and validate: [dts-io.tests.io_roundtrip.rs](dts/crates/dts-io/tests/io_roundtrip.rs:8)
  - Events empty dataset size 0: [dts-io.tests.io_roundtrip.rs](dts/crates/dts-io/tests/io_roundtrip.rs:73)
  - Causal empty dataset size 0: [dts-io.tests.io_roundtrip.rs](dts/crates/dts-io/tests/io_roundtrip.rs:88)
  - Events empty→nonempty rewrite works: [dts-io.tests.io_roundtrip.rs](dts/crates/dts-io/tests/io_roundtrip.rs:101)
  - Causal empty→nonempty rewrite works: [dts-io.tests.io_roundtrip.rs](dts/crates/dts-io/tests/io_roundtrip.rs:130)
- Runtime determinism and RNG replay
  - ED parametric deterministic/no RNG: [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs:18)
  - ED sampled replay identical: [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs:33)
  - Fixed-Δt parametric deterministic: [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs:52)
  - RNG ledger HDF5 roundtrip size equality: [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs:67)
- Causal export end-to-end
  - Build CausalRecords and write causal dataset: [dts-uec.tests.causal_export.rs](dts/crates/dts-uec/tests/causal_export.rs:11)
- Additional compile provenance coverage
  - Rules empty→nonempty and sequence empty→nonempty: [dts-io.compile tests](dts/crates/dts-io/src/compile.rs:149)

For any policy/contract without explicit test coverage above, add TODOs in the spec authoring task.

## Open questions for the spec

- Schema versioning for /model, /traces, /compile datasets; backward/forward compatibility and discovery.
- RNG identifiers taxonomy and normalization (e.g., xoshiro variants), including seeding policy and per-stream semantics.
- Error taxonomy across library and CLI (types vs strings), including machine-readable codes and messages.
- Numeric value policies: ranges, NaN/Inf handling, clamping, and unit conversions at IO boundaries.
- IO symmetry: guarantees for read after write equivalence across platforms (endian, float formatting).
- Concurrency/atomicity: writer unlink+recreate semantics, file locking, and transactional guarantees.
- Dataset chunking/compression defaults and performance guidance (current writers set simple chunk sizes).
- Determinism guarantees: cross-platform RNG, threading, and floating determinism; rounding in outputs.
- Dialect registration and validation for Model.dialects (namespaces, required/optional behaviors).
- HDF5 bundling policy and allowlisting of system HDF5 vs vendored hdf5-src.