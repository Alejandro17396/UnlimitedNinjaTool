import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { t } from "./i18n";
export const assetUrl = (id: string) => convertFileSrc(id, "catalogue-asset");
export type Category = "Ninjas" | "Equipment" | "Accessories";
export interface Summary {
  id: string;
  name: string;
  portrait_id?: string | null;
  role?: string | null;
  combat_type?: string | null;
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
  heading: string;
  name: string;
  original: { text: string; language: string; provenance: string } | null;
  note: string | null;
}
export interface EffectRow {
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
      NEEDS_ATTENTION: t("savedNeedsAttentionError"),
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
/** Engine result kept for Technical; summary rows expose the ledger indices they aggregate. */
export interface EquipmentBuildRaw {
  summary?: { ledger_indices: number[] }[];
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
  evaluate: (loadout: AccessoryLoadout) =>
    invoke<AccessoryBuild>("evaluate_accessory_build", { loadout }),
  /** One independent filter group per scope (a pair family or `FULL_SET`). */
  filter: (query: AccessoryQuery) =>
    invoke<AccessoryFilterResult>("filter_accessory_sets", { query }),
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
