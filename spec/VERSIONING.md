# DTS Versioning and Compatibility Policy (authoritative)

This document defines how versions are assigned, how compatibility is evaluated, and how deprecations and releases are managed across DTS specification artifacts and implementations. It is normative and applies to:
- Specifications: JSON Schemas under [jsonschema](dts/spec/jsonschema/), CLI contract at [cli-contract.md](dts/spec/cli/cli-contract.md)
- Type declarations: [index.d.ts](dts/spec/types/index.d.ts)
- Implementations (reference libs/CLI) derived from the spec

References:
- Schemas: [model.schema.json](dts/spec/jsonschema/model.schema.json), [traces-events.schema.json](dts/spec/jsonschema/traces-events.schema.json), [traces-causal.schema.json](dts/spec/jsonschema/traces-causal.schema.json), [traces-rng.schema.json](dts/spec/jsonschema/traces-rng.schema.json), [common.schema.json](dts/spec/jsonschema/common.schema.json)
- CLI contract: [cli-contract.md](dts/spec/cli/cli-contract.md)

## 1) Versioning scheme overview

We adopt Semantic Versioning 2.0.0 across all artifacts. A version is MAJOR.MINOR.PATCH.

- MAJOR: Backward-incompatible changes.
- MINOR: Backward-compatible additions and improvements.
- PATCH: Backward-compatible bug fixes and clarifications that do not change behavior or interfaces.

Artifacts governed by SemVer:
- Specs (JSON Schemas via $id), CLI contract document, TypeScript declarations, and reference implementation APIs/CLIs.

## 2) JSON Schema versioning

Each schema carries an immutable $id of the form:
- https://spec.dts.dev/schema/<name>-<MAJOR>.<MINOR>.<PATCH>.json

Rules:
- Any normative change to validation behavior requires a new version (at least PATCH).
- MINOR may add optional fields or broaden constraints, never tighten them.
- PATCH may fix typos, add documentation, or correct descriptions without changing validation outcomes.
- MAJOR is required for:
  - Removing fields, making previously optional fields required, tightening constraints, or changing array lengths.
  - For fixed-length row arrays (e.g., Events/Causal), length changes are MAJOR by definition.
- Published $id values are immutable; superseding versions must use a new $id.

Cross-file references:
- Use relative $ref (e.g., "./common.schema.json#/$defs/Uint64"). Consumers should pin to a specific $id and track upgrades explicitly.

## 3) HDF5 file-level schema identification

To enable reliable reading and validation, files SHOULD embed schema metadata:
- dts:schema_id = the exact schema $id string for each dataset family (e.g., traces-events, traces-causal).
- dts:schema_version = SemVer string, redundant to $id for convenience.

Placement (TBD exact mechanism in HDF5):
- Either as root attributes, or per-group attributes under /model, /traces, /compile.
- This policy is normative for new files; legacy files without metadata MUST be handled via heuristic detection and CLI flags as needed.

## 4) Compatibility policy

Backward compatibility guarantees per artifact type:

- JSON object-based rows (model vertices/hyperedges, rng entries, compile rows):
  - MINOR may add new optional properties ONLY if additionalProperties is permitted. Where schemas set "additionalProperties": false, use dedicated extension objects (e.g., "attrs") for forward-compatible extension.
  - Tightening property constraints is MAJOR.

- Fixed-length row arrays (events length=8, causal length=9):
  - No length or index semantic changes outside MAJOR.
  - MINOR/PATCH cannot repurpose index meanings. Documentation clarifications are allowed if they do not change semantics.

- CLI contract:
  - New flags or subcommands are MINOR if defaults preserve existing behavior.
  - Changing defaults or removing flags is MAJOR.
  - Exit code behavior changes are MAJOR.

- TypeScript declarations:
  - Additive fields in interfaces are MINOR if optional.
  - Tuple length changes are MAJOR.

Consumers:
- Readers SHOULD tolerate unknown optional elements or fields where schemas allow it (e.g., free-form "attrs").
- Writers MUST NOT emit fields outside schema unless explicitly extension-marked (e.g., x-dts-*), to avoid fracturing interoperability.

## 5) Deprecation strategy

- Mark deprecated fields/behaviors in schemas using "x-dts-deprecated": true with a replacement pointer in "x-dts-replaced-by".
- Maintain deprecated elements for at least one MINOR cycle before removal in the next MAJOR.
- CLI outputs SHOULD emit warnings when encountering deprecated constructs; library APIs SHOULD log or return structured deprecation notices where practical.

## 6) Release mapping and Conventional Commits

Commit message types drive releases:
- feat: MINOR (unless marked BREAKING CHANGE → MAJOR)
- fix: PATCH
- docs, chore, build, ci: PATCH (no behavior changes)
- perf/refactor: PATCH unless behaviorally breaking

All releases:
- Produce signed Git tags vMAJOR.MINOR.PATCH.
- Generate changelogs from Conventional Commits.
- Specs (schemas, CLI doc) and implementations release together when normative spec changes occur; pure implementation fixes may release independently as PATCH.

## 7) Upgrade guidance

- Schema upgrades:
  - Consumers MUST pin to specific $id and upgrade intentionally.
  - Provide migration notes in release entries when constraints or fields change.

- File upgrades:
  - Tools SHOULD provide a "repack" command to rewrite files with updated metadata and layouts when necessary (TBD in reference CLI).

- CLI/API:
  - New flags remain opt-in by default in MINOR. Default changes only in MAJOR with clear migration steps.

## 8) Compliance and validation levels

- "strict": Enforce exact schema (including "additionalProperties": false).
- "lenient": Allow best-effort reads where feasible (e.g., ignore unknown attrs), but warn.

CLI validate mode SHOULD support a --level strict|lenient flag in the reference implementation; default level is strict for CI conformance.

## 9) Provenance and reproducibility (informative)

- RNG ledger semantics are versioned via the RNG schema. Algorithm identifiers (e.g., "xoshiro256pp") are canonical; extensions require MINOR to add enums or MAJOR to rename.
- Numeric stability parameters (e.g., p_causal) are bounded in schemas; changes to bounds are MAJOR.

## 10) Non-goals

- This policy does not mandate runtime negotiation protocols (no network APIs exist). If future services are added, negotiation will be specified there.
- GraphQL is currently not applicable; see CLI contract [cli-contract.md](dts/spec/cli/cli-contract.md).