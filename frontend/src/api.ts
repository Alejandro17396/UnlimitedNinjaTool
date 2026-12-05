import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import type { CcAttempt } from "./ccTypes";
import type {
  CandidateSource,
  FrozenPool,
  MaximumPool,
  ResolvedPool,
  SourceInfo,
} from "./collectionsApi";
import { t } from "./i18n";

export interface SingleStatObjective {
  stat_id: string;
  kind_id: string;
}
export type MaximumStatus =
  | "EXACT"
  | "NO_VALID_LOADOUT"
  | "NO_COMPATIBLE_CONTRIBUTION"
  | "UNSUPPORTED_OBJECTIVE"
  | "WORK_LIMIT_EXCEEDED";
export interface EquipmentMaximumScope {
  compositions: number[][];
}
export interface AccessoryMaximumScope {
  source: ContributionSource;
  relevance: Relevance;
  relevance_criteria: {
    stat_id: string;
    kind: string | null;
    comparator: Comparator;
  }[];
}
export interface MaximumResult<L, B, S> {
  status: MaximumStatus;
  objective: SingleStatObjective;
  stat_label: string;
  resolved_kind: {
    operation: string;
    stacking_rule: string | null;
    cap_policy: string | null;
  } | null;
  kind_label: string | null;
  maximum: { units: string } | null;
  scale: number;
  maximum_text: string | null;
  witness: { loadout: L; evaluation: B } | null;
  contributions: {
    label: string;
    value: string;
    stat: string;
    raw: {
      source: {
        set_id: string;
        piece_id: string | null;
        stage: string;
        threshold: number | null;
        pair: string | null;
      };
      effect_id: string | null;
      stat_id: string;
      kind: NonNullable<MaximumResult<L, B, S>["resolved_kind"]>;
      amount: { units: string };
    };
  }[];
  pool: {
    label: string;
    identity: string;
    candidate_count: number;
    catalogue_revision: string;
    /** What the pool was resolved from (a Collection or the whole catalogue) and its pool. */
    source?: SourceInfo | null;
    frozen?: FrozenPool | null;
  };
  scope: S;
  scope_label: string;
  reason: string | null;
  work: {
    preparation_steps: number;
    local_states: number;
    cover_transitions: number;
  };
  elapsed_ms: number;
}
export type EquipmentMaximum = MaximumResult<
  EquipmentLoadout,
  EquipmentBuild,
  EquipmentMaximumScope
>;
export type AccessoryMaximum = MaximumResult<
  AccessoryLoadout,
  AccessoryBuild,
  AccessoryMaximumScope
>;
export const statMaximumApi = {
  /**
   * `pool` is the Candidate Source of the form at the moment of the request, or the pool a set of
   * applied results froze. The value and the witness never come from outside it.
   */
  equipment: (
    objective: SingleStatObjective,
    scope: EquipmentMaximumScope,
    pool: MaximumPool = "ALL",
  ) =>
    invoke<EquipmentMaximum>("maximize_equipment_stat", {
      request: { objective, scope, pool },
    }),
  accessory: (
    objective: SingleStatObjective,
    scope: AccessoryMaximumScope,
    pool: MaximumPool = "ALL",
  ) =>
    invoke<AccessoryMaximum>("maximize_accessory_stat", {
      request: { objective, scope, pool },
    }),
};
export const assetUrl = (id: string) => convertFileSrc(id, "catalogue-asset");
export type Category = "Ninjas" | "Equipment" | "Accessories";
export interface Summary {
  id: string;
  name: string;
  portrait_id?: string | null;
  /** Display label; mechanics use `role_code`. */
  role?: string | null;
  /** Display label; mechanics use `combat_type_code`. */
  combat_type?: string | null;
  /** Typed values of a Ninja (`SUPPORT`, `GENJUTSU`...); absent for sets. */
  role_code?: string | null;
  combat_type_code?: string | null;
  rating?: string | null;
  /** Documented game release date, independent of import/source-message dates. */
  release_year?: number;
  release_month?: number;
  /** Awakening stages the Ninja can be resolved at, `BASE` first. */
  awakening_stages?: string[];
}
export interface Field {
  label: string;
  value: string | number | boolean | null;
  children: Field[];
}
export interface Asset {
  entity_id: string;
  asset_id: string;
  role: string;
  relative_path: string;
  media_type: string;
}
export interface Detail extends Summary {
  sections: Field[];
  assets: Asset[];
  player: Player;
}
export interface Fact {
  label: string;
  value: string;
  growth: number | null;
}
export interface Prose {
  awakening_stage?: string;
  heading: string;
  name: string;
  original: { text: string; language: string; provenance: string } | null;
  note: string | null;
}
export interface EffectRow {
  permanent_stat?: { stat_id: string; value: number; percent: boolean };
  cc_attempt?: CcAttempt;
  status_help?: {
    status_id: string;
    magnitude: number | null;
    removal_policy: string | null;
  } | null;
  id: string;
  effect: string;
  value: string;
  target: string;
  trigger: string;
  operation: string;
  stacking: string;
  cap: string;
  chance: string;
  duration: string;
  source: string;
  condition: string;
}
export interface Bonus {
  heading: string;
  stage: string;
  rows: EffectRow[];
  source_text: string | null;
  display_text?: string | null;
  editorial_notes?: {
    field: string;
    source: string;
    validation: string;
    note: string;
  }[];
  piece_ids: string[];
}
export interface Piece {
  id: string;
  name: string;
  group: string;
  stats: Fact[];
}
export interface EditorialNote {
  field: string;
  source: string;
  validation: string;
  note: string;
}
export interface SetVariant {
  stage: string;
  pieces: Piece[];
  bonuses: Bonus[];
  effects: EffectRow[];
  /** Stage-level provenance/corrections, e.g. a source image with stale piece stats. */
  editorial_notes?: EditorialNote[];
}
export interface Player {
  editorial_notes?: EditorialNote[];
  variants: SetVariant[];
  facts: Fact[];
  prose: Prose[];
  pieces: Piece[];
  bonuses: Bonus[];
  effects: EffectRow[];
}
export interface LedgerRow {
  source_id: string;
  source_actor_id: string;
  source_effect_id: string | null;
  source_piece_id: string | null;
  actor_id: string;
  stat_id: string;
  operation: string;
  value: number;
  stacking_rule: string | null;
  cap_policy: string | null;
}
export interface Evaluation {
  case_id: string;
  assertion_failures: string[];
  ledger: LedgerRow[];
  sections: Field[];
}
const commands = {
  Ninjas: ["list_ninjas", "get_ninja"],
  Equipment: ["list_equipment_sets", "get_equipment_set"],
  Accessories: ["list_accessory_sets", "get_accessory_set"],
} as const;
export const api = {
  list: (category: Category) => invoke<Summary[]>(commands[category][0]),
  detail: (category: Category, id: string) =>
    invoke<Detail>(commands[category][1], { id }),
  evaluate: () => invoke<Evaluation>("evaluate_demo"),
};
export function errorMessage(error: unknown): string {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    "message" in error
  ) {
    const labels: Record<string, string> = {
      NOT_FOUND: t("notFound"),
      DATABASE_UNAVAILABLE: t("unavailable"),
      INVALID_DATA: t("invalid"),
      INVALID_NAME: t("savedInvalidName"),
      EMPTY_LOADOUT: t("savedEmptyLoadout"),
      INVALID_LOADOUT: t("savedInvalidLoadout"),
      INVALID_BUILD: t("savedInvalidBuild"),
      NEEDS_ATTENTION: t("savedNeedsAttentionError"),
      INVALID_CRITERIA: t("egErrCriteria"),
      INVALID_SORT: t("egErrSort"),
      INVALID_LIMIT: t("egErrLimit"),
      INVALID_CURSOR: t("egErrCursor"),
      SUPERSEDED: t("egErrSuperseded"),
      INVALID_POOL: t("egErrPool"),
      INVALID_PROFILE: t("egErrProfile"),
      INVALID_PAGE: t("egErrPage"),
      EVALUATION_FAILED: t("egErrEvaluation"),
      INVALID_FORMATION: t("fbErrInvalid"),
      MEMBER_NOT_FOUND: t("fbErrMember"),
      POOL_EMPTY: t("coErrPoolEmpty"),
      DUPLICATE_NAME: t("coErrDuplicate"),
      INVALID_COLLECTION: t("coErrInvalid"),
    };
    return `${labels[String(error.code)] ?? t("error")}: ${String(error.message)}`;
  }
  return t("connectionError");
}

