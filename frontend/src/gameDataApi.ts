import { invoke } from "@tauri-apps/api/core";

/** Game Data Manager (first milestone): read-only. The only command is the Audit. */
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
export const gameDataApi = {
  audit: () => invoke<AuditReport>("audit_catalogue"),
};
