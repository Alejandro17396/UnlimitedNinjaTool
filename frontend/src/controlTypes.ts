import type { CcAttempt, CcChoiceGroup, CcCapability } from "./ccTypes";

export type ControlFunctionFilter = "ALL" | "DEALER" | "SUPPORT" | "BOTH";
export type ControlOrder =
  "NAME" | "PERSISTENT_GLOBAL" | "COVERAGE" | "OPENING_ROLE";
export interface ControlQuery {
  search?: string;
  function: ControlFunctionFilter;
  order: ControlOrder;
  dealer_id?: string | null;
  nature?: string | null;
  state_function?: "TURN_LOSS" | "FORCE_NORMAL" | "SELF_ATTACK" | null;
  application?: "RATE_BASED" | "DIRECT" | null;
  persistent_only?: boolean;
  global_only?: boolean;
}
export interface ControlAtom {
  unit: CcCapability["unit"];
  stage: string;
  value?: number;
  signal: {
    type: string;
    stat_id?: string;
    operation?: string;
    mechanic_id?: string;
    [key: string]: unknown;
  };
  recipients: {
    selector: CcCapability["target"];
    carrier: { reach: string; natures?: string[] };
  };
  availability: {
    level: string;
    trigger: string;
    chance?: number;
    chance_scope?: string;
    conditions?: { type: string; [key: string]: unknown }[];
    lifetime: { type: string; duration_rounds?: number };
    resolution_timing: string;
    blocker?: string;
  };
  provenance: { effect_id: string; action_index: number; source_text?: string };
  unscored_reason?: string;
}
export interface ControlApplication {
  ability_name?: string | null;
  status_id: string;
  status_name: string;
  function: CcCapability["control_function"];
  removal_policy: string | null;
  attempt: CcAttempt;
  choice_group: CcChoiceGroup | null;
  target: CcCapability["target"];
  duration_rounds: number;
  atom: ControlAtom;
  mechanics: { type: string; [key: string]: unknown }[];
}
export interface ControlContribution {
  atom: ControlAtom;
  compatibility:
    "POTENTIAL" | "APPLICABLE" | "CONDITIONAL" | "INCOMPATIBLE" | "DIRECT_ONLY";
  opening: boolean;
}
export interface ControlReport {
  dealer: boolean;
  support: boolean;
  applications: ControlApplication[];
  units: {
    ability_name?: string | null;
    unit: string;
    attempts_without_proc: number;
    possible_attempts: number;
    global_attempts: number;
    persistent_global_attempts: number;
    choice_groups: number;
  }[];
  contributions: ControlContribution[];
  opening_modifiers: ControlContribution[];
  paired_opening_modifiers?: ControlContribution[];
  role: string | null;
  supporter_speed_advantage: boolean;
  agility: { value: number; growth: number } | null;
  paired_dealer: { id: string; name: string } | null;
  nature: string | null;
  protections: ControlAtom[];
  counters: Record<
    string,
    {
      entity: { id: string; name: string; kind: string };
      stage: string;
      kind: string;
      atom: ControlAtom;
    }[]
  >;
}