export type EquipmentSlot =
  "WEAPON" | "ARMOR" | "HEADBAND" | "CLOAK" | "BOOTS" | "BELT";
export type SlotKey =
  "weapon" | "armor" | "headband" | "cloak" | "boots" | "belt";
export interface EquipmentSelection {
  set_id: string;
  piece_id: string;
  stage: string;
}
export type EquipmentLoadout = Record<SlotKey, EquipmentSelection | null>;
export interface EquipmentOption extends EquipmentSelection {
  set_name: string;
  slot: EquipmentSlot;
  weapon_kind: string | null;
  name: string;
  stats: Fact[];
  asset_id: string | null;
}
export interface EquipmentOptions {
  pieces: EquipmentOption[];
  sets: SetPreview[];
  semantic?: SemanticOptions;
}
export interface BuildContribution {
  id: string;
  stat: string;
  value: string;
  operation: string;
  cap: string;
  stacking: string;
  source: string;
}
export interface GrantedBuildImmunity {
  source: {
    set_id: string;
    stage: string;
    threshold?: number | null;
    pair?: string | null;
  };
  immunity: { mechanic_id: string; value: number | null };
}
/** Engine result kept for Technical; summary rows expose the ledger indices they aggregate. */
export interface EquipmentBuildRaw {
  summary?: {
    ledger_indices: number[];
    stat_id?: string;
    operation?: string;
    value?: number;
    stacking_rule?: string | null;
    cap_policy?: string | null;
  }[];
  equipment?: { immunities?: GrantedBuildImmunity[] } | null;
  accessories?: { immunities?: GrantedBuildImmunity[] } | null;
  ledger?: { entry?: { value: number }; [key: string]: unknown }[];
  [key: string]: unknown;
}
export interface ConditionalEffect {
  id: string;
  source: string;
  support: string;
  timing: string;
  reason: string;
  rows: EffectRow[];
}
/** Result parts shared by every manual builder; all of it is computed by Rust. */
export interface BuildCommon {
  previews: PiecePreview[];
  summary: BuildContribution[];
  ledger: BuildContribution[];
  conditional_effects: ConditionalEffect[];
  raw: EquipmentBuildRaw;
}
export interface EquipmentBuild extends BuildCommon {
  equipped: EquipmentOption[];
  complete: boolean;
  active_bonuses: {
    set_id: string;
    set_name: string;
    threshold: number;
    support: string;
    text: Bonus;
  }[];
}
export const equipmentBuilderApi = {
  options: () => invoke<EquipmentOptions>("get_equipment_builder_options"),
  /** Only the filter options (scopes, stages, stats): the Library does not need the pieces. */
  semanticOptions: () =>
    invoke<SemanticOptions>("get_equipment_semantic_options"),
  evaluate: (loadout: EquipmentLoadout) =>
    invoke<EquipmentBuild>("evaluate_equipment_build", { loadout }),
  /** The scope of an Equipment query is its threshold (2, 4 or 6). */
  filter: (q: SemanticQuery) =>
    invoke<SemanticResult>("filter_equipment_sets", {
      query: {
        threshold: Number(q.scope),
        aggregation: q.aggregation,
        stage: q.stage,
        match_mode: q.match_mode,
        criteria: q.criteria,
      },
    }),
};

/**
 * Sort Results. Generate decides WHICH loadouts are valid; an order only decides how the valid ones
 * are listed. Rust owns the order (it needs the whole ranking), so these are only shapes: the keys
 * of an order travel with the query, and a different order is another search over the same pool.
 */
export type SortDirection = "ASC" | "DESC";
export type SortAggregate = "HIGHEST" | "LOWEST";
export type SortTarget =
  | { type: "STAT"; stat_id: string; kind: string | null }
  | {
      type: "AGGREGATE";
      group_id: string;
      function: SortAggregate;
      kind: string | null;
    };
export interface SortKey {
  target: SortTarget;
  direction: SortDirection;
}
/** A display group of the catalogue (`Defense`) that can be ordered by its highest or lowest member. */
export interface SortGroup {
  group_id: string;
  label: string;
  stat_ids: string[];
  /** The contribution types every member has. */
  kinds: SemanticKind[];
}
export interface SortOptions {
  /** Most keys one order may have. */
  max_keys: number;
  groups: SortGroup[];
}
/** Whether a listing has the order its request asked for (see `SearchPage.order`). */
export interface SortOrderStatus {
  requested: boolean;
  applied: boolean;
  /** Why an order that was asked for was not applied; the results then keep the default order. */
  reason: string | null;
}
/** What one sort key reads from a loadout, presented; null when nothing contributes to it. */
export interface SortValue {
  /** `Defense Lowest`, `CC Resistance`: what the key reads. */
  label: string;
  text: string | null;
}

/**
 * Equipment Generator (M8). Rust decides which complete loadouts satisfy the criteria, their
 * order, totals, composition and the cursor; these are only shapes.
 */
export interface GeneratorOptions {
  pool_identity?: string;
  /** The Candidate Source these options describe (the whole catalogue or a Collection). */
  source: SourceInfo;
  /** Stats a criterion can name (piece stats and set bonuses) with their contribution types. */
  stats: SemanticStat[];
  /** The compositions the pool allows, derived by Rust from its number of sets. */
  compositions: { parts: number[]; label: string }[];
  /** Which candidates the search covers; `CATALOGUE` is the whole catalogue. */
  pool_scope: string;
  pool_size: number;
  search_space: number;
  max_criteria: number;
  /** The sort keys an order may have and the groups it can aggregate. */
  sort: SortOptions;
  page_size: number;
  max_page_size: number;
  /** Backend default for variants per page; the frontend may request a smaller window. */
  variants_page_size: number;
}
export interface GeneratorQuery {
  match_mode: MatchMode;
  criteria: SemanticCriterion[];
  /** Pieces per set, largest first (`[2, 2, 2]`); empty means every composition. */
  compositions: number[][];
}
/** A new search: Rust ranks the query once and answers with its first page. */
export interface GeneratorSearchRequest {
  query: GeneratorQuery;
  /** The order of the listing; absent or empty is the default order. Never a filter. */
  sort?: SortKey[];
  /** Where the candidates come from; `All` when absent. Rust freezes the pool it resolves. */
  source?: CandidateSource;
  /** A pool a search froze: the same results in another order search exactly these candidates. */
  pool?: FrozenPool;
  /** Structural Combinations per page. */
  limit?: number;
}
/** Any page of a search already started; the query lets Rust rebuild a session that is gone. */
export interface GeneratorPageRequest {
  query: GeneratorQuery;
  sort?: SortKey[];
  /** The pool the search froze (`pool.frozen` of its first answer). */
  pool: FrozenPool;
  /** Opaque: the `session` of an earlier answer, unchanged. */
  session: string;
  /** Counted from 1. */
  page: number;
  limit?: number;
  progress?: import("./generatorSearch").GeneratorProgress;
}
export interface GeneratedLoadout {
  /** Exactly one selection per slot; copying it copies exactly this. */
  loadout: EquipmentLoadout;
  key: string;
  slots: EquipmentOption[];
  composition: { set_id: string; set_name: string; pieces: number }[];
  /** `4 + 2`, `2 + 2 + 2`, `6`... */
  composition_label: string;
  bonuses: EquipmentBuild["active_bonuses"];
  criteria: SemanticCriterionResult[];
  /** What each sort key of the order reads from this loadout, in the order of the keys. */
  sort_values: SortValue[];
  /**
   * The Equipment Builder's contextual preview of each of the six pieces for THIS loadout (same
   * engine result, same presentation). Variant pages and confirmed single-variant representatives
   * carry it.
   */
  previews: PiecePreview[];
}
/**
 * The identity of a Stage Profile for one query: the structural combination (sets and pieces per
 * set), the bonuses that are really active at their effective stage and the criterion totals.
 * Opaque: sent back unchanged to list the profile's concrete variants.
 */
