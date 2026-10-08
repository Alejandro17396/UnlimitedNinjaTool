/** Declarative CC metadata supplied by Rust. No rolls, scoring or battle execution. */
export type CcApplicationMode =
  | { type: "RATE_BASED"; base_points: number }
  | { type: "DIRECT" }
  | { type: "UNKNOWN"; reason: string };
export interface CcEvidence {
  source: string;
  locator: string;
  knowledge: "SOURCE_DOCUMENTED" | "USER_CONFIRMED" | "LEGACY_UNKNOWN";
}
export interface CcAttempt {
  application: CcApplicationMode;
  attempt_scope: "PER_TARGET_PER_STATUS_INDEPENDENT";
  variant: "NORMAL" | "SPECIAL" | "PUBLISHED_UNSPECIFIED";
  stage_origin: string;
  target_context?: {
    selection_timing?: "AFTER_SKILL_DAMAGE" | "UNKNOWN";
    tie_policy?: "UNKNOWN";
    exclude_selected_by?: string;
  };
  choice?: { group_id: string; alternative_id: string };
  source_properties?: { stat_id: string; value: number }[];
  evidence: CcEvidence[];
}
export interface CcChoiceGroup {
  id: string;
  scope: "PER_ACTIVATION";
  relation: "INDEPENDENT";
  alternatives: { id: string; weight: number }[];
  evidence: CcEvidence[];
}
export interface CcCapability {
  entity_id: string;
  unit: {
    unit: string;
    ability?: {
      kind: string;
      skill_id?: string;
      stage?: string;
      group_id?: string;
    };
    [key: string]: unknown;
  };
  trigger: string;
  conditions: { type: string; [key: string]: unknown }[];
  status_id: string;
  control_function: "TURN_LOSS" | "FORCE_NORMAL" | "SELF_ATTACK" | null;
  removal_policy: string | null;
  attempt: CcAttempt;
  choice_group: CcChoiceGroup | null;
  target: {
    side: "SELF" | "ALLY" | "ENEMY";
    selection: "ALL" | "RANDOM" | "HIGHEST" | "LOWEST";
    quantity?: number | null;
    ranking_key?: string | null;
    roles?: string[];
    genders?: string[];
    natures?: string[];
    [key: string]: unknown;
  };
  stage: string;
  effect_id: string;
  action_index: number;
  proc: number | null;
  proc_scope: "PER_ACTIVATION" | "PER_TARGET" | null;
  legacy_chance?: number;
  duration_rounds: number;
}
