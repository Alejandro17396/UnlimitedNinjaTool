import { invoke } from "@tauri-apps/api/core";
import type { Band } from "./strategicApi";
import type {
  MechanicalLayer,
  MechanicalValue,
  Assessment,
} from "./mechanicalApi";

export type GearKind = "EQUIPMENT" | "ACCESSORY";
export type GearProfile =
  "TANKING" | "DAMAGE" | "ANTI_CONTROL" | "CC_BOOST" | "STATE_APPLICATION";
export type StateDestination = "ANY" | "FRIENDLY" | "ENEMIES" | "BOTH";
export type GearSide = "WEARER" | "FRIENDLY" | "ENEMIES";
export interface GearRequest {
  kind: GearKind;
  profiles: GearProfile[];
  min_band: Band;
  layer: MechanicalLayer | null;
  state_destination?: StateDestination;
  match_count: number | null;
}
export interface GearRequirement {
  profile: GearProfile;
  side: GearSide;
  band: Band;
  present: boolean;
  meets_minimum: boolean;
  layer: MechanicalLayer | null;
  value: number | null;
  normalization: MechanicalValue["normalization"] | null;
  distinct_states: number;
  nonremovable_states: number;
  provisional: boolean;
}
export interface GearCard {
  entity: { kind: GearKind; id: string; name: string };
  stage: string;
  portrait_id: string | null;
  requirements: GearRequirement[];
  met: number;
  total: number;
  required: number;
  wearer: string;
  nature: string;
  atk_def_tie_break?: {
    defense_ratio: number;
    suppression_ratio: number;
    index: number;
  };
}
export interface StateApplication {
  status_id: string | null;
  name: string;
  side: GearSide;
  removal_policy:
    "CLEANSABLE" | "UNCLEANSABLE" | "UNDISPELLABLE" | "SPECIAL" | null;
  trigger: string;
  chance: number | null;
  chance_semantics: string;
  chance_scope: string | null;
  duration_rounds: number | null;
  description: string | null;
  intensity: unknown;
  mechanics: unknown;
  target: unknown;
  source: string;
  locator: string;
  contribution: number | null;
  notes: string[];
  choice_group: string | null;
}
export interface GearResponse {
  model: string;
  catalogue: string;
  kind: GearKind;
  evaluated: number;
  total: number;
  cards: GearCard[];
  unclassified_states: number;
}
export interface GearExplanation {
  model: string;
  catalogue: string;
  card: GearCard;
  values: MechanicalValue[];
  layers: Assessment[];
  control_rate: number;
  hp_survivability: number;
  states: StateApplication[];
  notes: string[];
  numerical_evidence: unknown;
}
export interface GearSession {
  profiles: GearProfile[];
  min_band: Band;
  layer: MechanicalLayer | null;
  destination: StateDestination;
  match_count: number | null;
}
export const emptyGearSession = (): GearSession => ({
  profiles: ["TANKING"],
  min_band: "MODERATE",
  layer: null,
  destination: "ANY",
  match_count: null,
});
export const gearRequirementCount = (session: GearSession) =>
  session.profiles.length +
  Number(
    session.profiles.includes("STATE_APPLICATION") &&
      session.destination === "BOTH",
  );
export function gearRequest(kind: GearKind, session: GearSession): GearRequest {
  return {
    kind,
    profiles: session.profiles,
    min_band: session.min_band,
    layer: session.profiles.some((p) => p === "TANKING" || p === "DAMAGE")
      ? session.layer
      : null,
    match_count: session.match_count,
    ...(session.profiles.includes("STATE_APPLICATION")
      ? { state_destination: session.destination }
      : {}),
  };
}
export const gearApi = {
  discover: (request: GearRequest) =>
    invoke<GearResponse>("discover_complete_sets", { request }),
  explain: (id: string, request: GearRequest) =>
    invoke<GearExplanation>("explain_complete_set", { id, request }),
};