export interface StageProfileKey {
  sets: { set_id: string; pieces: number }[];
  bonuses: { set_id: string; threshold: number; stage: string }[];
  totals: (number | null)[];
}
export interface VariantsSummary {
  /** Concrete variants of the profile; exact when `complete`, otherwise at least this many. */
  count: number;
  complete: boolean;
  /** No single variant is at least as good as every other in every static contribution. */
  has_tradeoffs: boolean;
  /** The representative is at least as good as every other variant everywhere. */
  representative_is_dominant: boolean;
  /**
   * There is no separate "unknown" value: when `complete` is false, or Rust could not compare the
   * contributions exactly, BOTH booleans are false. Known and complete, exactly one is true. The
   * screen therefore only ever states a trade-off (`has_tradeoffs`) and never claims there is none.
   */
}
/** A Stage Profile: the representative stands for it, its concrete variants are all kept. */
export interface StageProfile {
  id: string;
  key: StageProfileKey;
  variants: VariantsSummary;
  representative: GeneratedLoadout;
}
/**
 * A Structural Combination: only which sets take part and how many pieces each gives. Stages and
 * reincarnations make its stage profiles, never other combinations.
 */
export interface GeneratedCombination {
  id: string;
  /** Pieces per set, most first. */
  sets: { set_id: string; set_name: string; pieces: number }[];
  /** `4 + 2`, `2 + 2 + 2`, `6`... */
  composition_label: string;
  profiles: StageProfile[];
  /** Stage profiles; exact when `complete`, otherwise at least this many. */
  profile_count: number;
  /** Concrete variants of all the profiles; exact when `complete`, otherwise at least. */
  variant_count: number;
  complete: boolean;
}
/** What one page holds at each level, counted by Rust. */
export interface PageCounts {
  combinations: number;
  profiles: number;
  variants: number;
  /** Every number is exact; otherwise profiles and variants are "at least". */
  complete: boolean;
}
export interface SearchStatsDto {
  pool_size: number;
  search_space: number;
  /** Distinct aggregate states the solver created (it no longer examines loadouts one by one). */
  states_processed: number;
  transitions_considered: number;
  states_pruned: number;
  empty_slots: string[];
  elapsed_ms: number;
}
/**
 * One page of the Structural Combinations of a search session (M9.2). The ranking is made once; the
 * number of pages, and the total, are known from the first answer.
 */
export interface GeneratorPage {
  /** Opaque identifier of the Rust session the page came from. */
  session: string;
  page: number;
  page_size: number;
  page_count: number;
  /** Structural Combinations in the ranking; exact when `order_complete`, otherwise those found before the limit. */
  total_combinations: number;
  /**
   * The ranking examined the whole query, so the order covers every combination. When false it
   * reached its work limit: the combinations were ordered among themselves and others may exist.
   */
  order_complete: boolean;
  /** The order of the listing: applied, or kept at the default with the reason. */
  order: SortOrderStatus;
  combinations: GeneratedCombination[];
  counts: PageCounts;
  stats: SearchStatsDto;
  /** The pool this search froze when it started. */
  pool: ResolvedPool;
}
export interface VariantsRequest {
  query: GeneratorQuery;
  sort?: SortKey[];
  /** The pool the search froze: variants never leave it. */
  pool: FrozenPool;
  profile: StageProfileKey;
  /** Counted from 1 (the first when absent). */
  page?: number;
  /** Variants per page. */
  limit?: number;
}
/** One page of the concrete variants of a profile, in the order Rust lists them. */
export interface VariantsPage {
  variants: GeneratedLoadout[];
  /** Concrete variants of the profile; exact when `complete`, otherwise at least this many. */
  total: number;
  complete: boolean;
  page: number;
  page_size: number;
  page_count: number;
  /** Positions (from 1) of the first and last variant of this page; 0 when it holds none. */
  from: number;
  to: number;
  stats: SearchStatsDto;
}
export const equipmentGeneratorApi = {
  advance: (request: { session: string; resume?: boolean }) =>
    invoke<GeneratorPage>("advance_equipment_search", { request }),
  cancel: (request: { session: string }) =>
    invoke<GeneratorPage>("cancel_equipment_search", { request }),
  options: (source?: CandidateSource) =>
    invoke<GeneratorOptions>("get_equipment_generator_options", {
      source: source ?? null,
    }),
  start: (request: GeneratorSearchRequest) =>
    invoke<GeneratorPage>("start_equipment_search", { request }),
  page: (request: GeneratorPageRequest) =>
    invoke<GeneratorPage>("get_equipment_search_page", { request }),
  variants: (request: VariantsRequest) =>
    invoke<VariantsPage>("list_equipment_profile_variants", { request }),
};

export type AccessorySlot =
  | "HEADBAND"
  | "NECKLACE"
  | "PENDANT"
  | "AMULET"
  | "BANGLE"
  | "BRACELET"
  | "GLOVES"
  | "RING";
export type AccessorySlotKey =
  | "headband"
  | "necklace"
  | "pendant"
  | "amulet"
  | "bangle"
  | "bracelet"
  | "gloves"
  | "ring";
export type AccessoryFamily = "FORCE" | "CHAKRA" | "AGILITY" | "POWER";
export type AccessorySelection = EquipmentSelection;
export type AccessoryLoadout = Record<
  AccessorySlotKey,
  AccessorySelection | null
>;
export interface AccessoryOption extends AccessorySelection {
  set_name: string;
  slot: AccessorySlot;
  attribute_family: AccessoryFamily;
  /** Family code of the canonical pair the slot belongs to. */
  pair_family: string;
  name: string;
  stage_label: string;
  stats: Fact[];
  asset_id: string | null;
}
export interface AccessoryOptions {
  pieces: AccessoryOption[];
  sets: SetPreview[];
  semantic?: SemanticOptions;
}
export type BonusState =
  "ACTIVE" | "MISSING_PIECES" | "DIFFERENT_SETS" | "NO_BONUS_RECORDED";
