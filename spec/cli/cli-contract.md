# DTS CLI Contract (authoritative)

This document formalizes the command-line interface for the DTS tools crate, specifying commands, arguments, I/O behavior, exit codes, and error semantics. It is the single source of truth for CLI behavior and is backed by the code paths in [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:56) and the IO surfaces under [dts-io.lib exports](dts/crates/dts-io/src/lib.rs:10). Data contracts referenced herein are defined in JSON Schemas under:
- [dts/spec/jsonschema/model.schema.json](dts/spec/jsonschema/model.schema.json)
- [dts/spec/jsonschema/traces-events.schema.json](dts/spec/jsonschema/traces-events.schema.json)
- [dts/spec/jsonschema/traces-causal.schema.json](dts/spec/jsonschema/traces-causal.schema.json)
- [dts/spec/jsonschema/traces-rng.schema.json](dts/spec/jsonschema/traces-rng.schema.json)
- [dts/spec/jsonschema/common.schema.json](dts/spec/jsonschema/common.schema.json)

No HTTP/gRPC services are exposed by DTS at this time; see [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:56) for the authoritative entry point.

## 1) Commands overview

Binary: DTS CLI (crate path tools/dts-cli)
Entry: [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:56)

Subcommands (as dispatched in main):
- validate: [branch](dts/tools/dts-cli/src/main.rs:59)
- simulate: [branch](dts/tools/dts-cli/src/main.rs:69)
- print: [branch](dts/tools/dts-cli/src/main.rs:130)

Global behavior:
- Exit code 0 on success; 1 on error (all subcommands). Error exits originate from branch error handling in [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:65).

## 2) validate

Synopsis:
- dts-cli validate <file.h5>

Inputs:
- HDF5 file path (<file.h5>)

Behavior:
- Performs structural schema checks (presence and 1D-rank) for required datasets via [dts-io.validate.validate()](dts/crates/dts-io/src/validate.rs:18).
- Required groups/datasets per [dts-io/src/schema.rs](dts/crates/dts-io/src/schema.rs): 
  - /model/vertices, /model/hyperedges
  - /traces/events, /traces/causal, /traces/rng
  - /compile/rules, /compile/sequence

Outputs:
- On success: prints a success line to stdout (format implementation-defined), commonly “OK: schema valid”.
- On failure: prints an error message to stderr prefixed with a summary (e.g., “Schema error: …”).

Exit codes:
- 0 success
- 1 failure

Notes and constraints:
- Current validator does not enforce per-row content schema (dtype/length/value ranges). Those are covered by JSON Schemas and future validators. See [dts/spec/jsonschema/traces-events.schema.json](dts/spec/jsonschema/traces-events.schema.json) and [dts/spec/jsonschema/traces-causal.schema.json](dts/spec/jsonschema/traces-causal.schema.json).

## 3) simulate

Synopsis:
- dts-cli simulate --output <file.h5> [--engine ed|fixed] [--mode parametric|sampled] [--max-events <N>] [--dt <seconds>]

Arguments/flags:
- --output <file.h5>: destination HDF5 file
- --engine: engine selection; “ed” (event-driven) or “fixed” (fixed-Δt). Dispatch to:
  - [dts-uec.runtime_ed.EdEngine.run()](dts/crates/dts-uec/src/runtime_ed.rs:49)
  - [dts-uec.runtime_fixed.FixedDtEngine.run()](dts/crates/dts-uec/src/runtime_fixed.rs:21)
- --mode: “parametric” or “sampled” (affects RNG/replay behavior)
- --max-events <N>: maximum number of events to generate (if applicable)
- --dt <seconds>: fixed time step for fixed-Δt engine

Behavior:
- Runs the selected engine and produces a [dts-uec.engine.SimulationResult.declaration()](dts/crates/dts-uec/src/engine.rs:44).
- Writes datasets to HDF5:
  - /traces/events via [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:24) using the EventRow contract in [dts/spec/jsonschema/traces-events.schema.json](dts/spec/jsonschema/traces-events.schema.json).
  - /traces/rng via [dts-io.traces.write_rng()](dts/crates/dts-io/src/traces.rs:158) from [dts-uec.replay.ReplayLedger.declaration()](dts/crates/dts-uec/src/replay.rs:16), conforming to [dts/spec/jsonschema/traces-rng.schema.json](dts/spec/jsonschema/traces-rng.schema.json).
- Dataset lifecycle: writers may unlink/recreate datasets when size changes; see [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:71).

Outputs:
- Primary output is the HDF5 datasets. Console output may include progress or summaries (implementation-defined).

Exit codes:
- 0 success
- 1 failure (engine error or IO error)

Preconditions:
- Destination path must be writable. For fixed-Δt engine, --dt must be provided or have a default in code.

