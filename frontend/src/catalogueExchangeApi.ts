import { invoke } from "@tauri-apps/api/core";
import { locale } from "./i18n";
import type { WriteOutcome } from "./gameDataApi";

export interface PackageChange {
  id: string;
  name: string;
  area: string;
}
export interface PackagePreview {
  token: string;
  file_name: string;
  base_revision: number;
  added: PackageChange[];
  updated: PackageChange[];
  conflicts: PackageChange[];
  unchanged: number;
  has_changes: boolean;
  already_applied?: boolean;
}
export interface PackageExport {
  path: string;
  definitions: number;
  images: number;
}
export const catalogueExchangeApi = {
  export: () =>
    invoke<PackageExport | null>("export_catalogue_package", {
      spanish: locale === "es",
    }),
  preview: () =>
    invoke<PackagePreview | null>("preview_catalogue_package", {
      spanish: locale === "es",
    }),
  apply: (preview: PackagePreview) =>
    invoke<WriteOutcome>("apply_catalogue_package", {
      token: preview.token,
      expectedRevision: preview.base_revision,
    }),
  discard: () => invoke<void>("discard_catalogue_package"),
  guide: () =>
    invoke<string | null>("export_catalogue_ai_guide", {
      spanish: locale === "es",
    }),
};