/** Rust-resolved status of a pair (`category` set) or of the 8-piece bonus. */
export interface BonusStatus {
  /** Stable family code (FORCE, CHAKRA, ...) of a pair; null for the 8-piece bonus. */
  family: string | null;
  category: string | null;
  slots: string[];
  state: BonusState;
  active: boolean;
  reason: string | null;
  set_id: string | null;
  set_name: string | null;
  stage: string | null;
  stage_label: string | null;
  support: string | null;
  bonus: Bonus | null;
}
export interface AccessoryBuild extends BuildCommon {
  equipped: AccessoryOption[];
  complete: boolean;
  pairs: BonusStatus[];
  full_set: BonusStatus;
  active_bonuses: {
    kind: "PAIR" | "FULL_SET";
    category: string | null;
    set_id: string;
    set_name: string;
    stage: string;
    stage_label: string;
    support: string;
    text: Bonus;
  }[];
}
export const accessoryBuilderApi = {
  options: () => invoke<AccessoryOptions>("get_accessory_builder_options"),
  /** Only the filter options (scopes, stages, stats): the Library does not need the pieces. */
  semanticOptions: () =>
    invoke<SemanticOptions>("get_accessory_semantic_options"),
  evaluate: (loadout: AccessoryLoadout) =>
    invoke<AccessoryBuild>("evaluate_accessory_build", { loadout }),
  /** One independent filter group per scope (a pair family or `FULL_SET`). */
  filter: (query: AccessoryQuery) =>
    invoke<AccessoryFilterResult>("filter_accessory_sets", { query }),
};

/**
 * Accessory Generator (M9). Rust decides which complete eight-piece loadouts (four active pairs)
 * satisfy the criteria, their order, totals and the cursor; these are only shapes.
 */
export type ContributionSource = "SET_BONUSES" | "TOTAL_ACCESSORY";
export type Relevance = "ANY_VALID" | "EVERY_SET_CONTRIBUTES";
export interface AccessoryGeneratorOptions {
  pool_identity?: string;
  /** The Candidate Source these options describe (the whole catalogue or a Collection). */
  source: SourceInfo;
  /** Stats a criterion can name when the criteria measure the set bonuses. */
  bonus_stats: SemanticStat[];
  /** Stats a criterion can name when they measure the total accessory contribution. */
  total_stats: SemanticStat[];
  /** The order on offer when the criteria measure the set bonuses / the total. */
  sort_bonus: SortOptions;
  sort_total: SortOptions;
  /** Which candidates the search covers; `CATALOGUE` is the whole catalogue. */
  pool_scope: string;
  pool_size: number;
  set_count: number;
  search_space: number;
  max_criteria: number;
  page_size: number;
  max_page_size: number;
  /** Concrete variants shown per page. */
  variants_page_size: number;
}
export interface AccessoryGeneratorQuery {
  match_mode: MatchMode;
  criteria: SemanticCriterion[];
  source: ContributionSource;
  relevance: Relevance;
}
/** A new search: Rust ranks the query once and answers with its first page. */
export interface AccessoryGeneratorRequest {
  query: AccessoryGeneratorQuery;
  /** The order of the listing; absent or empty is the default order. Never a filter. */
  sort?: SortKey[];
  /** Where the candidates come from; `All` when absent. Rust freezes the pool it resolves. */
  source?: CandidateSource;
  /** A pool a search froze: the same results in another order search exactly these candidates. */
  pool?: FrozenPool;
  /** Structural Combinations per page. */
  limit?: number;
}
/** Any page of a search already started; the query lets Rust rebuild a session that is gone. */
export interface AccessoryPageRequest {
  query: AccessoryGeneratorQuery;
  sort?: SortKey[];
  /** The pool the search froze (`pool.frozen` of its first answer). */
  pool: FrozenPool;
  /** Opaque: the `session` of an earlier answer, unchanged. */
  session: string;
  /** Counted from 1. */
  page: number;
  limit?: number;
}
/** The set of one pair of a structural combination. */
export interface AccessoryPairSet {
  family: AccessoryFamily;
  family_label: string;
  slots: string[];
  set_id: string;
  set_name: string;
}
/** A pair bonus that is really active, at the stage Rust's rule gives it. */
export interface AccessoryProfilePair {
  family: AccessoryFamily;
  family_label: string;
  set_id: string;
  set_name: string;
  stage: string;
  stage_label: string;
}
export interface AccessoryProfileFull {
  set_id: string;
  set_name: string;
  stage: string;
  stage_label: string;
}
/**
 * The identity of a Stage Profile for one query: the stage of each pair bonus, the full-set stage
 * and the criterion totals. Opaque: sent back unchanged to list the profile's concrete variants.
 */
export interface AccessoryProfileKey {
  pairs: { family: AccessoryFamily; set_id: string; stage: string }[];
  full_set: { set_id: string; stage: string } | null;
  totals: (number | null)[];
}
export interface AccessoryGeneratedLoadout {
  /** Exactly one selection per slot; copying it copies exactly this. */
  loadout: AccessoryLoadout;
  key: string;
  slots: AccessoryOption[];
  /** Force, Chakra, Agility and Power as the Accessory Builder presents them. */
  pairs: BonusStatus[];
  full_set: BonusStatus;
  bonuses: AccessoryBuild["active_bonuses"];
  criteria: SemanticCriterionResult[];
  /** What each sort key of the order reads from this loadout, in the order of the keys. */
  sort_values: SortValue[];
  /** Contextual previews on variant pages and confirmed single-variant representatives. */
  previews: PiecePreview[];
}
export interface AccessoryStageProfile {
  id: string;
  key: AccessoryProfileKey;
  pairs: AccessoryProfilePair[];
  full_set: AccessoryProfileFull | null;
  variants: VariantsSummary;
  representative: AccessoryGeneratedLoadout;
}
/**
 * A Structural Combination: only the set of each of the four pairs (Force, Chakra, Agility,
 * Power). Stages make its stage profiles, never other combinations.
 */
export interface AccessoryGeneratedCombination {
  id: string;
  sets: AccessoryPairSet[];
  /** All four pairs belong to one set, so the full-set bonus can be active. */
  single_set: boolean;
  /** Some profile of this combination has an active full-set bonus. */
  has_full_set: boolean;
  profiles: AccessoryStageProfile[];
  /** Stage profiles; exact when `complete`, otherwise at least this many. */
  profile_count: number;
  /** Concrete variants of all the profiles; exact when `complete`, otherwise at least. */
  variant_count: number;
  complete: boolean;
}
export interface AccessorySearchStats {
  pool_size: number;
  search_space: number;
  states_processed: number;
  transitions_considered: number;
  states_pruned: number;
  empty_slots: string[];
  /** Pairs the pool cannot activate: no complete loadout exists while this is not empty. */
  empty_pairs: string[];
  elapsed_ms: number;
}
/** One page of the Structural Combinations of a search session (M9.2); the total is known from the first answer. */
export interface AccessoryGeneratorPage {
  progress?: import("./generatorSearch").GeneratorProgress;
  /** Opaque identifier of the Rust session the page came from. */
  session: string;
  page: number;
  page_size: number;
  page_count: number;
  /** Structural Combinations in the ranking; exact when order_complete, otherwise those found before the limit. */
  total_combinations: number;
  /** False: the search reached its work limit; combinations may be missing, the order is partial. */
  order_complete: boolean;
  /** The order of the listing: applied, or kept at the default with the reason. */
  order: SortOrderStatus;
  combinations: AccessoryGeneratedCombination[];
  counts: PageCounts;
  stats: AccessorySearchStats;
  /** The pool this search froze when it started. */
  pool: ResolvedPool;
}
export interface AccessoryVariantsRequest {
  query: AccessoryGeneratorQuery;
  sort?: SortKey[];
  /** The pool the search froze: variants never leave it. */
  pool: FrozenPool;
  profile: AccessoryProfileKey;
  /** Counted from 1 (the first when absent). */
  page?: number;
  limit?: number;
}
export interface AccessoryVariantsPage {
  variants: AccessoryGeneratedLoadout[];
  total: number;
  complete: boolean;
  page: number;
  page_size: number;
  page_count: number;
  from: number;
  to: number;
  stats: AccessorySearchStats;
}
export const accessoryGeneratorApi = {
  options: (source?: CandidateSource) =>
    invoke<AccessoryGeneratorOptions>("get_accessory_generator_options", {
      source: source ?? null,
    }),
  start: (request: AccessoryGeneratorRequest) =>
    invoke<AccessoryGeneratorPage>("start_accessory_search", { request }),
  page: (request: AccessoryPageRequest) =>
    invoke<AccessoryGeneratorPage>("get_accessory_search_page", { request }),
  advance: (request: { session: string; resume?: boolean }) =>
    invoke<AccessoryGeneratorPage>("advance_accessory_search", { request }),
  cancel: (request: { session: string }) =>
    invoke<AccessoryGeneratorPage>("cancel_accessory_search", { request }),
  variants: (request: AccessoryVariantsRequest) =>
    invoke<AccessoryVariantsPage>("list_accessory_profile_variants", {
      request,
    }),
};

