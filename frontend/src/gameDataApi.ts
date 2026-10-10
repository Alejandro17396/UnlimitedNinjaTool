import { invoke } from "@tauri-apps/api/core";
import type { Detail } from "./api";

/** Game Data Manager: the Audit, Drafts (validated and previewed in memory) and, since the third
 * milestone, the runtime writes: Apply, Archive/Unarchive, Delete (custom content), Restore
 * original, Restore backup, and image staging. Every write answers with the new revision (the
 * App refreshes its cached lists from it) or with a refusal; a refused write changed nothing. */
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
  /** The entries the finding is about, untouched, with their JSON pointer (e.g. each pending
   * editorial note with all its fields). */
  records?: RecordedEntry[];
}
export interface RecordedEntry {
  path: string;
  value: unknown;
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
export type DraftOrigin =
  "MANUAL" | "IMPORT_JSON" | "IMPORT_ENVELOPE" | "RESTORE_ORIGINAL";
export type AssetRole =
  "PORTRAIT" | "STATS_CARD" | "SKILL_PREVIEW" | "ITEM_IMAGE";
export interface AssetDefinition {
  id: string;
  relative_path: string;
  media_type: string;
}
/** Where an image change's file comes from: a file staged in this session, or an asset the
 * catalogue / its original package already declares (Restore original). */
export type MediaSource =
  | {
      kind: "STAGED";
      sha256: string;
      media_type: string;
      extension: string;
      size: number;
      file_name?: string | null;
    }
  | { kind: "REGISTERED"; asset: AssetDefinition };
/** The image of `role` for `entity_id` becomes `source` (replacing any), or is removed (null). */
export interface DraftMediaChange {
  entity_id: string;
  role: AssetRole;
  source: MediaSource | null;
}
/** A change to the catalogue that is not applied yet. `document` (the complete JSON text of the
 * definition) is its only source of truth: the form edits paths inside it. */
export interface Draft {
  kind: DraftKind;
  mode: DraftMode;
  /** EDIT: the definition replaced. DUPLICATE: the definition copied. */
  target_id: string | null;
  /** The catalogue revision the Draft was made on: the optimistic lock of Apply. */
  base_revision: number;
  document: string;
  origin: DraftOrigin;
  origin_label?: string | null;
  import_issues?: Finding[];
  /** Image changes, applied with the document (never before). */
  media?: DraftMediaChange[];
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
  /** `<sha256>.<ext>` when the image was chosen in this Draft (not an asset yet). */
  staged_file?: string | null;
}
export interface MediaChangeSummary {
  entity_id: string;
  role: string;
  change: "ADDED" | "REMOVED" | "CHANGED";
  before: string | null;
  after: string | null;
  staged: boolean;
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
    /** Image links that would change. */
    media?: MediaChangeSummary[];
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
/** One stored definition with its provenance and local state (archived ones included). */
export interface GameDataEntry {
  id: string;
  kind: DraftKind;
  name: string;
  /** PACKAGE, SEED or LOCAL (custom: created in the application or imported). */
  origin: "PACKAGE" | "SEED" | "LOCAL";
  locally_modified: boolean;
  media_modified: boolean;
  archived: boolean;
  archived_at: string | null;
  modified_at: string | null;
  restorable: boolean;
  deletable: boolean;
  portrait_id: string | null;
}
export type Operation =
  | "CREATE"
  | "EDIT"
  | "DUPLICATE"
  | "RESTORE_ORIGINAL"
  | "ARCHIVE"
  | "UNARCHIVE"
  | "DELETE"
  | "RESTORE_BACKUP"
  | "IMPORT_PACKAGE";
export interface WriteOutcome {
  operation: Operation;
  content_id: string | null;
  content_name: string | null;
  previous_revision: number;
  revision: number;
  identity: string;
  /** The backup taken before the write (file name). */
  backup: string;
  installed_images: number;
  warnings: number;
}
export interface WriteRefusal {
  code: string;
  message: string;
  issues: Finding[];
}
/** A write happened (`outcome`) or was refused (`refusal`): then nothing changed. */
export interface WriteResponse {
  outcome: WriteOutcome | null;
  refusal: WriteRefusal | null;
}
export interface BackupInfo {
  file_name: string;
  reason: string;
  revision: number | null;
  created_at: string;
  size: number;
  operation: string | null;
  content_id: string | null;
  content_name: string | null;
  pack_id: string | null;
  pack_version: string | null;
  /** In the data folder (package installs, repairs, older versions): never pruned. */
  legacy: boolean;
}
export interface DeleteImpact {
  impact: DraftImpact;
  deletable: boolean;
  refusal: WriteRefusal | null;
}
/** An image chosen in the native picker and staged (checked by signature, hashed). */
export interface StagedImage {
  sha256: string;
  media_type: string;
  extension: string;
  size: number;
  file_name: string | null;
  staged_file: string;
}
export interface RevisionInfo {
  revision: number;
  identity: string;
}
export const stagedSource = (image: StagedImage): MediaSource => ({
  kind: "STAGED",
  sha256: image.sha256,
  media_type: image.media_type,
  extension: image.extension,
  size: image.size,
  file_name: image.file_name,
});
/** The staged files a Draft names (to discard them when it is closed). */
export const stagedFilesOf = (draft: Draft): string[] =>
  (draft.media ?? []).flatMap((change) =>
    change.source?.kind === "STAGED"
      ? [`${change.source.sha256}.${change.source.extension}`]
      : [],
  );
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
  // Runtime writes and their supports (third milestone).
  entries: (kind?: DraftKind) =>
    invoke<GameDataEntry[]>("list_game_data_entries", { kind: kind ?? null }),
  revision: () => invoke<RevisionInfo>("get_catalogue_revision"),
  restoreOriginalDraft: (id: string) =>
    invoke<Draft>("restore_original_game_data_draft", { id }),
  applyDraft: (draft: Draft, confirmWarnings: boolean) =>
    invoke<WriteResponse>("apply_game_data_draft", {
      draft,
      confirmWarnings,
    }),
  archive: (id: string, archived: boolean, expectedRevision: number) =>
    invoke<WriteResponse>("archive_game_data_entry", {
      id,
      archived,
      expectedRevision,
    }),
  deleteImpact: (id: string) =>
    invoke<DeleteImpact>("game_data_delete_impact", { id }),
  deleteEntry: (id: string, expectedRevision: number) =>
    invoke<WriteResponse>("delete_game_data_entry", { id, expectedRevision }),
  backups: () => invoke<BackupInfo[]>("list_catalogue_backups"),
  restoreBackup: (fileName: string, expectedRevision: number) =>
    invoke<WriteResponse>("restore_catalogue_backup", {
      fileName,
      expectedRevision,
    }),
  /** Native file picker -> staged image; null when the user cancels. */
  pickImage: () => invoke<StagedImage | null>("pick_game_data_image"),
  discardStaged: (files: string[]) =>
    files.length === 0
      ? Promise.resolve()
      : invoke<void>("discard_staged_images", { files }),
};
