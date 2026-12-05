import type { SavedComparison } from "./SavedLoadouts";
import type { SavedLoadoutApi } from "./api";
import { t } from "./i18n";
import { SavedLoadoutsControls } from "./SavedLoadouts";

type Selections = Record<
  string,
  { set_id: string; piece_id: string; stage: string } | null
>;

/**
 * Saved Loadouts and Clear All of one loadout: the same two controls in the standalone builders'
 * header and in the Ninja Builder's editors. Applying a Saved Loadout copies it into `loadout`'s
 * owner through `onChange`; nothing is linked afterwards.
 */
export function BuilderActions<L extends Selections>({
  kind,
  api,
  loadout,
  onChange,
  empty,
  comparison,
}: {
  kind: "equipment" | "accessory";
  api: SavedLoadoutApi<L>;
  loadout: L;
  onChange: (next: L) => void;
  empty: () => L;
  comparison?: SavedComparison<L>;
}) {
  return (
    <div className="builder-actions">
      <SavedLoadoutsControls
        comparison={comparison}
        kind={kind}
        api={api}
        loadout={loadout}
        onApply={onChange}
      />
      <button onClick={() => onChange(empty())}>{t("ebClearAll")}</button>
    </div>
  );
}