/** Build-aware state of a bonus, resolved by Rust. Presentation never derives it. */
export type PreviewState = "ACTIVE" | "INCOMPLETE" | "BLOCKED" | "UNAVAILABLE";
/** A bonus that is not granted; it is labelled with the stage it would have at the piece's stage. */
export interface PotentialBonus {
  stage: string;
  stage_label: string;
  support: string;
  bonus: Bonus;
}
export interface BonusProgress {
  kind: "THRESHOLD" | "PAIR" | "FULL_SET";
  label: string;
  threshold: number | null;
  current: number;
  required: number;
  state: PreviewState;
  reason: string | null;
  note: string | null;
  effective_stage: string | null;
  effective_stage_label: string | null;
  support: string | null;
  /** The bonus really granted; present only when `state` is ACTIVE. */
  active: Bonus | null;
  potential: PotentialBonus | null;
}
/** Contextual preview of one equipped piece. */
export interface PiecePreview {
  slot: string;
  asset_id?: string | null;
  piece_id: string;
  set_id: string;
  set_name: string;
  name: string;
  stage: string;
  stage_label: string;
  contribution: Fact[];
  set_progress: { current: number; required: number } | null;
  bonuses: BonusProgress[];
}
/** A recorded catalogue bonus (Library preview); independent of any build. */
export interface CatalogueBonus {
  label: string;
  family: string | null;
  threshold: number | null;
  support: string;
  text: Bonus;
}
export interface SetPreview {
  set_id: string;
  set_name: string;
  stages: { stage: string; stage_label: string; bonuses: CatalogueBonus[] }[];
}

/** Semantic filters (M5D). Rust decides matches, stages and totals; these are only shapes. */
export type Comparator = "GTE" | "LTE" | "EQ" | "GT" | "LT";
export type MatchMode = "ALL" | "ANY";
export type Aggregation = "BONUS_ONLY" | "CUMULATIVE";
export interface SemanticCriterion {
  stat_id: string;
  /** Contribution type id; only sent for stats that have several. */
  kind: string | null;
  comparator: Comparator;
  value: number;
}
/** One query, common to both builders; the API layer maps `scope` to each command. */
export interface SemanticQuery {
  scope: string;
  aggregation: Aggregation;
  /** Exact registered stage; null means any registered stage. */
  stage: string | null;
  match_mode: MatchMode;
  criteria: SemanticCriterion[];
}
export interface SemanticKind {
  id: string;
  label: string;
  unit: string;
}
export interface SemanticStat {
  stat_id: string;
  label: string;
  kinds: SemanticKind[];
}
export interface SemanticScope {
  id: string;
  label: string;
  /** Short name for chips and tags (`Force`, `Full Set`, `6-piece`). */
  short_label: string;
  /** What one match is: `set`, `pair` or `full set`. */
  unit: string;
  /** Whether bonus-only and cumulative differ for this scope. */
  aggregation: boolean;
  /** Whether the user may choose which pieces a match projects (pair scopes). */
  projection: boolean;
}
export interface SemanticOptions {
  scopes: SemanticScope[];
  stages: { stage: string; label: string }[];
  stats: SemanticStat[];
}
export interface SemanticContribution {
  label: string;
  stage: string;
  stage_label: string;
  value: string;
}
export interface SemanticCriterionResult {
  stat_id: string;
  stat_label: string;
  kind_id: string | null;
  kind_label: string | null;
  comparator: Comparator;
  comparator_symbol: string;
  required: number;
  required_text: string;
  calculated: number | null;
  calculated_text: string | null;
  matched: boolean;
  contributions: SemanticContribution[];
}
export interface SemanticStageMatch {
  stage: string;
  stage_label: string;
  criteria: SemanticCriterionResult[];
  ignored_effects: number;
}
export interface SemanticSetMatch {
  set_id: string;
  set_name: string;
  stages: SemanticStageMatch[];
}
export interface SemanticResult {
  scope: string;
  /** The aggregation Rust applied (a scope with one bonus is always BONUS_ONLY). */
  aggregation: Aggregation;
  evaluated_sets: number;
  matches: SemanticSetMatch[];
}

/**
 * Advanced Filters of the Ninja selector (M7). Static information only: registered attributes and
 * static talent effects with the target they reach. Rust decides every match; these are shapes.
 */
export type TargetSide = "SELF" | "ALLY" | "ENEMY";
export interface OpponentScope {
  gender?: "MALE" | "FEMALE" | null;
  role: string | null;
  nature: string | null;
}
export interface DefensiveEquivalence {
  source: string;
  value: number;
  enemy_scope: string;
  enemy_target: Record<string, unknown>;
  universal: boolean;
  counted: boolean;
}
export interface NinjaTarget {
  gender?: "MALE" | "FEMALE" | null;
  opponent?: OpponentScope | null;
  side: TargetSide;
  /** Only for "allies of a Nature". */
  nature: string | null;
}
export interface NinjaAttributeCriterion {
  attribute: string;
  measure: "VALUE" | "GROWTH";
  comparator: Comparator;
  value: number;
}
export interface NinjaEffectCriterion {
  target: NinjaTarget;
  stat_id: string;
  kind: string | null;
  comparator: Comparator;
  value: number;
}
export interface NinjaQuery {
  immunities?: string[];
  /** Exact awakening stage the effects are resolved at; null means every stage. */
  stage: string | null;
  match_mode: MatchMode;
  attributes: NinjaAttributeCriterion[];
  effects: NinjaEffectCriterion[];
}
export interface NinjaFilterTarget {
  gender?: "MALE" | "FEMALE" | null;
  opponent?: OpponentScope | null;
  id: string;
  side: TargetSide;
  nature: string | null;
  label: string;
  /** The stats some Ninja gives this target statically. */
  stat_ids: string[];
}
export interface NinjaFilterOptions {
  immunities?: { code: string; label: string }[];
  attributes: { code: string; label: string }[];
  targets: NinjaFilterTarget[];
  stages: { stage: string; label: string }[];
  stats: SemanticStat[];
}
export interface NinjaAttributeResult {
  attribute: string;
  attribute_label: string;
  measure: "VALUE" | "GROWTH";
  measure_label: string;
  comparator: Comparator;
  comparator_symbol: string;
  required_text: string;
  recorded_text: string | null;
  matched: boolean;
}
export interface NinjaEffectResult {
  target_id: string;
  target_label: string;
  stat_id: string;
  stat_label: string;
  kind_id: string | null;
  kind_label: string | null;
  comparator: Comparator;
  comparator_symbol: string;
  required_text: string;
  calculated_text: string | null;
  matched: boolean;
  contributions: { label: string; value: string }[];
}
export interface NinjaStageMatch {
  stage: string;
  stage_label: string;
  effects: NinjaEffectResult[];
  unexpressed_effects: number;
}
export interface NinjaMatch {
  ninja_id: string;
  ninja_name: string;
  attributes: NinjaAttributeResult[];
  /** Only the awakenings that satisfy the whole query; empty without effect criteria. */
  stages: NinjaStageMatch[];
}
export interface NinjaFilterResult {
  evaluated_ninjas: number;
  unevaluable_ninjas: number;
  matches: NinjaMatch[];
}
export const ninjaFilterApi = {
  options: () => invoke<NinjaFilterOptions>("get_ninja_filter_options"),
  filter: (query: NinjaQuery) =>
    invoke<NinjaFilterResult>("filter_ninjas", { query }),
};

