import { invoke } from "@tauri-apps/api/core";
import type {
  AccessoryLoadout,
  AccessoryOption,
  EquipmentOption,
  EquipmentLoadout,
  EquipmentSelection,
  NinjaBuildDraft,
  EffectRow,
  PiecePreview,
  ManualFormation,
  NinjaProfile,
  Prose,
} from "./api";
export type ComparisonDomain =
  "NINJA" | "EQUIPMENT" | "ACCESSORY" | "FORMATION";
export type Recipe =
  | { type: "EQUIPMENT_BUILD"; loadout: EquipmentLoadout }
  | {
      type: "EQUIPMENT_SET";
      set_id: string;
      stage: string;
      weapon: string | null;
      choices?: Record<string, string>;
    }
  | { type: "EQUIPMENT_PIECE"; selection: EquipmentSelection }
  | { type: "ACCESSORY_BUILD"; loadout: AccessoryLoadout }
  | { type: "ACCESSORY_SET"; set_id: string; stage: string }
  | { type: "NINJA_BUILD"; build: NinjaBuildDraft }
  | { type: "FORMATION_BUILD"; formation: ManualFormation }
  | { type: "NINJA_BASE"; character_id: string; awakening_stage: string };
export type ComparisonSource =
  | { kind: "RECIPE"; recipe: Recipe; name: string | null; origin: string }
  | { kind: "SAVED"; domain: ComparisonDomain; id: number };
export interface SelectionSnapshot {
  captured_catalogue?: CatalogueIdentity | null;
  recipe: Recipe;
  catalogue_recipe: Recipe | null;
  name: string;
  origin: string;
  captured_at: string;
}
export type Change = "ADDED" | "REMOVED" | "MODIFIED" | "UNCHANGED";
export interface SemanticFact {
  lineage: string;
  label: string;
  semantics: Record<string, unknown> | null;
  source: Record<string, unknown>;
  reasons: string[];
}
export interface SemanticDifference {
  change: Change;
  a: SemanticFact | null;
  b: SemanticFact | null;
  changed_fields: string[];
}
export interface NumericKey {
  recipient: string;
  stat_id: string;
  operation: string;
  stacking_rule: string | null;
  cap_policy: string | null;
  qualifiers: Record<string, unknown>;
}
export interface NumericCell {
  state: "APPLIED" | "ABSENT" | "UNKNOWN" | "UNAVAILABLE";
  value: number | null;
  parts: { value: number | null; source: Record<string, unknown> }[];
}
export interface NumericDifference {
  key: NumericKey;
  a: NumericCell;
  b: NumericCell;
  delta: number | null;
  change: Change;
  reason: string | null;
  projection?: Projection;
}
export interface Projection {
  self_a?: SelfEligibility | null;
  self_b?: SelfEligibility | null;
  audience?: "SELF_ONLY" | "TEAM" | "OTHER_RECIPIENTS";
  has_defensive_equivalent?: boolean;
  status:
    | "COMPARABLE"
    | "DIFFERENT_COVERAGE"
    | "DIFFERENT_DISTRIBUTION"
    | "SCENARIO_DEPENDENT"
    | "NOT_COMPARABLE"
    | "UNAVAILABLE";
  coverage: {
    a: Record<string, unknown>[];
    b: Record<string, unknown>[];
    different: boolean;
    disjoint: boolean;
    axes: {
      axis: string;
      shared: unknown[];
      a_only: unknown[];
      b_only: unknown[];
      a_unrestricted: boolean;
      b_unrestricted: boolean;
    }[];
  };
  different_distribution: boolean;
  included: Record<string, unknown>[];
  excluded: Record<string, unknown>[];
  coverage_included: Record<string, unknown>[];
  coverage_excluded: Record<string, unknown>[];
  label: string;
  included_labels: string[];
  excluded_labels: string[];
}
export interface SelfEligibility {
  state:
    | "GUARANTEED"
    | "CONFIGURABLE"
    | "SCENARIO_DEPENDENT"
    | "IMPOSSIBLE"
    | "UNKNOWN";
  natures: string[];
  current_nature: string;
  current_eligible: boolean;
  conditions: { selected: boolean; selector: Record<string, unknown> }[];
}
export interface SelfNatureOption {
  nature: string;
  contributions: {
    key: NumericKey;
    value: number;
    selection_dependent: boolean;
    source: Record<string, unknown>;
  }[];
}
export interface ComparisonItem {
  formation?: FormationContext | null;
  piece_previews?: Record<string, PiecePreview>;
  self_nature_options?: SelfNatureOption[];
  visual_name?: string;
  asset_id?: string | null;
  visual_slots?: Record<string, VisualSlot>;
  effect_reasons?: Record<
    string,
    { code: string; category: string; explanation: string }[]
  >;
  selection: SelectionSnapshot;
  domain: ComparisonDomain;
  source_type: "BASE" | "BUILD";
  catalogue: CatalogueIdentity;
  equipped: number;
  total: number;
  can_open: boolean;
  builder_recipe: Recipe | null;
  issues: string[];
  metadata: Record<string, unknown>;
  attributes: unknown;
  documentary: { heading: string; name: string; note: string | null }[];
  recorded_prose?: Prose[];
  bonus_rows: Record<string, EffectRow[]>;
  effect_rows: Record<string, EffectRow[]>;
}
export interface VisualSlot {
  slot: string;
  piece_id?: string | null;
  name: string | null;
  set_name: string | null;
  set_id: string | null;
  stage: string | null;
  asset_id: string | null;
}
export interface CatalogueIdentity {
  pack_id: string;
  pack_version: string;
  revision: number;
}
export type StatDirections = Record<
  string,
  {
    friendly: "BENEFIT" | "PENALTY" | null;
    enemy: "BENEFIT" | "PENALTY" | null;
  }
