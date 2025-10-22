# DTS Conformance and Compliance

This document defines how implementations are validated against the canonical DTS specification.

Authoritative artifacts:
- APEC map: [spec/APEC.md](../spec/APEC.md)
- CLI contract: [spec/cli/cli-contract.md](../spec/cli/cli-contract.md)
- JSON Schemas:
  - [spec/jsonschema/model.schema.json](../spec/jsonschema/model.schema.json)
  - [spec/jsonschema/traces-events.schema.json](../spec/jsonschema/traces-events.schema.json)
  - [spec/jsonschema/traces-causal.schema.json](../spec/jsonschema/traces-causal.schema.json)
  - [spec/jsonschema/traces-rng.schema.json](../spec/jsonschema/traces-rng.schema.json)
  - [spec/jsonschema/common.schema.json](../spec/jsonschema/common.schema.json)
  - [spec/jsonschema/units.schema.json](../spec/jsonschema/units.schema.json)

Normative examples (must validate):
- Model: [spec/examples/model.example.json](../spec/examples/model.example.json)
- Events: [spec/examples/traces-events.example.json](../spec/examples/traces-events.example.json)
- Causal: [spec/examples/traces-causal.example.json](../spec/examples/traces-causal.example.json)
- RNG: [spec/examples/traces-rng.example.json](../spec/examples/traces-rng.example.json)

Negative tests (must fail validation):
- Events len=7: [spec/compliance-tests/invalid/traces-events.invalid.len7.json](../spec/compliance-tests/invalid/traces-events.invalid.len7.json)
- Causal p_causal out of range: [spec/compliance-tests/invalid/causal.invalid.p_causal_out_of_range.json](../spec/compliance-tests/invalid/causal.invalid.p_causal_out_of_range.json)

Test manifest:
- [spec/compliance-tests/manifest.json](../spec/compliance-tests/manifest.json)

Validation levels:
- strict: exact schema compliance (including additionalProperties=false where specified).
- lenient: best-effort reads that ignore unknown fields in extensible areas (e.g., attrs), with warnings.

Reference execution (suggested):
- Node (AJV): npx ajv-cli validate -s spec/jsonschema/model.schema.json -d spec/examples/model.example.json
- Python (jsonschema): python -c 'import json,sys,jsonschema as js; js.validate(json.load(open("spec/examples/model.example.json")), json.load(open("spec/jsonschema/model.schema.json")))'

CLI contract compliance:
- The CLI I/O behavior is normative per [spec/cli/cli-contract.md](../spec/cli/cli-contract.md). Conformance tests should exercise validate/simulate/print and verify exit codes and outputs as specified.