/** Which pieces of a matching set the Library shows; it never changes what matches. */
export type Projection = "MATCHING_PAIR" | "ENTIRE_MATCHING_SET";
/** One independent search for candidates of one zone of the Accessory loadout. */
export interface AccessoryFilterGroup {
  scope: string;
  aggregation: Aggregation;
  stage: string | null;
  match_mode: MatchMode;
  criteria: SemanticCriterion[];
  projection: Projection;
}
/** At most one group per scope; groups are searches of their own, not one boolean expression. */
export interface AccessoryQuery {
  groups: AccessoryFilterGroup[];
}
export interface AccessoryGroupMatch extends SemanticSetMatch {
  /** Pieces this match projects into the Library, decided by Rust. */
  piece_ids: string[];
}
export interface AccessoryGroupResult {
  scope: string;
  scope_label: string;
  short_label: string;
  /** `pair` or `full set`. */
  unit: string;
  aggregation: Aggregation;
  projection: Projection;
  evaluated_sets: number;
  matches: AccessoryGroupMatch[];
}
export interface PieceReason {
  scope: string;
  /** `FORCE MATCH`, `FULL SET MATCH`... */
  tag: string;
  stages: { stage: string; label: string }[];
}
export interface CandidatePiece {
  set_id: string;
  piece_id: string;
  reasons: PieceReason[];
}
export interface AccessoryFilterResult {
  groups: AccessoryGroupResult[];
  /** Union of every group's pieces; each piece appears once with all its reasons. */
  candidates: CandidatePiece[];
}

/**
 * Saved Loadouts (M5E): user data, apart from the catalogue. Rust resolves every stored selection
 * against the current catalogue, decides Complete/Partial and whether it can be applied, and builds
 * the card summary; these are only shapes. Nothing here is a catalogue object.
 */
export type SavedLoadoutStatus = "READY" | "NEEDS_ATTENTION";
export interface SavedSelection {
  asset_id?: string | null;
  set_id: string;
  set_name: string | null;
  piece_id: string;
  piece_name: string | null;
  stage: string;
  stage_label: string;
}
export interface SavedIssue {
  code: string;
  message: string;
}
export interface SavedSlot {
  slot: string;
  slot_label: string;
  selection: SavedSelection | null;
  issue: SavedIssue | null;
}
export interface SavedSummaryLine {
  /** `FORCE`... for an Accessory pair; null for an Equipment set line. */
  label: string | null;
  text: string;
  detail: string | null;
  state: "SET" | "SAME_SET" | "MIXED_SETS" | "INCOMPLETE" | "EMPTY";
}
export interface SavedLoadout {
  /** Opaque local identity, independent of the name. */
  id: number;
  kind: "equipment" | "accessory";
  name: string;
  created_at: string;
  updated_at: string;
  equipped: number;
  total: number;
  complete: boolean;
  status: SavedLoadoutStatus;
  can_apply: boolean;
  issue_count: number;
  slots: SavedSlot[];
  summary: SavedSummaryLine[];
}
/** The commands of one kind of Saved Loadout; every write is one explicit user action. */
export interface SavedLoadoutApi<L> {
  list: (query?: string) => Promise<SavedLoadout[]>;
  create: (name: string, loadout: L) => Promise<SavedLoadout>;
  rename: (id: number, name: string) => Promise<SavedLoadout>;
  /** "Update from current". */
  update: (id: number, loadout: L) => Promise<SavedLoadout>;
  duplicate: (id: number, name?: string) => Promise<SavedLoadout>;
  remove: (id: number) => Promise<void>;
  /** The stored selections to copy into a draft; Rust refuses one that needs attention. */
  apply: (id: number) => Promise<L>;
}
const savedApi = <L>(kind: "equipment" | "accessory"): SavedLoadoutApi<L> => ({
  list: (query) =>
    invoke<SavedLoadout[]>(`list_saved_${kind}_loadouts`, { query }),
  create: (name, loadout) =>
    invoke<SavedLoadout>(`create_saved_${kind}_loadout`, { name, loadout }),
  rename: (id, name) =>
    invoke<SavedLoadout>(`rename_saved_${kind}_loadout`, { id, name }),
  update: (id, loadout) =>
    invoke<SavedLoadout>(`update_saved_${kind}_loadout`, { id, loadout }),
  duplicate: (id, name) =>
    invoke<SavedLoadout>(`duplicate_saved_${kind}_loadout`, { id, name }),
  remove: (id) => invoke<void>(`delete_saved_${kind}_loadout`, { id }),
  apply: (id) => invoke<L>(`apply_saved_${kind}_loadout`, { id }),
});
export const savedEquipmentApi = savedApi<EquipmentLoadout>("equipment");
export const savedAccessoryApi = savedApi<AccessoryLoadout>("accessory");

/**
 * Ninja Builder (M6). The draft is a session object held by the app (`ManualNinjaBuild` on the
 * wire); Rust builds the Actor, resolves the awakening, checks weapons and evaluates. These are
 * only shapes: nothing here is a final stat and React derives no mechanic from a label.
 */
export type NatureCode =
  "NONE" | "FIRE" | "WATER" | "EARTH" | "WIND" | "THUNDER";
export interface NinjaProfile {
  opponent?: OpponentScope | null;
  character_id: string;
  nature: NatureCode;
  /** `BASE` is the Ninja without any awakening. */
  awakening_stage: string;
}
export interface PvpStats {
  needs_review?: boolean;
  speed?: number;
  hp?: number;
  physical_attack?: number;
  strategy_attack?: number;
  physical_defense?: number;
  strategy_defense?: number;
  initial_fury?: number;
  damage_rate_bps?: number;
  avoid_injury_bps?: number;
  aid_rate_bps?: number;
  counter_rate_bps?: number;
  crit_rate_bps?: number;
  punch_rate_bps?: number;
  control_resistance_bps?: number;
}
export interface NinjaBuildDraft {
  pvp?: PvpStats;
  profile: NinjaProfile;
  equipment: EquipmentLoadout;
  accessories: AccessoryLoadout;
}
export interface CodeLabel {
  code: string;
  label: string;
}
export interface NinjaAttribute {
  code: "FORCE" | "CHAKRA" | "AGILITY" | "POWER";
  label: string;
  stat_id: string;
  /** The recorded value; null when the catalogue has none. */
  value: number | null;
  growth: number | null;
  /** Static contributions to this same stat, kept apart from `value` (evaluation only). */
  contributions?: BuildContribution[];
}
export interface WeaponRule {
  kind: string;
  label: string;
  compatibility: "COMPATIBLE" | "INCOMPATIBLE" | "UNKNOWN";
  reason: string | null;
}
export interface NinjaOptions {
  character_id: string;
  name: string;
  portrait_id: string | null;
  role: CodeLabel;
  combat_type: CodeLabel | null;
  rating: string | null;
  attributes: NinjaAttribute[];
  awakening_stages: { stage: string; label: string }[];
  natures: CodeLabel[];
  weapon_rules: WeaponRule[];
}
export interface ResolvedGroup {
  ability: { kind: string; stage?: string; group_id?: string };
  label: string;
  rows: EffectRow[];
}
export interface AbilityEffects {
  skill_id: string;
  name: string;
  label: string;
  rows: EffectRow[];
}
export interface ResolvedNinja {
  character_id: string;
  name: string;
  stage: string;
  stage_label: string;
  talent: ResolvedGroup[];
  normal_attack: AbilityEffects | null;
  skills: AbilityEffects[];
  removed_groups: { group_id: string; stage: string; label: string }[];
  pending_patches: number;
}
export interface NinjaBuildIssue {
  scope: "NINJA" | "EQUIPMENT" | "ACCESSORY";
  /** Slot code (`WEAPON`...) when the issue belongs to one slot. */
  slot: string | null;
  code: string;
  message: string;
}
export type ContributionOrigin = "NINJA" | "EQUIPMENT" | "ACCESSORY";
/** The engine's provenance, unchanged; React shows it and never rebuilds it. */
export type Provenance = { origin: ContributionOrigin } & Record<
  string,
  unknown