>;
export interface ComparisonResponse {
  recorded_grants?: [RecordedGrant[], RecordedGrant[]];
  player?: PlayerViews;
  stat_directions?: StatDirections;
  formation?: FormationDifferences | null;
  catalogue: CatalogueIdentity;
  a: ComparisonItem | null;
  b: ComparisonItem | null;
  differences: {
    numeric: NumericDifference[];
    profiles?: NumericDifference[];
    effects: SemanticDifference[];
    immunities: SemanticDifference[];
    documentation: SemanticDifference[];
    components: SemanticDifference[];
    bonuses: SemanticDifference[];
  } | null;
  stat_labels: Record<string, string>;
}
export interface PlayerTarget {
  quantity?: number | null;
  ranking_key?: string | null;
  side: "SELF" | "ALLY" | "ENEMY";
  include_self: boolean;
  selection: string;
  roles: string[];
  natures: string[];
  genders?: string[];
  combat_types: string[];
  character_ids: string[];
  character_group_ids: string[];
  is_main_character?: boolean | null;
}
export interface RecordedGrant {
  stat: string;
  rank_stat: string;
  highest: boolean;
  value: number;
  text: string;
}
export interface PlayerTerm {
  stat: string;
  operation: string;
  value: number | null;
  target: PlayerTarget;
  source: Record<string, unknown>;
  supported: boolean;
  conditional: boolean;
  activation?: Record<string, unknown>;
  stacking: string | null;
  cap: string | null;
  qualifiers: Record<string, unknown>;
}
export interface PlayerAmount {
  value: number | null;
  parts: number[];
  natures: string[];
  unknown: boolean;
}
export interface PlayerPredicate {
  target: PlayerTarget;
  opponent: boolean;
}
export interface PlayerRow {
  comparison_group?: number;
  shared_recipient_scope?: boolean;
  stat: string;
  operation: string;
  audience: "OWN" | "ALLIES" | "ENEMIES";
  a: PlayerAmount;
  b: PlayerAmount;
  component_values: [number[], number[]];
  outcome: "A" | "B" | "TIE" | "UNKNOWN" | "QUANTITY";
  dominance: "A" | "B" | null;
  context: {
    included: PlayerPredicate[];
    excluded: PlayerPredicate[];
    roles: string[];
    proof_limited: boolean;
  };
}
export interface PlayerViews {
  a: PlayerTerm[];
  b: PlayerTerm[];
  individual: PlayerRow[];
  captured: PlayerRow[];
  potential: PlayerRow[];
  impact_captured: PlayerRow[];
  impact_potential: PlayerRow[];
  captured_links?: LayerLink[];
  potential_links?: LayerLink[];
}
export interface LayerLink {
  original_group: number;
  audience: PlayerRow["audience"];
  layer: string;
  beneficiary: PlayerRow["audience"];
  complete: boolean;
  cases: [number, number][];
}
export const domainOfRecipe = (r: Recipe): ComparisonDomain =>
  r.type === "FORMATION_BUILD"
    ? "FORMATION"
    : r.type.startsWith("EQUIPMENT")
      ? "EQUIPMENT"
      : r.type.startsWith("ACCESSORY")
        ? "ACCESSORY"
        : "NINJA";
