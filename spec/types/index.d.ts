/**
 * DTS TypeScript declaration surface derived from canonical JSON Schemas.
 *
 * Source schemas:
 * - ../jsonschema/model.schema.json
 * - ../jsonschema/traces-events.schema.json
 * - ../jsonschema/traces-causal.schema.json
 * - ../jsonschema/traces-rng.schema.json
 * - ../jsonschema/units.schema.json
 * - ../jsonschema/common.schema.json
 */

/**
 * Unsigned 64-bit integer identifier.
 * Note: JavaScript numbers are IEEE-754; values above 2^53-1 may lose precision
 * unless transported as strings. See common.schema.json for details.
 */
export type Uint64 = number;

/* =========================
 * Model (graph) types
 * ========================= */

/** Vertex — see model.schema.json $defs.Vertex */
export interface Vertex {
  id: Uint64;
  /** Logical vertex type (dialect-specific). Non-empty string per schema. */
  vtype: string;
  /** Arbitrary attributes (untyped JSON object). */
  attrs: Record<string, unknown>;
}

/** Hyperedge — see model.schema.json $defs.Hyperedge */
export interface Hyperedge {
  id: Uint64;
  /** Logical edge type (dialect-specific). Non-empty string per schema. */
  etype: string;
  /** Source vertex ids (minItems: 1) */
  src: Uint64[];
  /** Destination vertex ids (minItems: 1) */
  dst: Uint64[];
  /** Arbitrary attributes (untyped JSON object). */
  attrs: Record<string, unknown>;
}

/** Model — see model.schema.json root type */
export interface Model {
  vertices: Vertex[];
  hyperedges: Hyperedge[];
  /** Optional, not persisted by current reader implementation. */
  dialects?: string[];
}

/* =========================
 * Traces — Events
 * ========================= */

/**
 * EventRow tuple (len=8).
 * Index semantics are canonical; logical meanings remain TBD where noted.
 * See traces-events.schema.json.
 */
export type EventRow = [
  /** time_s (TBD precise semantics) */ time_s: number,
  /** src_id */ src_id: Uint64,
  /** dst_id */ dst_id: Uint64,
  /** synapse_id */ synapse_id: Uint64,
  /** weight (TBD units/range) */ weight: number,
  /** delay_s (TBD range) */ delay_s: number,
  /** event_code (TBD taxonomy) */ event_code: number,
  /** aux (reserved) */ aux: number
];

/* =========================
 * Traces — Causal
 * ========================= */

/**
 * CausalRow tuple (len=9).
 * p_causal is index 8 and must be within [0,1].
 * See traces-causal.schema.json.
 */
export type CausalRow = [
  /** t0_s (TBD) */ t0_s: number,
  /** t1_s (TBD) */ t1_s: number,
  /** pre_id */ pre_id: Uint64,
  /** post_id */ post_id: Uint64,
  /** synapse_id */ synapse_id: Uint64,
  /** lag_s (TBD) */ lag_s: number,
  /** sigma (TBD) */ sigma: number,
  /** mu_or_stat (TBD) */ mu_or_stat: number,
  /** p_causal ∈ [0,1] */ p_causal: number
];

/* =========================
 * Traces — RNG Ledger
 * ========================= */

/** Canonical RNG algorithm identifiers (extensible) */
export type AlgoId = "xoshiro256pp";

/** RNG stream id */
export type StreamId = Uint64;

export interface RngCreate {
  op: "create";
  stream: StreamId;
  algo: AlgoId;
  /** Four 64-bit words for xoshiro256** */
  seed: [Uint64, Uint64, Uint64, Uint64];
}

export interface RngCallU64 {
  op: "call";
  stream: StreamId;
  fn: "next_u64";
  result_u64: Uint64;
}

export interface RngCallF64 {
  op: "call";
  stream: StreamId;
  fn: "next_f64";
  result_f64: number;
}

export type RngEntry = RngCreate | RngCallU64 | RngCallF64;

/* =========================
 * Units and Quantities
 * ========================= */

/** Subset of SI unit symbols reflected in units.schema.json */
export type UnitSymbol = "s" | "V" | "S" | "A" | "m" | "m/s";

/** Quantity value with unit */
export interface Quantity {
  value: number;
  unit: UnitSymbol;
}

/* =========================
 * Aggregate exports
 * ========================= */

export type {
  Vertex as DtsVertex,
  Hyperedge as DtsHyperedge,
  Model as DtsModel,
  EventRow as DtsEventRow,
  CausalRow as DtsCausalRow,
  RngEntry as DtsRngEntry,
  Quantity as DtsQuantity,
  UnitSymbol as DtsUnitSymbol,
  Uint64 as DtsUint64
};