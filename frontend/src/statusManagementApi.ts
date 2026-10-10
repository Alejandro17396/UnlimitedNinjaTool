import { invoke } from "@tauri-apps/api/core";
import type {
  AssetDefinition,
  MediaSource,
  WriteRefusal,
  WriteResponse,
} from "./gameDataApi";

export type RemovalPolicy =
  "CLEANSABLE" | "UNCLEANSABLE" | "UNDISPELLABLE" | "SPECIAL";
export interface StatusEntry {
  id: string;
  name: string;
  description: string;
  category: string;
  aliases: string[];
  default_magnitude: number | null;
  removal_policy: RemovalPolicy | null;
  icon: AssetDefinition | null;
  custom: boolean;
  edited?: boolean;
  builtin_icon?: string | null;
}
export interface StatusDraft {
  base_revision: number;
  target_id: string | null;
  id: string;
  name: string;
  description: string;
  category: string;
  aliases: string[];
  default_magnitude: number | null;
  removal_policy: RemovalPolicy | null;
  icon: MediaSource | null;
  builtin_icon?: string | null;
}
export const statusManagementApi = {
  list: () => invoke<StatusEntry[]>("list_game_data_statuses"),
  validate: (draft: StatusDraft) =>
    invoke<WriteRefusal | null>("validate_game_data_status", { draft }),
  save: (draft: StatusDraft) =>
    invoke<WriteResponse>("save_game_data_status", { draft }),
  references: (id: string) =>
    invoke<{ id: string; name: string }[]>("game_data_status_references", {
      id,
    }),
  delete: (id: string, expectedRevision: number) =>
    invoke<WriteResponse>("delete_game_data_status", { id, expectedRevision }),
};
