import { invoke } from "@tauri-apps/api/core";
import type { CcCapability } from "./ccTypes";
import type { ControlQuery, ControlReport } from "./controlTypes";

/**
 * Guided Discovery (Strategic Profiles). Rust's Strategic Signals Engine decides everything:
 * bands, thresholds, percentiles, AND matching, ordering, shapes, hybrids, counters, coverage and
 * carrier totals. These are only the shapes it sends and the calls that ask for them; nothing here
 * scores, compares or adds values.
 */
export type StrategicProfile =
  "TANKING" | "DAMAGE" | "CONTROL" | "ANTI_CONTROL";
export type Band =
  "NONE" | "MINOR" | "MODERATE" | "HIGH" | "VERY_HIGH" | "EXCEPTIONAL";
/** Engine availability tiers. UI names: Guaranteed / Formation-aware / Potential. */
export type Tier = "GUARANTEED" | "BASE" | "POTENTIAL";
export type Lens = "CARRIER" | "ENABLER" | "SUPPRESSOR";
/** Which stage an entity is evaluated at (against the populations at MAX). */
export type StageChoice = "BASE" | "CURRENT" | "MAX";
export type EntityKind = "NINJA" | "EQUIPMENT" | "ACCESSORY";
export type NinjaRoleFilter = "ALL" | "VANGUARD" | "ASSAULTER" | "SUPPORTER";
export type ShapeKind = "SPECIALIST" | "DUAL" | "GENERALIST" | "PEAK";
export type AvailabilityLevel =
  "STATIC" | "FORMATION" | "CONDITIONAL" | "EVENT" | "TEXT_ONLY";
export type ScopeClass =
  | "SELF"
  | "TEAM"
  | "TEAM_EXCEPT_SELF"
  | "TEAM_QUALIFIED"
  | "ALLY_SELECTED"
  | "ENEMY_TEAM"
  | "ENEMY_QUALIFIED"
  | "ENEMY_SELECTED";

export interface DiscoveryOptions {
  profiles: StrategicProfile[];
  min_bands: Band[];
  default_min_band: Band;
  hybrid_min_band: Band;
  tiers: Tier[];
  default_tier: Tier;
  lenses: Lens[];
  stages: StageChoice[];
  default_stage: StageChoice;
  kinds: EntityKind[];
}
export interface DiscoveryRequest {
  control?: ControlQuery;
  profiles: StrategicProfile[];
  min_band: Band;
  tier: Tier;
  lens: Lens | null;
  stage: StageChoice;
  kind: EntityKind;
  role?: NinjaRoleFilter;
}
export interface EntityRef {
  kind: EntityKind;
  id: string;
  name: string;
}
export interface ProfileBand {
  profile: StrategicProfile;
  band: Band;
}
export interface CardProfile {
  profile: StrategicProfile;
  band: Band;
  shape?: ShapeKind;
  peak_axis?: string;
  breadth_lift: boolean;
  peak_availability?: AvailabilityLevel;
  selected: boolean;
}
export interface Hybrid {
  profiles: StrategicProfile[];
  label: string;
}
export interface CardHighlight {
  kind: "RARE_CAPABILITY" | "COUNTER";
  profile: StrategicProfile;
  label: string;
  value: number;
  band: Band;
}
export interface DiscoveryCard {
  control?: ControlReport;
  entity: EntityRef;
  portrait_id?: string;
  subtitle?: string;
  stage: string;
  stage_source: "MAX" | "BASE" | "SAVED_BUILD";
  selected: ProfileBand[];
  bottleneck: Band;
  profiles: CardProfile[];
  hybrid?: Hybrid;
  highlights: CardHighlight[];
  not_evaluated: number;
}
export interface EntityName {
  id: string;
  name: string;
}
export interface StagedName extends EntityName {
  stages: string[];
}
export interface CurrentReport {
  kind_supported: boolean;
  resolved: number;
  missing: EntityName[];
  ambiguous: StagedName[];
  unavailable: StagedName[];
}
export interface DiscoveryResponse {
  control_dealers?: { id: string; name: string }[];
  catalogue: string;
  kind: EntityKind;
  stage: StageChoice;
  min_band: Band;
  counts: { kind: EntityKind; matches: number }[];
  evaluated: number;
  results: DiscoveryCard[];
  current?: CurrentReport;
}

