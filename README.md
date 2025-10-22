# DTS — Spec-first Data & Trace Specification

This repository contains the standalone, spec-first DTS implementation, derived from the original monorepo and governed by canonical specifications.

Key specification artifacts:
- APEC map: [spec/APEC.md](spec/APEC.md)
- Versioning policy: [spec/VERSIONING.md](spec/VERSIONING.md)
- CLI contract: [spec/cli/cli-contract.md](spec/cli/cli-contract.md)
- JSON Schemas:
  - [spec/jsonschema/model.schema.json](spec/jsonschema/model.schema.json)
  - [spec/jsonschema/traces-events.schema.json](spec/jsonschema/traces-events.schema.json)
  - [spec/jsonschema/traces-causal.schema.json](spec/jsonschema/traces-causal.schema.json)
  - [spec/jsonschema/traces-rng.schema.json](spec/jsonschema/traces-rng.schema.json)
  - [spec/jsonschema/common.schema.json](spec/jsonschema/common.schema.json)
  - [spec/jsonschema/units.schema.json](spec/jsonschema/units.schema.json)
- TypeScript declarations: [spec/types/index.d.ts](spec/types/index.d.ts)

Build prerequisites:
- Rust stable toolchain with rustfmt and clippy
- HDF5 development libraries (e.g., Ubuntu: `libhdf5-dev`, macOS: `brew install hdf5`)

Quick start:
- Format/lint: `cargo fmt --all -- --check` and `cargo clippy -- -D warnings`
- Test: `cargo test --workspace --all-features`

Governance:
- Versioning and compatibility follow [spec/VERSIONING.md](spec/VERSIONING.md).
- Conventional Commits and signed release tags enforced via CI.

