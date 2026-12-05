import { invoke } from "@tauri-apps/api/core";
import type { CandidateSource, SourceInfo } from "./collectionsApi";
import type {
  SemanticStat,
  SemanticCriterion,
  MatchMode,
  EquipmentSelection,
  AccessorySelection,
  NinjaProfile,
  NatureCode,
  ContributionSource,
  Relevance,
  NinjaBuildDraft,
  NinjaBuild,
  SavedSlot,
  PiecePreview,
  BonusStatus,
  OpponentScope,
  Comparator,
  MaximumStatus,
  SingleStatObjective,
  SortKey,
  SortOptions,
  SortValue,
} from "./api";
export interface CertifiedCount {
  status: "EXACT" | "PENDING" | "NOT_CERTIFIED" | "INCOMPLETE";
  value: string | null;
}
export interface Projection {
  units: string;
  present: boolean;
}
export interface NinjaOption {
  id: string;
  name: string;
  portrait_id: string | null;
  role: string;
  combat_type: string | null;
  awakenings: string[];
}
export interface NinjaGeneratorOptions {
  ninjas: NinjaOption[];
  stats: SemanticStat[];
  equipment: { candidates: EquipmentSelection[] };
  accessories: { candidates: AccessorySelection[] };
  compositions: number[][];
  natures: NatureCode[];
  equipment_sets: Record<string, string>;
  accessory_sets: Record<string, string>;
  /** What an order may name (Order Results). */
  sort?: SortOptions;
}
/**
 * The query of a Ninja search with each pool given as a Candidate Source. Rust resolves the three
 * sources (and narrows the Ninjas by role and by the manual selection: `Source ∩ Role ∩ Manual`)
 * into explicit pools before anything combinatorial is prepared, and the search keeps them.
 */
export interface NinjaQuery {
  opponent?: OpponentScope | null;
  ninjas: {
    source: CandidateSource;
    /** Empty: any role. */
    roles: string[];
    /** null: the manual selection is off. An empty list selects nobody and cannot be searched. */
    manual: string[] | null;
    awakenings: string[];
    natures: NatureCode[];
  };
  equipment_candidates: CandidateSource;
  accessory_candidates: CandidateSource;
  compositions: number[][];
  accessory_scope: "ACTIVE_PAIRS" | "ALL_COMPLETE";
  accessory_source: ContributionSource;
  accessory_relevance: Relevance;
  match_mode: MatchMode;
  criteria: SemanticCriterion[];
}
/**
 * Ninja Maximum: the exact maximum of one stat over the universe a Ninja Generator query selects,
 * WITHOUT its requirements (thresholds, ALL/ANY and other criteria are not part of it). The scope is
 * the query's candidates and nothing else; Rust resolves the Candidate Sources into explicit pools.
 */