export interface Template {
  kind: "MODE" | "MEDIAN";
  baseline: number;
  share: number;
}
export interface NormalizationView {
  outcome: "SCORED" | "AT_OR_BELOW_TEMPLATE" | "RARE_CAPABILITY";
  n: number;
  universe: number;
  median: number;
  raw_percentile: number;
  shrunk_percentile?: number;
  ratio_to_median?: number;
  band_by_percentile?: Band;
  band_by_ratio?: Band;
  outlier: boolean;
  template?: Template;
}
export interface AtomPart {
  value?: number;
  unit: string;
  source?: string;
}
export interface ContributionView {
  axis: string;
  axis_label: string;
  signal: string;
  value: number;
  band: Band;
  recipients: string;
  scope: ScopeClass;
  availability: AvailabilityLevel;
  availability_note?: string;
  unit: string;
  population: string;
  normalization: NormalizationView;
  parts: AtomPart[];
  alternatives: number;
}
export interface AtomView {
  cc?: CcCapability;
  axis: string;
  axis_label: string;
  signal: string;
  value?: number;
  recipients: string;
  availability: AvailabilityLevel;
  availability_note?: string;
  unit: string;
  source?: string;
  reason?: string;
}
export interface AxisView {
  axis: string;
  label: string;
  band: Band;
  contributions: ContributionView[];
}
export interface CoverageView {
  against: string;
  rule: string;
  entries: {
    population: string;
    n: number;
    neutralized: number;
    fraction: number;
    max_source: number;
  }[];
}
export interface CounterView {
  contribution: ContributionView;
  coverage?: CoverageView;
}
export interface ChannelView {
  channel: "DIRECT" | "DOT" | "PIERCE";
  band: Band;
  axes: string[];
  unverified: string[];
}
export interface ProfileView {
  profile: StrategicProfile;
  band: Band;
  peak_band: Band;
  peak_axis?: string;
  breadth_lift: boolean;
  shape?: { kind: ShapeKind; axes: string[] };
  axes: AxisView[];
  rare_capabilities: ContributionView[];
  counters: CounterView[];
  categorical_counters: AtomView[];
  capabilities: AtomView[];
  penalties: AtomView[];
  unscored: AtomView[];
  channels: ChannelView[];
}
export interface CarrierPartView {
  value: number;
  recipients: string;
  scope: ScopeClass;
  availability: AvailabilityLevel;
  reach: "ALWAYS" | "NATURES" | "NO" | "DEPENDS_ON_WEARER";
  natures: string[];
  band?: Band;
  unit: string;
  source?: string;
}
export interface CarrierTotalView {
  stat: string;
  axis_label: string;
  family: string;
  guaranteed: number;
  best: number;
  best_natures: string[];
  parts: CarrierPartView[];
}
export interface CarrierView {
  context: string;
  totals: CarrierTotalView[];
  not_added: {
    reason: "NOT_SIMULTANEOUS" | "DEPENDS_ON_WEARER" | "NOT_ADDITIVE";
    atom: AtomView;
  }[];
}
export interface NotEvaluatedView {
  reason:
    | "UNCOVERED_SOURCE_TEXT"
    | "COVERAGE_UNVERIFIED"
    | "SKILL_TEXT_ONLY"
    | "EDITORIAL_NOTE"
    | "PENDING_SKILL_AWAKENING";
  location: string;
  text: string;
}
export interface Explanation {
  control?: ControlReport;
  catalogue: string;
  entity: EntityRef;
  portrait_id?: string;
  subtitle?: string;
  stage: string;
  available_stages: string[];
  tier: Tier;
  lens?: Lens;
  hybrid?: Hybrid;
  profiles: ProfileView[];
  carrier: CarrierView;
  tempo: ContributionView[];
  not_evaluated: NotEvaluatedView[];
  outside_request: number;
  mechanical_impact?: MechanicalImpactEvidence;
}
export interface ExplainRequest {
  id: string;
  stage: string | null;
  tier: Tier;
  lens: Lens | null;
  reference_stage?: StageChoice;
}

