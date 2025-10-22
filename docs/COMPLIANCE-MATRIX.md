# DTS Compliance Matrix

This matrix enumerates the required behaviors and their tests.

| Surface          | Schema                                           | Positive Example                                        | Negative Example                                                            | Notes |
|------------------|--------------------------------------------------|---------------------------------------------------------|------------------------------------------------------------------------------|-------|
| Model            | spec/jsonschema/model.schema.json                | spec/examples/model.example.json                        | —                                                                            | JSON row objects; vertices/hyperedges |
| Traces — Events  | spec/jsonschema/traces-events.schema.json        | spec/examples/traces-events.example.json                | spec/compliance-tests/invalid/traces-events.invalid.len7.json               | Fixed-length 8-tuple |
| Traces — Causal  | spec/jsonschema/traces-causal.schema.json        | spec/examples/traces-causal.example.json                | spec/compliance-tests/invalid/causal.invalid.p_causal_out_of_range.json     | Fixed-length 9-tuple, p_causal ∈ [0,1] |
| Traces — RNG     | spec/jsonschema/traces-rng.schema.json           | spec/examples/traces-rng.example.json                   | —                                                                            | JSON row objects |
| CLI Contract     | spec/cli/cli-contract.md                         | —                                                       | —                                                                            | Validate/simulate/print behaviors and exit codes |

Execute validations per docs/CONFORMANCE.md and report coverage alongside CI.