export const recipeSource = (
  recipe: Recipe,
  name: string | null = null,
  origin = "BUILDER",
): ComparisonSource => ({ kind: "RECIPE", recipe, name, origin });
export const comparisonApi = {
  pieces: (domain: "EQUIPMENT" | "ACCESSORY") =>
    invoke<(EquipmentOption | AccessoryOption)[]>("list_comparison_pieces", {
      domain,
    }),
  capture: (source: ComparisonSource) =>
    invoke<SelectionSnapshot>("capture_comparison", {
      source: structuredClone(source),
    }),
  evaluate: (request: {
    a: SelectionSnapshot | null;
    b: SelectionSnapshot | null;
    formation_query?: PackageQuery;
  }) =>
    invoke<ComparisonResponse>("evaluate_comparison", {
      request: { a: request.a, b: request.b },
      ...(request.formation_query
        ? { formationQuery: request.formation_query }
        : {}),
    }),
};

export interface PackageQuery {
  nature?: string;
  role?: string;
  gender?: string;
  combat_type?: string;
  character_id?: string;
  character_group_ids?: string[];
  opponent?: { nature?: string; role?: string; gender?: string };
}
export interface NumericFact {
  key: NumericKey;
  value: number | null;
  parts: NumericCell["parts"];
}
export interface FormationFacts {
  evaluable: boolean;
  numeric: NumericFact[];
  immunities: SemanticFact[];
}
export interface QualifiedTerm {
  contribution_ref: string;
  source: Record<string, unknown>;
  key: NumericKey | null;
  known_value: number | null;
  restrictions: string[];
  availability: string;
  blocks_nature_baseline: boolean;
}
export interface PackageProfile {
  query: PackageQuery;
  facts: FormationFacts;
  residual_terms: QualifiedTerm[];
  complete: boolean;
  valid: boolean;
}
export interface FormationMemberProfile {
  member_id: number;
  actor: { character_id: string; nature: string; role: string };
  facts: FormationFacts;
  direct_received_ledger: unknown[];
  pending_refs: string[];
  qualified_terms: QualifiedTerm[];
  complete: boolean;
}
export interface SourceOccurrence {
  ability?: Record<string, unknown>;
  occurrence_ref: string;
  source_member_id: number;
  source_actor: { character_id: string };
  effect: Record<string, unknown>;
  terms: {
    contribution_ref: string;
    raw_action: Record<string, unknown>;
    canonical_stat?: string | null;
    related_basis?: string | null;
    projection: Record<string, unknown> | null;
  }[];
  reasons: string[];
  applied_recipients: number[];
  eligible_candidates: number[];
}
export interface FormationContext {
  scope: "TALENTS_ONLY";
  source_registry: SourceOccurrence[];
  package: PackageProfile[];
  applied: FormationMemberProfile[];
  complete: boolean;
}
export interface FormationVisualMember {
  position?: number;
  member_id: number;
  name: string;
  character_id: string;
  asset_id: string | null;
  role: string | null;
  profile: NinjaProfile;
}
export type Differences = NonNullable<ComparisonResponse["differences"]>;
export interface PackageComparison {
  query: PackageQuery;
  scope: "NATURE_BASELINE" | "LOGICAL_PROFILE";
  a: PackageProfile;
  b: PackageProfile;
  differences: Differences;
  control_offense: Differences;
}
export interface CoverageTerms {
  confirmed: string[];
  pending: { contribution_ref: string; restrictions: string[] }[];
}
export interface CoverageGroup {
  profiles: PackageQuery[];
  a: CoverageTerms;
  b: CoverageTerms;
}
export interface FormationDifferences {
  coverage?: {
    allies: CoverageGroup[];
    enemies: CoverageGroup[];
    recipient_names?: Record<string, string>;
  } | null;
  package: PackageComparison[];
  query: PackageComparison | null;
  members: { a: number; b: number; differences: Differences }[];
  roster_added: string[];
  roster_removed: string[];
  package_shared: boolean;
  applied_changed: boolean;
}