Postconditions:
- HDF5 file contains /traces/events and /traces/rng datasets conforming to their schemas.

## 4) print

Synopsis:
- dts-cli print <file.h5> [--model] [--traces] [--causal] [--rng] [--compile]

Behavior:
- Reads and prints summaries to stdout for selected datasets. Summaries may include counts and basic stats. For causal, p_causal (index 8) is used for statistics per [dts-cli print branch](dts/tools/dts-cli/src/main.rs:130) and row layout in [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:94).

Inputs:
- HDF5 file path

Outputs:
- Plain-text summaries to stdout. No modifications to the file.

Exit codes:
- 0 success
- 1 failure (read or decode error)

## 5) Data contracts (normative)

HDF5 datasets (paths per [dts-io/src/schema.rs](dts/crates/dts-io/src/schema.rs)):
- /model/vertices and /model/hyperedges: rows are JSON objects; see [dts/spec/jsonschema/model.schema.json](dts/spec/jsonschema/model.schema.json). Written by [dts-io.model.write_model()](dts/crates/dts-io/src/model.rs:16), read by [dts-io.model.read_model()](dts/crates/dts-io/src/model.rs:94).
- /traces/events: rows are fixed-length numeric tuples (len=8); see [dts/spec/jsonschema/traces-events.schema.json](dts/spec/jsonschema/traces-events.schema.json). Written by [dts-io.traces.write_events()](dts/crates/dts-io/src/traces.rs:24).
- /traces/causal: rows are fixed-length numeric tuples (len=9) with p_causal at index 8; see [dts/spec/jsonschema/traces-causal.schema.json](dts/spec/jsonschema/traces-causal.schema.json). Written by [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:94).
- /traces/rng: rows are JSON objects; see [dts/spec/jsonschema/traces-rng.schema.json](dts/spec/jsonschema/traces-rng.schema.json). Written by [dts-io.traces.write_rng()](dts/crates/dts-io/src/traces.rs:158) consuming [dts-uec.replay.ReplayLedger.declaration()](dts/crates/dts-uec/src/replay.rs:16).
- /compile/rules and /compile/sequence: JSON rows per compile writers [dts-io.compile.write_compile_rules()](dts/crates/dts-io/src/compile.rs:33), [dts-io.compile.write_compile_sequence()](dts/crates/dts-io/src/compile.rs:89). Formal schema TBD.

## 6) Error model and exit codes

- Exit code policy: 0 success; 1 failure. Enforced across subcommands in [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:56).
- Error payloads:
  - CLI prints human-readable error strings to stderr; taxonomy TBD. See outcome types in UEC ([dts-uec.engine.EngineOutcome.declaration()](dts/crates/dts-uec/src/engine.rs:56)) and branch error handling in [dts-cli.main.main()](dts/tools/dts-cli/src/main.rs:65).
- TBD (to be standardized in spec):
  - Error code taxonomy (machine-readable categories)
  - Mapping of IO validation failures to codes
  - Structured JSON error option for non-interactive use

## 7) Determinism, replay, and provenance (informative)

- Determinism and replay guarantees are established by UEC tests (informative for CLI): see [dts-uec.tests.runtime_replay.rs](dts/crates/dts-uec/tests/runtime_replay.rs) and causal export [dts-uec.tests.causal_export.rs](dts/crates/dts-uec/tests/causal_export.rs). CLI simulate uses these components indirectly.

## 8) Compliance points

- validate: must fail when required datasets are missing or have wrong rank per [dts-io.validate.validate()](dts/crates/dts-io/src/validate.rs:18).
- simulate: produced datasets must conform to [traces-events.schema](dts/spec/jsonschema/traces-events.schema.json) and [traces-rng.schema](dts/spec/jsonschema/traces-rng.schema.json).
- print: for causal summaries, must interpret p_causal at index 8 per [dts-io.traces.write_causal()](dts/crates/dts-io/src/traces.rs:94).

## 9) Versioning and compatibility (placeholders)

- File-level schema versioning is currently absent in IO; introduce in a future spec revision (TBD).
- HDF5 dependency/bundling policy (system vs bundled via hdf5-src) remains TBD; see [dts-io/build.rs](dts/crates/dts-io/build.rs:10) and [dts-cli/Cargo.toml](dts/tools/dts-cli/Cargo.toml:13).

## 10) Examples (non-normative)

validate:
- dts-cli validate sample.h5
  - stdout: “OK: schema valid”
  - exit: 0

simulate (event-driven):
- dts-cli simulate --engine ed --mode parametric --max-events 1000 --output out.h5
  - produces /traces/events, /traces/rng per schemas

print causal stats:
- dts-cli print out.h5 --causal
  - uses p_causal at index 8, see [dts/spec/jsonschema/traces-causal.schema.json](dts/spec/jsonschema/traces-causal.schema.json)