export interface NinjaMaximumScope {
  opponent?: OpponentScope | null;
  ninjas: NinjaQuery["ninjas"];
  equipment_candidates: CandidateSource;
  accessory_candidates: CandidateSource;
  compositions: number[][];
  accessory_scope: "ACTIVE_PAIRS" | "ALL_COMPLETE";
  accessory_source: ContributionSource;
  accessory_relevance: Relevance;
  /** Direction and type only (never a threshold). Read for Every set contributes; empty: the objective itself. */
  relevance_criteria: {
    stat_id: string;
    kind: string | null;
    comparator: Comparator;
  }[];
}
export interface NinjaMaximumRequest {
  objective: SingleStatObjective;
  scope: NinjaMaximumScope;
}
export interface NinjaMaximumResult {
  status: MaximumStatus;
  objective: SingleStatObjective;
  stat_label: string;
  kind_label: string | null;
  /** Exact integer units at `scale`, as a decimal string; only with EXACT. */
  maximum: { units: string } | null;
  scale: number;
  maximum_text: string | null;
  witness: { build: NinjaBuildDraft; evaluation: NinjaBuild } | null;
  breakdown: { ninja: string; equipment: string; accessories: string } | null;
  contributions: {
    origin: "NINJA" | "EQUIPMENT" | "ACCESSORY";
    label: string;
    stat: string;
    value: string;
    amount: { units: string };
  }[];
  scope_label: string;
  universe: { ninjas: number; contexts: number; examined: number };
  relevance_basis: "NOT_APPLICABLE" | "CRITERIA" | "OBJECTIVE";
  /** The numeric contract this engine certifies under (the Ninja engine's binary grid). */
  precision: string;
  reason: string | null;
  elapsed_ms: number;
}
/** The value an identity or a Family is ordered by: the best vector one valid build reaches. */
export interface NinjaRank {
  /** false: there is no exact ranking for it (it is listed after every ranked one). */
  exact: boolean;
  values: SortValue[];
}
/** How the requested order was applied to a Ninja search. */
export interface NinjaOrder {
  requested: boolean;
  /** The results follow the keys (always true when none was requested). */
  applied: boolean;
  /** Why an order that was asked for was not applied; the results then keep the default order. */
  reason: string | null;
  applied_sort: SortKey[];
  labels: string[];
  uncertified_ninjas: number;
}
export interface NinjaResult {
  ninja_id: string;
  role: string;
  combat_type: string | null;
  families: CertifiedCount;
  concrete_builds: CertifiedCount;
  eligible_contexts: number;
  baseline_satisfied_contexts: number;
  found_families?: string;
  found_concrete_builds?: string;
}
export interface Work {
  preparation: number;
  states: number;
  transitions: number;
}
export interface PreflightContext {
  context: NinjaProfile;
  baseline: Projection[];
  baseline_satisfies: boolean;
  residuals: number[];
  status: string;
  equipment_states: number | null;
  accessory_states: number | null;
  issue: string | null;
}
export interface Dimension {
  criterion: SemanticCriterion;
  kind: {
    operation: string;
    stacking_rule: string | null;
    cap_policy: string | null;
  };
}
/** Where each side of a search came from (presentation; the search keeps its explicit pools). */
export interface NinjaSources {
  ninja_source: SourceInfo;
  ninja_ids: string[];
  manual_outside: string[];
  equipment: SourceInfo;
  accessories: SourceInfo;
}
export interface NinjaSearch {
  session_id: string;
  sources?: NinjaSources | null;
  ninjas: NinjaResult[];
  preflight: PreflightContext[];
  dimensions: Dimension[];
  work: Work;
  order?: NinjaOrder;
  /** With an applied order: what each identity is ordered by. */
  ranks?: Record<string, NinjaRank>;
  progress?: {
    status: "RUNNING" | "CANCELLED" | "COMPLETE" | "INCOMPLETE";
    total_contexts: number;
    pending_contexts: number;
    partial_contexts: number;
    completed_contexts: number;
    solved_contexts: number;
    unresolved_contexts: number;
    batches: number;
    statistics: {
      relation_evaluations: number;
      relation_cache_hits: number;
      avoided_transitions: number;
      peak_live_units: number;
    };
  };
  reason?: string | null;
}
export interface BuildFamily {
  id: number;
  context: NinjaProfile;
  equipment: string;
  accessories: string;
  concrete_builds: CertifiedCount;
  combined_profiles: CertifiedCount;
  universal: boolean;
  /** With an applied order: what this Family is ordered by. */
  rank?: NinjaRank;
}
export interface DomainProfile {
  signature: {
    sets: {
      set_id: string;
      pieces: number;
      slots: number | null;
      bonuses: { threshold: number; pair: number | null; stage: string }[];
    }[];
  };
  contributions: Projection[];
  concrete_count: string;
}
export interface CombinedProfile {
  id: number;
  context: NinjaProfile;
  baseline: Projection[];
  equipment: DomainProfile;
  accessories: DomainProfile;
  total: Projection[];
  concrete_count: string;
}
export interface ProfilePage {
  offset: number;
  items: CombinedProfile[];
  count: CertifiedCount;
  has_more: boolean;
  issue: string | null;
  work: Work;
}
export interface ConcretePage {
  offset: string;
  items: NinjaBuildDraft[];
  count: CertifiedCount;
  has_more: boolean;
  work: Work;
  presentation: ConcreteBuildPresentation[];
}
export interface ConcreteGear {
  slots: (SavedSlot & {
    asset_id: string | null;
    pair_family: string | null;
  })[];
  previews: PiecePreview[];
}
export interface ConcreteBuildPresentation {
  equipment: ConcreteGear;
  accessories: ConcreteGear;
  pairs: BonusStatus[];
}
export const ninjaGeneratorApi = {
  options: () => invoke<NinjaGeneratorOptions>("get_ninja_generator_options"),
  start: (query: NinjaQuery, sort: SortKey[] = []) =>
    invoke<NinjaSearch>("start_ninja_search", { request: { query, sort } }),
  advance: (session_id: string, resume = false) =>
    invoke<NinjaSearch>("advance_ninja_search", {
      request: { session_id, resume },
    }),
  cancel: (session_id: string) =>
    invoke<NinjaSearch>("cancel_ninja_search", { request: { session_id } }),
  /** The results of the current search in another order: it searches again over its frozen query. */
  applyOrder: (session_id: string, sort: SortKey[]) =>
    invoke<NinjaSearch>("apply_ninja_order", {
      request: { session_id, sort },
    }),
  families: (session_id: string, ninja_id: string, offset: number) =>
    invoke<BuildFamily[]>("get_ninja_families", {
      request: { session_id, ninja_id, offset, limit: 10 },
    }),
  profiles: (
    session_id: string,
    family_id: number,
    offset: number,
    limit = 5,
  ) =>
    invoke<ProfilePage>("get_ninja_profiles", {
      request: { session_id, family_id, offset, limit },
    }),
  concrete: (
    session_id: string,
    family_id: number,
    profile_id: number,
    offset: string,
  ) =>
    invoke<ConcretePage>("get_ninja_concrete_builds", {
      request: { session_id, family_id, profile_id, offset, limit: 6 },
    }),
  inspect: (
    session_id: string,
    family_id: number,
    profile_id: number,
    offset: string,
  ) =>
    invoke<NinjaBuild>("inspect_generated_ninja_build", {
      request: { session_id, family_id, profile_id, offset },
    }),
};
export const ninjaMaximumApi = {
  find: (request: NinjaMaximumRequest) =>
    invoke<NinjaMaximumResult>("maximize_ninja_stat", { request }),
};
export function countText(count: CertifiedCount) {
  return count.status === "EXACT" && count.value !== null
    ? BigInt(count.value).toLocaleString()
    : count.status.replaceAll("_", " ").toLowerCase();
}
export function projectionText(value: Projection) {
  if (!value.present) return "Absent";
  let n = BigInt(value.units);
  const negative = n < 0n;
  if (negative) n = -n;
  const whole = n / 1000000n;
  const fraction = (n % 1000000n)
    .toString()
    .padStart(6, "0")
    .replace(/0+$/, "");
  return `${negative ? "-" : ""}${whole.toLocaleString()}${fraction ? `.${fraction}` : ""}`;
}
