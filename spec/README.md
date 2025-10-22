# DTS Specification (canonical)

This directory contains the canonical DTS specification artifacts. These are the single source of truth for data contracts and interfaces. See:
- APEC map: ../spec/APEC.md
- Versioning policy: ../spec/VERSIONING.md
- CLI contract: ../spec/cli/cli-contract.md
- Schemas:
  - json: spec/jsonschema/common.schema.json
  - json: spec/jsonschema/model.schema.json
  - json: spec/jsonschema/traces-events.schema.json
  - json: spec/jsonschema/traces-causal.schema.json
  - json: spec/jsonschema/traces-rng.schema.json
  - json: spec/jsonschema/units.schema.json
- Public TS declarations: ../spec/types/index.d.ts
- Programmatic index: spec/index.json
- Normative examples: spec/examples/
- Compliance tests: spec/compliance-tests/ and docs/CONFORMANCE.md

Consumption patterns:
- Validate payloads against the JSON Schemas (2020-12). Recommended AJV config: spec/ajv.config.json.
- Use spec/index.json to discover module ids ($id), file paths, and versions.
- Use the TypeScript declarations for public SDK typing; schemas remain authoritative for validation.

Change control:
- All normative changes MUST follow ../spec/VERSIONING.md (SemVer, $id immutability, compatibility).
- Add examples and compliance tests with each new schema feature.