>;
export interface ComposedContribution extends BuildContribution {
  origin: ContributionOrigin;
  provenance: Provenance;
  /** The effect also aims at other recipients; only this Ninja's part is counted. */
  shared_scope?: boolean;
  /** The piece behind this row has an issue (for example an incompatible weapon). */
  flagged: boolean;
}
export interface ContextReason {
  code: string;
  category: string;
  explanation: string;
}
export interface ComposedConditional {
  id: string;
  origin: ContributionOrigin;
  provenance: Provenance;
  source: string;
  support: string;
  timing: string;
  reasons: ContextReason[];
  rows: EffectRow[];
}
export interface NinjaSection {
  character_id: string;
  name: string;
  portrait_id: string | null;
  role: CodeLabel;
  combat_type: CodeLabel | null;
  rating: string | null;
  nature: CodeLabel;
  awakening: { stage: string; label: string };
  awakening_available: boolean;
  attributes: NinjaAttribute[];
  evaluated: boolean;
  /** Resolved effects selecting targets by Nature; zero means Nature changes nothing here. */
  nature_selector_effects: number;
  static_contributions: number;
}
interface BuildPart {
  equipped: number;
  total: number;
  complete: boolean;
  /** False when the loadout could not be reproduced against the catalogue. */
  evaluated: boolean;
  slots: SavedSlot[];
  summary: SavedSummaryLine[];
  previews: PiecePreview[];
}
export interface EquipmentPart extends BuildPart {
  active_bonuses: EquipmentBuild["active_bonuses"];
}
export interface AccessoryPart extends BuildPart {
  pairs: BonusStatus[];
  full_set: BonusStatus | null;
  active_bonuses: AccessoryBuild["active_bonuses"];
}
export interface NinjaBuild {
  defensive_equivalences?: DefensiveEquivalence[];
  /** `NEEDS_ATTENTION` is about an issue; a partial loadout is still `VALID`. */
  status: "VALID" | "NEEDS_ATTENTION";
  issues: NinjaBuildIssue[];
  ninja: NinjaSection;
  equipment: EquipmentPart;
  accessories: AccessoryPart;
  summary: BuildContribution[];
  ledger: ComposedContribution[];
  conditional_effects: ComposedConditional[];
  immunities: {
    mechanic_id: string;
    mechanic: string;
    value: number | null;
    source: string;
  }[];
  /** Stats the ledger touches whose final value is not calculated, and why. */
  unresolved_stats: {
    stat_id: string;
    stat: string;
    reason: string;
    explanation: string;
  }[];
  warnings: string[];
  raw: EquipmentBuildRaw;
}
export const ninjaBuilderApi = {
  options: (characterId: string) =>
    invoke<NinjaOptions>("get_ninja_options", { characterId }),
  resolved: (
    characterId: string,
    awakeningStage: string,
    expectedRevision?: number,
  ) =>
    invoke<ResolvedNinja>("get_resolved_ninja", {
      characterId,
      awakeningStage,
      ...(expectedRevision !== undefined ? { expectedRevision } : {}),
    }),
  evaluate: (build: NinjaBuildDraft) =>
    invoke<NinjaBuild>("evaluate_ninja_build", { build }),
};

/**
 * Saved Ninja Builds (M6.1): a user-owned copy of the whole Ninja Builder draft, stored by value
 * apart from the catalogue. Rust resolves the stored Ninja, awakening and pieces against the
 * current catalogue and decides whether the build can be loaded; these are only shapes.
 */
export interface SavedNinjaPart {
  equipped: number;
  total: number;
  complete: boolean;
  slots: SavedSlot[];
  summary: SavedSummaryLine[];
}
export interface SavedNinjaBuild {
  /** Opaque local identity, independent of the name. */
  id: number;
  kind: "ninja";
  name: string;
  created_at: string;
  updated_at: string;
  status: SavedLoadoutStatus;
  /** False when a stored reference is gone; an incompatible weapon does not block loading. */
  can_apply: boolean;
  issue_count: number;
  issues: NinjaBuildIssue[];
  ninja: {
    character_id: string;
    /** Absent when the catalogue no longer knows this Ninja. */
    name: string | null;
    portrait_id: string | null;
    role: CodeLabel | null;
    combat_type: CodeLabel | null;
    nature: CodeLabel;
    awakening_stage: string;
    awakening_label: string;
  };
  equipment: SavedNinjaPart;
  accessories: SavedNinjaPart;
}
export const savedNinjaApi = {
  list: (query?: string) =>
    invoke<SavedNinjaBuild[]>("list_saved_ninja_builds", { query }),
  /** Create a separately named build, including when another row has the same name. */
  create: (name: string, build: NinjaBuildDraft) =>
    invoke<SavedNinjaBuild>("create_saved_ninja_build", { name, build }),
  rename: (id: number, name: string) =>
    invoke<SavedNinjaBuild>("rename_saved_ninja_build", { id, name }),
  /** "Update from current". */
  update: (id: number, build: NinjaBuildDraft) =>
    invoke<SavedNinjaBuild>("update_saved_ninja_build", { id, build }),
  duplicate: (id: number, name?: string) =>
    invoke<SavedNinjaBuild>("duplicate_saved_ninja_build", { id, name }),
  remove: (id: number) => invoke<void>("delete_saved_ninja_build", { id }),
  /** The stored build to copy into the draft; Rust refuses one that needs attention. */
  load: (id: number) =>
    invoke<NinjaBuildDraft>("load_saved_ninja_build", { id }),
};
export type SavedNinjaApi = typeof savedNinjaApi;

/**
 * Formation Builder (M11). A Formation is a session document (`ManualFormation` on the wire): up
 * to four members, each an identity plus a complete Ninja Build, with gaps and order kept. The
 * Main is informative and is not part of it. Rust validates the composition (capacities, one
 * `character_id` once), evaluates every member together and decides every number; these are only
 * shapes, and React derives no mechanic from a label.
 */
