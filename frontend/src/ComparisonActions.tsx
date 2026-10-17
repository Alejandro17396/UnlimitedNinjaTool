import { createContext, useContext } from "react";
import {
  recipeSource,
  type Recipe,
  type ComparisonSource,
  type ComparisonDomain,
} from "./comparisonApi";
import { t } from "./i18n";
export type Side = "a" | "b";
export interface Picker {
  side?: Side;
  domain?: ComparisonDomain;
  id?: string;
  stage?: string;
}
export interface Actions {
  capture: (source: ComparisonSource, side?: Side) => void;
  library: (picker: Picker) => void;
  busy: boolean;
}
export const ActionsContext = createContext<Actions | null>(null);
export function CompareButton({
  recipe,
  name,
  origin = "BUILDER",
  saved,
  disabled = false,
}: {
  recipe?: Recipe;
  name?: string;
  origin?: string;
  saved?: { domain: ComparisonDomain; id: number };
  disabled?: boolean;
}) {
  const actions = useContext(ActionsContext);
  if (!actions) return null;
  return (
    <button
      type="button"
      disabled={disabled || actions.busy || (!recipe && !saved)}
      title={t("cmpCaptureHint")}
      onClick={() =>
        actions.capture(
          saved
            ? { kind: "SAVED", ...saved }
            : recipeSource(recipe!, name ?? null, origin),
        )
      }
    >
      {t("cmpCapture")}
    </button>
  );
}
export function CompareLibraryButton({
  domain,
  id,
  stage,
}: {
  domain: ComparisonDomain;
  id: string;
  stage?: string;
}) {
  const actions = useContext(ActionsContext);
  if (!actions) return null;
  return (
    <button
      type="button"
      disabled={actions.busy}
      onClick={() => actions.library({ domain, id, stage })}
    >
      {t("cmpCapture")}
    </button>
  );
}
