import { invoke } from "@tauri-apps/api/core";
import type {
  Band,
  ImpactActor,
  NinjaRoleFilter,
  StageChoice,
} from "./strategicApi";

export type MechanicalProfile = "TANKING" | "DAMAGE" | "ANTI_CONTROL";
export type RecipientMode = "ANY" | "SELF_ONLY" | "ALLIES" | "SELF_AND_ALLIES";
export type MechanicalLayer =
  "DR_AIR" | "FINAL_DAMAGE" | "ATTACK_DEFENSE" | "ANTI_CONTROL";
export type MechanicalMetric =
  | "DEFENSIVE_DR_AIR"
  | "OFFENSIVE_DR_AIR"
  | "DEFENSIVE_FINAL_DAMAGE"
  | "OFFENSIVE_FINAL_DAMAGE"
  | "ANTI_CONTROL"
  | "DEFENSE_PHYSICAL"
  | "DEFENSE_STRATEGY"
  | "ENEMY_ATTACK"
  | "ATTACK"
  | "ENEMY_DEFENSE_PHYSICAL"
  | "ENEMY_DEFENSE_STRATEGY";
export type AtkDefReference = "CURRENT" | "ADJUSTED_25";
export interface MechanicalRequest {
  profiles: MechanicalProfile[];
  min_band: Band;
  impact: RecipientMode;
  role: NinjaRoleFilter;
  stage: StageChoice;
  layer: MechanicalLayer | null;
  release_period?: ReleasePeriod | null;
  benchmark?: "FULL_CATALOGUE" | "SELECTED_PERIOD";
  atk_def_reference?: AtkDefReference;
  match_count?: number | null;
}
export function mechanicalRequirementCount(q: MechanicalRequest) {
  return q.profiles.length * (q.impact === "SELF_AND_ALLIES" ? 2 : 1);
}
export interface MechanicalFulfillment {
  minimum: Band;
  required: number;
  total: number;
  present: number;
  met: number;
  requirements: {
    side: "SELF_ONLY" | "ALLIES";
    profile: MechanicalProfile;
    layer: MechanicalLayer | null;
    band: Band;
    present: boolean;
    meets_minimum: boolean;
  }[];
}
export interface MechanicalRolePosition {
  side: "SELF_ONLY" | "ALLIES";
  metric: MechanicalMetric;
  role: string;
  value: number;
  rank_first: number;
  rank_last: number;
  total_candidates: number;
}
export interface ReleaseMonth {
  year: number;
  month: number;
}
export interface ReleasePeriod {
  from: ReleaseMonth;
  through: ReleaseMonth;
}
export interface MechanicalScope {
  atk_def_reference: AtkDefReference;
  release_period: ReleasePeriod | null;
  eligible_ninjas: number;
  unknown_dates_excluded: number;
  benchmark: "FULL_CATALOGUE" | "SELECTED_PERIOD";
  reference_ninjas: number;
  reference_period: ReleasePeriod | null;
  reference_build_ms: number;
}
export interface Selector {
  side: string;
  roles: string[];
  natures: string[];
  genders: string[];
  combat_types: string[];
  character_ids: string[];
  character_group_ids: string[];
  is_main_character?: boolean | null;
}
export interface MechanicalValue {
  metric: MechanicalMetric;
  general_floor: number;
  matchup_max: number;
  band: Band;
  state: string;
  normalization: {
    value: number;
    population_median: number;
    raw_percentile: number;
    ratio_to_median?: number;
    shrunk_percentile?: number;
    template?: { baseline: number };
    outcome: string;
  } | null;
}
export interface Assessment {
  profile: MechanicalProfile;
  band: Band;
  primary_layer: MechanicalLayer;
  breadth: string;
  layers: {
    layer: MechanicalLayer;
    band: Band;
    components: MechanicalMetric[];
    independent_strong_components: number;
    primary_component?: MechanicalMetric | null;
  }[];
}
export interface MechanicalWitness {
  side: "SELF_ONLY" | "ALLIES";
  recipient: ImpactActor;
  recipient_name: string;
  equivalent_recipients: ImpactActor[];
  natures: string[];
  values: MechanicalValue[];
  profiles: Assessment[];
  hp_survivability: number;
  requirements: Selector[];
  robustness: { association: string; atom: Atom }[];
}
export interface Atom {
  value?: number;
  signal: { stat_id?: string; operation?: string };
  recipients: { selector: Selector };
  availability: { level: string; trigger: string; blocker?: string };
  provenance: { effect_id: string; action_index: number; source_text?: string };
}
interface Nominal {
  value: number;
  parts: {
    signed_shift: number;
    component: string;
    atom: Atom;
    restrictions: unknown[];
  }[];
}
export interface ContextImpact {
  robustness: MechanicalWitness["robustness"];
  context: { recipient: ImpactActor; opponent: ImpactActor };
  mitigation: { dr_air: Nominal; final_damage: Nominal };
  amplification: { dr_air: Nominal; final_damage: Nominal };
  anti_control: Nominal;
  survivability: { hp: Nominal };
  attack_defense: { components: { component: string; atom: Atom }[] };
  excluded: { reason: string; atom: Atom }[];
}
export interface Envelope {
  universe: {
    dimensions: string[];
    logical_contexts: number;
    equivalence_classes: number;
    note: string;
  };
  recipient: ImpactActor;
  values: {
    metric: string;
    general_floor: number;
    matchup_max: number;
    floor_scenarios: number[];
    maximum_scenarios: number[];
    positive_classes: number;
  }[];
  scenarios: {
    selectors_matched: Selector[];
    members: number;
    impact: ContextImpact;
  }[];
}
export interface MechanicalCard {
  entity: { id: string; name: string };
  role: string;
  stage: string;
  portrait_id: string | null;
  release_year?: number | null;
  release_month?: number | null;
  witnesses: MechanicalWitness[];
  coherent_alternatives: number;
  fulfillment: MechanicalFulfillment;
  role_positions: MechanicalRolePosition[];
}
export interface MechanicalResponse {
  scope: MechanicalScope;
  release_years: number[];
  model_version: string;
  catalogue: string;
  cards: MechanicalCard[];
  total: number;
  evaluated: number;
  omitted_current: string[];
  opponent_policy: string;
  reference_stage: string;
  counted_contribution: string;
  order_note: string;
  index_build_ms: number;
  query_ms: number;
}
export interface MechanicalExplanation {
  fulfillment: MechanicalFulfillment;
  role_positions: MechanicalRolePosition[];
  scope: MechanicalScope;
  not_evaluated: unknown[];
  model_version: string;
  entity: { id: string; name: string };
  stage: string;
  witnesses: MechanicalWitness[];
  envelopes: Envelope[];
  witness_indices: number[];
  matching_witness_indices: number[];
  populations: unknown[];
  elapsed_ms: number;
  projection_ms: number;
  ally_resolution_ms: number;
  real_recipient_contexts_examined: number;
  contexts_projected: number;
  scope_note: string;
}
export const mechanicalApi = {
  discover: (request: MechanicalRequest) =>
    invoke<MechanicalResponse>("discover_mechanical_impact", { request }),
  explain: (id: string, stage: string, request: MechanicalRequest) =>
    invoke<MechanicalExplanationWire>("explain_mechanical_impact", {
      id,
      stage,
      request,
    }).then(decodeMechanicalExplanation),
};

export type MechanicalExplanationWire = Omit<
  MechanicalExplanation,
  "witnesses" | "envelopes"
> & { atoms: Atom[]; witnesses: unknown[]; envelopes: unknown[] };
export function decodeMechanicalExplanation(
  wire: MechanicalExplanationWire,
): MechanicalExplanation {
  function restore(node: unknown): unknown {
    if (Array.isArray(node)) return node.map(restore);
    if (node && typeof node === "object")
      return Object.fromEntries(
        Object.entries(node).map(([key, value]) => [
          key,
          key === "atom" && typeof value === "number"
            ? wire.atoms[value]
            : restore(value),
        ]),
      );
    return node;
  }
  const { atoms: _atoms, ...evidence } = wire;
  return restore(evidence) as MechanicalExplanation;
}