export const FORMATION_POSITIONS = 4;
export interface FormationMember {
  /** Opaque identity of the member inside this document, independent of the Ninja. */
  member_id: number;
  build: NinjaBuildDraft;
}
export type MainBuild = Partial<Pick<NinjaBuildDraft,"equipment"|"accessories"|"pvp">> & {name?:string;portrait?:string|null;talent?:string|null;skill?:string|null};
export const chakraNatures = ["WATER", "THUNDER", "FIRE", "EARTH", "WIND"] as const;
export type ChakraNature = (typeof chakraNatures)[number];
export type ChakraLevels = Partial<Record<ChakraNature, number>>;
export interface ManualFormation {
  chakra_levels?: ChakraLevels;
  main?: MainBuild;
  /** Exactly four positions (`MEMBER 1`-`MEMBER 4`); a gap is `null`. */
  members: (FormationMember | null)[];
  /** The identity the next member receives; never reused inside the document. */
  next_member_id: number;
}
export const emptyFormation = (): ManualFormation => ({
  members: [null, null, null, null],
  next_member_id: 1,
});
/** Where the build of a new or replacing member comes from; Rust builds the catalogue one. */
export type MemberSource =
  | { kind: "CATALOGUE"; character_id: string }
  | { kind: "BUILD"; build: NinjaBuildDraft };
export interface FormationIssue {
  scope: "FORMATION" | "NINJA" | "EQUIPMENT" | "ACCESSORY";
  member_id: number | null;
  /** Position (0-3) of that member. */
  position: number | null;
  /** Members a composition problem involves. */
  member_ids: number[];
  slot: string | null;
  code: string;
  message: string;
  /** An incompatible weapon is reported and kept; it never blocks. */
  blocking: boolean;
}
export interface ReplaceCandidate {
  member_id: number;
  position: number;
  character_id: string;
  name: string;
  portrait_id: string | null;
  role: CodeLabel | null;
}
export interface ChangeOutcome {
  /** `UNCHANGED`: a replacement that would change nothing. */
  status: "ACCEPTED" | "UNCHANGED" | "REJECTED";
  formation: ManualFormation | null;
  member_id: number | null;
  issues: FormationIssue[];
  /** Members whose replacement would make the incoming Ninja valid; a suggestion only. */
  replace_candidates: ReplaceCandidate[];
}
/** One part of a summary row that one source contributes. */
export interface SummaryGroup {
  source_member_id: number;
  source_member_name: string;
  own: boolean;
  origin: ContributionOrigin;
  /** Formatted like the row. */
  value: string;
  ledger_indices: number[];
}
export interface FormationContribution extends BuildContribution {
  origin: ContributionOrigin;
  provenance: Provenance;
  source_member_id: number;
  source_member_name: string;
  recipient_member_id: number;
  scope: "OWN" | "FORMATION";
  flagged: boolean;
}
export interface FormationSummaryRow extends BuildContribution {
  ledger_indices: number[];
  groups: SummaryGroup[];
}
export interface FormationPending {
  /** Identity in the Formation's registry. */
  id: number;
  source_member_id: number;
  source_member_name: string;
  origin: ContributionOrigin;
  provenance: Provenance;
  source: string;
  support: string;
  timing: string;
  reasons: ContextReason[];
  rows: EffectRow[];
}
export interface FormationImmunity {
  mechanic_id: string;
  mechanic: string;
  value: number | null;
  source: string;
  origin: ContributionOrigin;
  provenance: Provenance;
  source_member_id: number;
  source_member_name: string;
  recipient_member_id: number;
  scope: "OWN" | "FORMATION";
}
export type CardBonuses = Partial<Record<Extract<keyof PvpStats, `${string}_bps`>, [number, number]>>;
export interface FormationMemberResult {
  card_bonuses?: CardBonuses;
  combat_program?: import("./combatRules").CombatProgram;
  defensive_equivalences?: DefensiveEquivalence[];
  member_id: number;
  position: number;
  status: "VALID" | "NEEDS_ATTENTION";
  issues: NinjaBuildIssue[];
  ninja: NinjaSection;
  equipment: EquipmentPart;
  accessories: AccessoryPart;
  summary: FormationSummaryRow[];
  ledger: FormationContribution[];
  immunities: FormationImmunity[];
  own_pending: number[];
  ally_pending: number[];
  unresolved_stats: NinjaBuild["unresolved_stats"];
  warnings: string[];
  /** Left out of an evaluation (it is large): `formationApi.inspect` produces it on demand. */
  technical?: unknown;
}
export interface FormationEvaluation {
  status: "VALID" | "NEEDS_ATTENTION";
  issues: FormationIssue[];
  members: FormationMemberResult[];
  pending: FormationPending[];
  warnings: string[];
}
export interface OpeningRow {
  member_id: number;
  name: string;
  rival: boolean;
  pvp_speed: number | null;
  needs_review: boolean;
  bonuses: {
    source: string;
    rival: boolean;
    effect: string;
    points: number | null;
  }[];
  speed: number | null;
}
export function openingOrder(input: {
  formation: ManualFormation;
  opponent?: ManualFormation;
}) {
  return invoke<OpeningRow[]>("pvp_opening_order", input);
}

export const formationApi = {
  evaluate: (formation: ManualFormation) =>
    invoke<FormationEvaluation>("evaluate_formation", { formation }),
  add: (formation: ManualFormation, source: MemberSource) =>
    invoke<ChangeOutcome>("add_formation_member", { formation, source }),
  replace: (
    formation: ManualFormation,
    memberId: number,
    source: MemberSource,
  ) =>
    invoke<ChangeOutcome>("replace_formation_member", {
      formation,
      memberId,
      source,
    }),
  /** The engine's own result for one member, evaluated again; read only in Technical. */
  inspect: (formation: ManualFormation, memberId: number) =>
    invoke<unknown>("inspect_formation_member", { formation, memberId }),
  remove: (formation: ManualFormation, memberId: number) =>
    invoke<ChangeOutcome>("remove_formation_member", { formation, memberId }),
  move: (formation: ManualFormation, memberId: number, to: number) =>
    invoke<ChangeOutcome>("move_formation_member", {
      formation,
      memberId,
      to,
    }),
};

/**
 * Saved Formations (M11): a user-owned copy of the whole Formation, every member stored by value
 * apart from the catalogue and from Saved Ninja Builds. Rust resolves identities, capacities and
 * references against the current catalogue and decides whether the Formation can be loaded.
 */
export interface SavedFormationMember {
  member_id: number;
  position: number;
  ninja: SavedNinjaBuild["ninja"];
  equipment: SavedNinjaPart;
  accessories: SavedNinjaPart;
}
export interface SavedFormation {
  /** Opaque local identity, independent of the name. */
  id: number;
  kind: "formation";
  name: string;
  created_at: string;
  updated_at: string;
  status: SavedLoadoutStatus;
  /** False when a stored reference or the composition cannot be reproduced. */
  can_apply: boolean;
  issue_count: number;
  issues: FormationIssue[];
  member_count: number;
  members: SavedFormationMember[];
}
export const savedFormationApi = {
  get: (id: number) => invoke<SavedFormation>("get_saved_formation", { id }),
  list: (query?: string) =>
    invoke<SavedFormation[]>("list_saved_formations", { query }),
  /** "Save" of a new document and "Save As": always a new saved Formation. */
  create: (name: string, formation: ManualFormation) =>
    invoke<SavedFormation>("create_saved_formation", { name, formation }),
  rename: (id: number, name: string) =>
    invoke<SavedFormation>("rename_saved_formation", { id, name }),
  /** "Save" of a loaded document: replaces the stored Formation of that identity. */
  update: (id: number, formation: ManualFormation) =>
    invoke<SavedFormation>("update_saved_formation", { id, formation }),
  duplicate: (id: number, name?: string) =>
    invoke<SavedFormation>("duplicate_saved_formation", { id, name }),
  remove: (id: number) => invoke<void>("delete_saved_formation", { id }),
  /** The stored Formation to copy into the workspace; Rust refuses one that needs attention. */
  load: (id: number) => invoke<ManualFormation>("load_saved_formation", { id }),
};
export type SavedFormationApi = typeof savedFormationApi;
