# DTS Code Generation (Validators, Stubs, SDKs)

This document provides guidance for generating language bindings and validators from the canonical JSON Schemas.

Sources:
- Schemas under [spec/jsonschema/](../spec/jsonschema/)
- TypeScript declarations at [spec/types/index.d.ts](../spec/types/index.d.ts)

Recommended toolchains:
- TypeScript/Node
  - Validation: AJV (ajv, ajv-cli). Example:
    - Compile: npx ajv-cli compile -s spec/jsonschema/model.schema.json -o build/model.validator.cjs
    - Validate: npx ajv-cli validate -s spec/jsonschema/model.schema.json -d spec/examples/model.example.json
  - Types are provided via [spec/types/index.d.ts](../spec/types/index.d.ts) for SDKs.

- Python
  - Validation: jsonschema (pypi: jsonschema).
  - Optional codegen: datamodel-code-generator (from JSON Schema to pydantic models) for convenience, with schema as the source of truth.

- Rust
  - Validation: crate `jsonschema` for runtime validation against schema files.
  - Serialization: `serde` / `serde_json` for model/ledger JSON contexts; HDF5 persistence per implementation crates.

Compatibility and versioning:
- Follow [spec/VERSIONING.md](../spec/VERSIONING.md) for SemVer and schema change policies.
- Consumers should pin to specific $id versions of schemas.

Compliance tests:
- Execute validations against [spec/compliance-tests/manifest.json](../spec/compliance-tests/manifest.json) and ensure negative tests fail as expected.
