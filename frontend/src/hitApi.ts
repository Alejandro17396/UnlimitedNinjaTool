import { invoke } from "@tauri-apps/api/core";
import type { ManualFormation } from "./api";

export type Basis = "PRIMARY_ATTACK" | "PHYSICAL_ATTACK" | "STRATEGY_ATTACK";
export interface HitBonus {
  source: string;
  stat: string;
  points: number | null;
}
export interface HitResult {
  critical?: {
    crit_rate: number | null;
    counter_rate: number | null;
    chance: number | null;
    multiplier: number | null;
    before_shield: number | null;
    damage: number | null;
    damage_cases: [number, number] | null;
    before_shield_cases: [number, number] | null;
  };
  before_shield_cases?: [number, number] | null;
  before_shield?: number | null;
  shields?: {
    sources: string[];
    stat: string;
    defense: number | null;
    percent: number | null;
    resistance: number | null;
    amount: number | null;
  }[];
  damage_cases?: [number, number] | null;
  id: number;
  attack: number | null;
  defense: number | null;
  ignore_defense: number | null;
  ignore_resistance: number | null;
  applied_ignore: number | null;
  dr: number | null;
  air: number | null;
  fury: number | null;
  final_factor: number | null;
  damage: number | null;
  hp_before: number | null;
  hp_after: number | null;
  missing: string[];
}
export interface HitComponent {
  kind?: "direct" | "pierce" | "burn";
  source?: string;
  basis: Basis;
  coefficient: number;
  selection: string;
  quantity: number | null;
  ranking: string | null;
  targets: HitResult[];
}
export interface HitReport {
  periodic?: { source: string; coefficient: number; target: HitResult }[];
  incoming_burn?: {
    source: string;
    coefficient: number;
    target: HitResult;
  } | null;
  battle?: {
    aid: { target_share: number; helper_share: number };
    members: {
      key: string;
      hp: number | null;
      current_hp: number | null;
      stats: Record<string, number | null>;
    }[];
    auras: {
      key: string;
      source: string;
      points: number;
      candidates: string[];
      automatic: string | null;
      recipient: string | null;
    }[];
  } | null;
  skills: { name: string; description: string; components: HitComponent[] }[];
  attacker_bonuses: HitBonus[];
  defenders: {
    id: number;
    name: string;
    pvp_hp: number | null;
    bonuses: HitBonus[];
  }[];
}
export type Trial = { basis: Basis; coefficient: number };
export function previewHit(input: {
  formation: ManualFormation;
  opponent: ManualFormation;
  attacker: number;
  rival: boolean;
  trial?: Trial;
  hp: Record<number, number>;
  battle?: BattleOptions;
}) {
  return invoke<HitReport>("pvp_hit", input);
}
export interface BattleOptions {
  fury_changes?: Record<string, number>;
  solo?: boolean;
  main_attack_basis?: [Basis | null, Basis | null];
  burn_from?: string;
  periodic?: {
    caster: string;
    label: string;
    coefficient: number;
    basis: Basis;
  }[];
  super_dodge?: string[];
  position_interchange?: string[];
  allow_negative_defense?: boolean;
  effects?: Record<string, { source: string; stat: string; points: number; can_exceed_cap?: boolean }[]>;
  levels: [Record<string, number>, Record<string, number>];
  current_hp: Record<string, number>;
  recipients: Record<string, string>;
}
