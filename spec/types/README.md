# @dts/spec-types

Authoritative TypeScript declaration types derived from the DTS canonical JSON Schemas.

Canonical schemas:
- [model.schema.json](../jsonschema/model.schema.json)
- [traces-events.schema.json](../jsonschema/traces-events.schema.json)
- [traces-causal.schema.json](../jsonschema/traces-causal.schema.json)
- [traces-rng.schema.json](../jsonschema/traces-rng.schema.json)
- [units.schema.json](../jsonschema/units.schema.json)
- [common.schema.json](../jsonschema/common.schema.json)

Notes:
- Integer identifiers are represented as number in TypeScript. See [common.schema.json](../jsonschema/common.schema.json) for 64-bit precision caveats.
- Events and Causal datasets are fixed-length row tuples. Labeled tuples preserve index semantics.