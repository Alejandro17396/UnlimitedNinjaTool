import { invoke } from "@tauri-apps/api/core";
import type { Detail } from "./api";

/** Game Data Manager: the Audit (first milestone) and Drafts (second milestone). Every command
 * here READS: a Draft lives in this frontend's memory and is sent to Rust to be validated and
 * previewed; nothing applies it to the catalogue (there is no Apply yet). */
export type Severity = "ERROR" | "WARNING" | "INFO";
export type IssueScope =
  "CATALOGUE" | "NINJA" | "EQUIPMENT" | "ACCESSORY" | "ASSET" | "USER_DATA";
/** `ValidationIssue`: the one shape every catalogue check reports in. */
export interface Finding {
  severity: Severity;
  code: string;
  scope: IssueScope;
  entity_id: string | null;
  entity_name: string | null;
  /** The Library entry that holds the entity (a piece's set), when there is one. */
  content_id: string | null;
  /** JSON pointer inside the definition, or a media path. */
  path: string | null;
  message: string;
  /** Content quoted from the data (e.g. each pending editorial note), one entry each. */
  details?: string[];
}
export interface AuditReport {
  catalogue: {
    pack_id: string;
    pack_version: string;
    revision: number;
    identity: string;
    valid: boolean;
    ninjas: number;
    equipment_sets: number;
    accessory_sets: number;
    assets: number;
    asset_links: number;
  };
  summary: { errors: number; warnings: number; info: number };
  findings: Finding[];
}

/** `ContentKind`: also the document's `kind`. */
export type DraftKind =
  "ninja_definition" | "equipment_set_definition" | "accessory_set_definition";
export type DraftMode = "CREATE" | "EDIT" | "DUPLICATE";
export type DraftOrigin = "MANUAL" | "IMPORT_JSON" | "IMPORT_ENVELOPE";
/** A change to the catalogue that is not applied. `document` (the complete JSON text of the
 * definition) is its only source of truth: the form edits paths inside it. */
export interface Draft {
  kind: DraftKind;
  mode: DraftMode;
  /** EDIT: the definition replaced. DUPLICATE: the definition copied. */
  target_id: string | null;
  /** The catalogue revision the Draft was made on (optimistic lock of a future Apply). */
  base_revision: number;
  document: string;
  origin: DraftOrigin;
  origin_label?: string | null;
  import_issues?: Finding[];
}
export type DraftStatus =
  "READY" | "HAS_WARNINGS" | "NO_CHANGES" | "INVALID" | "STALE_REVISION";
export interface DiffEntry {
  path: string;
  change: "ADDED" | "REMOVED" | "CHANGED";
  before: unknown;
  after: unknown;
}
export interface DraftMedia {
  entity_id: string;
  role: string;
  asset_id: string | null;
  relative_path: string | null;
  media_type: string | null;
  state: "PRESENT" | "FILE_MISSING" | "NOT_LINKED";
}
export interface ImpactRecord {
  id: string;
  name: string;
}
export interface DraftImpact {
  ids: string[];
  user_data_checked: boolean;
  user_data_message: string | null;
  collections: ImpactRecord[];
  saved_ninja_builds: ImpactRecord[];
  saved_equipment_loadouts: ImpactRecord[];
  saved_accessory_loadouts: ImpactRecord[];
  formations: ImpactRecord[];
  definitions: ImpactRecord[];
}
export interface DraftEvaluation {
  status: DraftStatus;
  base_revision: number;
  current_revision: number;
  stale: boolean;
  catalogue_identity: string;
  content_id: string | null;
  name: string | null;
  summary: { errors: number; warnings: number; info: number };
  issues: Finding[];
  change: {
    mode: DraftMode;
    target_id: string | null;
    no_changes: boolean;
    identical_text: boolean;
    canonical: boolean;
    entries: DiffEntry[];
    before: unknown;
    after: unknown;
    /** Exactly the text an Apply would store. */
    stored_document: string;
  };
  /** The Library view of the Draft, rendered over the catalogue with the Draft in it. */
  preview: Detail | null;
  media: DraftMedia[];
  impact: DraftImpact;
}
export interface Choice {
  id: string;
  label: string;
}
export interface DraftVocabulary {
  stats: Choice[];
  statuses: Choice[];
  immunity_mechanics: Choice[];
  operations: string[];
  stacking_rules: string[];
  cap_policies: string[];
  calculation_supports: string[];
  triggers: string[];
  resolution_timings: string[];
  sides: string[];
  selections: string[];
  roles: string[];
  combat_types: string[];
  genders: string[];
  natures: string[];
  equipment_slots: string[];
  weapon_kinds: string[];
  accessory_slots: string[];
  attribute_families: string[];
  accessory_pairs: [string, [string, string]][];
  character_groups: string[];
}
export interface ImportOutcome {
  draft: Draft | null;
  issues: Finding[];
}
export const gameDataApi = {
  audit: () => invoke<AuditReport>("audit_catalogue"),
  newDraft: (kind: DraftKind) => invoke<Draft>("new_game_data_draft", { kind }),
  editDraft: (id: string) => invoke<Draft>("edit_game_data_draft", { id }),
  duplicateDraft: (id: string) =>
    invoke<Draft>("duplicate_game_data_draft", { id }),
  importDraft: (text: string, label: string | null, asEdit = false) =>
    invoke<ImportOutcome>("import_game_data_draft", {
      text,
      label,
      asEdit,
    }),
  rebaseDraft: (draft: Draft) =>
    invoke<Draft>("rebase_game_data_draft", { draft }),
  evaluateDraft: (draft: Draft) =>
    invoke<DraftEvaluation>("evaluate_game_data_draft", { draft }),
  vocabulary: () => invoke<DraftVocabulary>("get_game_data_vocabulary"),
};