export type ImpactMetric =
  | "DR_AIR_DEFENSIVE"
  | "DR_AIR_OFFENSIVE"
  | "FINAL_DAMAGE_DEFENSIVE"
  | "FINAL_DAMAGE_OFFENSIVE"
  | "ANTI_CONTROL"
  | "HP_SURVIVABILITY";
export interface ImpactActor {
  actor_id: string;
  character_id: string;
  team: string;
  role: string;
  nature: string;
  gender?: string | null;
  combat_type?: string | null;
  character_group_ids: string[];
  is_main_character: boolean;
  active: boolean;
  alive: boolean;
}
export interface EvidenceValue {
  metric: ImpactMetric;
  value: number;
  basis: string;
  channel: string | null;
  state: EvidenceState;
  reason: string;
  parts: {
    atom: number;
    component: string;
    signed_shift: number;
    restrictions: Record<string, unknown>[];
  }[];
}
export interface EvidenceWitness {
  context: { recipient: ImpactActor; opponent: ImpactActor | null };
  equivalent_recipients: ImpactActor[];
  requirements: { atom: number; description: string }[];
  metrics: EvidenceValue[];
  attack_defense: { component: string; atom: number }[];
  robustness: {
    association: string;
    atom: number;
    coverage: { against: string; rule: string; entries: unknown[] } | null;
  }[];
  excluded: { atom: number; reason: string }[];
}
export interface EvidenceMaximum {
  metric: ImpactMetric;
  value: number;
  witness_indices: number[];
  natures: string[];
  nature_independent_value: number | null;
  within_role: {
    value: number;
    role: string;
    rank_first: number;
    rank_last: number;
    total_candidates: number;
  } | null;
  rank_omission_reason: string | null;
}
export interface RecipientEvidence {
  mode: EvidenceRecipientMode;
  state: EvidenceState;
  reason: string;
  witnesses: EvidenceWitness[];
  maxima: EvidenceMaximum[];
}
export type EvidenceRecipientMode = "SELF_ONLY" | "ALLIES" | "SELF_AND_ALLY";
export type EvidenceState =
  "NOMINAL" | "ZERO_COUNTED" | "NO_COMPATIBLE_RECIPIENT";
export interface MechanicalImpactEvidence {
  model_version: string;
  catalogue: string;
  source: EntityRef;
  stage: string;
  catalogue_names: Record<string, string>;
  nature_policy: { mode: "BEST_COMPATIBLE" };
  opponent_policy: "UNSPECIFIED";
  opponent_policy_provisional: boolean;
  contribution_tier: Tier;
  counted_contribution: string;
  scope_note: string;
  atoms: {
    atom: {
      provenance: {
        effect_id: string;
        action_index: number;
        source_text?: string;
      };
      recipients: unknown;
      availability: unknown;
      signal: unknown;
    };
    display: AtomView;
  }[];
  self_evidence: RecipientEvidence;
  ally_evidence: RecipientEvidence;
  pairs: {
    mode: "SELF_AND_ALLY";
    metric: ImpactMetric;
    self_witness: number;
    ally_witness: number;
    reason: string;
  }[];
  opponent_scenarios: {
    requirements: string[];
    opponent: ImpactActor;
    equivalent_opponents: ImpactActor[];
    self_evidence: RecipientEvidence;
  }[];
  not_evaluated: NotEvaluatedView[];
  diagnostics: {
    elapsed_ms: number;
    ally_resolution_ms: number;
    catalogue_recipients: number;
    compatible_recipients: number;
    recipient_contexts_examined: number;
    recipient_contexts_projected: number;
    ally_context_groups: number;
    opponent_contexts_examined: number;
    opponent_scenario_groups: number;
  };
}

export const strategicApi = {
  options: () => invoke<DiscoveryOptions>("get_strategic_discovery_options"),
  discover: (request: DiscoveryRequest) =>
    invoke<DiscoveryResponse>("discover_strategic_profiles", { request }),
  explain: (request: ExplainRequest) =>
    invoke<Explanation>("explain_strategic_profile", { request }),
};
