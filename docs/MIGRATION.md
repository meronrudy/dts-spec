# Migration Guide — Monorepo to Standalone DTS

This repository was extracted from a larger monorepo into a standalone spec-first project.

Key changes:
- Canonical specs added: [spec/APEC.md](../spec/APEC.md), [spec/jsonschema/*](../spec/jsonschema/), [spec/cli/cli-contract.md](../spec/cli/cli-contract.md)
- Versioning policy defined: [spec/VERSIONING.md](../spec/VERSIONING.md)
- TypeScript declarations provided: [spec/types/index.d.ts](../spec/types/index.d.ts)

History preservation:
- If original monorepo git history is available, use `git filter-repo --subdirectory-filter dts` to rewrite with full history. In this environment, only a fresh initial import was possible.

Build notes:
- Ensure HDF5 dev libraries are installed prior to building `dts-io` and CLI components.
