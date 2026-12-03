import { useState, type RefObject } from "react";
import { OpponentContext } from "./OpponentContext";
import {
  savedAccessoryApi,
  savedEquipmentApi,
  type AccessoryLoadout,
  type AccessoryOptions,
  type EquipmentLoadout,
  type EquipmentOptions,
  type NatureCode,
  type NinjaBuildIssue,
  type NinjaOptions,
  type NinjaProfile,
} from "./api";
import {
  AccessoryEditor,
  AccessoryPane,
  emptyAccessoryLoadout,
} from "./AccessoryBuilder";
import { BuilderActions } from "./BuilderActions";
import {
  EquipmentEditor,
  EquipmentPane,
  emptyLoadout,
} from "./EquipmentBuilder";
import { t, tf } from "./i18n";
import { NinjaCard } from "./NinjaCard";
import { NinjaResults, scopeLabel } from "./NinjaResults";
import type { NinjaBuildView } from "./ninjaView";
import { Tabs } from "./Tabs";

export type NinjaTab = "equipment" | "accessories";

const count = (loadout: object) =>
  Object.values(loadout).filter(Boolean).length;

export function Issues({ issues }: { issues: NinjaBuildIssue[] }) {
  return (
    <section className="build-issues" aria-label={t("nbIssues")}>
      <h2>
        {t("nbStatusAttention")}{" "}
        <span className="tag">
          {tf(issues.length === 1 ? "nbIssueOne" : "nbIssueMany", {
            count: issues.length,
          })}
        </span>
      </h2>
      <p className="muted">{t("nbIssuesHint")}</p>
      <ul>
        {issues.map((issue, i) => (
          <li key={`${issue.code}-${issue.slot ?? ""}-${i}`}>
            <span className="tag">{scopeLabel(issue.scope)}</span>{" "}
            {issue.message}
          </li>
        ))}
      </ul>
    </section>
  );
}

/**
 * The Ninja Build editor: the Ninja card (Nature, Awakening), the Equipment and Accessory editors
 * with their Saved Loadouts, and the read result of what this Ninja receives. It is CONTROLLED and
 * does no mechanics: it never evaluates, builds an actor, decides a capacity or a replacement, adds
 * a stat or knows about saving a Formation. The host owns the draft and the evaluation (one Ninja
 * alone in the Ninja Builder; one member of an evaluated Formation in the Formation Builder) and
 * hands the editor the result it reads.
 */
export function NinjaBuildEditor({
  profile,
  equipment,
  accessories,
  onProfile,
  onEquipment,
  onAccessories,
  tab,
  onTab,
  ninjaOptions,
  shared,
  result,
  pending,
  error,
  onRetry,
  inFormation = false,
  changeLabel,
  changeRef,
  detailsRef,
  onChange,
  onDetails,
  optionsError,
}: {
  profile: NinjaProfile;
  equipment: EquipmentLoadout;
  accessories: AccessoryLoadout;
  onProfile: (change: Partial<NinjaProfile>) => void;
  onEquipment: (next: EquipmentLoadout) => void;
  onAccessories: (next: AccessoryLoadout) => void;
  tab: NinjaTab;
  onTab: (tab: NinjaTab) => void;
  /** Absent while Rust is still answering for this Ninja. */
  ninjaOptions: NinjaOptions | undefined;
  /**
   * The Equipment and Accessory Library options, loaded ONCE by the host and shared by every
   * editor it mounts. Without them each editor loads its own when its tab first opens.
   */
  shared?: { equipment?: EquipmentOptions; accessories?: AccessoryOptions };
  /** What this Ninja receives; absent until Rust answered for this configuration. */
  result: NinjaBuildView | undefined;
  /** An answer for a newer configuration is on its way; `result` is then not current. */
  pending: boolean;
  error?: string;
  onRetry?: () => void;
  inFormation?: boolean;
  changeLabel?: string;
  changeRef: RefObject<HTMLButtonElement | null>;
  detailsRef: RefObject<HTMLButtonElement | null>;
  onChange: () => void;
  onDetails: () => void;
  optionsError?: { message: string; retry: () => void };
}) {
  // Editors mount the first time their tab opens and then stay mounted (hidden), so search,
  // filters and pages survive switching tabs without evaluating anything twice.
  const [visited, setVisited] = useState<NinjaTab[]>([tab]);
  const openTab = (next: NinjaTab) => {
    setVisited((v) => (v.includes(next) ? v : [...v, next]));
    onTab(next);
  };
  const weaponRules = ninjaOptions?.weapon_rules ?? [];
  const equipmentActions = (
    <BuilderActions
      kind="equipment"
      api={savedEquipmentApi}
      loadout={equipment}
      onChange={onEquipment}
      empty={emptyLoadout}
    />
  );
  const accessoryActions = (
    <BuilderActions
      kind="accessory"
      api={savedAccessoryApi}
      loadout={accessories}
      onChange={onAccessories}
      empty={emptyAccessoryLoadout}
    />
  );
  return (
    <>
      {!profile.character_id.startsWith("main:") && <><NinjaCard
        profile={profile}
        options={ninjaOptions}
        natureSelectors={result?.ninja.nature_selector_effects}
        inFormation={inFormation}
        changeLabel={changeLabel}
        changeRef={changeRef}
        detailsRef={detailsRef}
        onNature={(nature: NatureCode) => onProfile({ nature })}
        onAwakening={(awakening_stage) => onProfile({ awakening_stage })}
        onChange={onChange}
        onDetails={onDetails}
      />
      <OpponentContext
        value={profile.opponent}
        onChange={(opponent) => onProfile({ opponent })}
      />
      </>}
      {optionsError && (
        <div role="alert" className="error">
          {optionsError.message}{" "}
          <button onClick={optionsError.retry}>{t("retry")}</button>
        </div>
      )}
      {error && (
        <div role="alert" className="error">
          {error} {onRetry && <button onClick={onRetry}>{t("retry")}</button>}
        </div>
      )}
      {result && result.issues.length > 0 && <Issues issues={result.issues} />}
      <Tabs
        label={t("nbEditorTabs")}
        active={tab}
        onActive={(id) => openTab(id as NinjaTab)}
        tabs={[
          {
            id: "equipment",
            label: t("Equipment"),
            badge: `${count(equipment)}/6`,
            content:
              visited.includes("equipment") &&
              (shared ? (
                // The host loads the options once; until they arrive there is nothing to load here.
                shared.equipment ? (
                  <EquipmentEditor
                    data={shared.equipment}
                    loadout={equipment}
                    onChange={onEquipment}
                    previews={result?.equipment.previews}
                    weaponRules={weaponRules}
                    actions={equipmentActions}
                  />
                ) : (
                  <p role="status">{t("ebLoading")}</p>
                )
              ) : (
                <EquipmentPane
                  loadout={equipment}
                  onChange={onEquipment}
                  previews={result?.equipment.previews}
                  weaponRules={weaponRules}
                  actions={equipmentActions}
                />
              )),
          },
          {
            id: "accessories",
            label: t("Accessories"),
            badge: `${count(accessories)}/8`,
            content:
              visited.includes("accessories") &&
              (shared ? (
                shared.accessories ? (
                  <AccessoryEditor
                    data={shared.accessories}
                    loadout={accessories}
                    onChange={onAccessories}
                    status={result?.accessories}
                    actions={accessoryActions}
                  />
                ) : (
                  <p role="status">{t("abLoading")}</p>
                )
              ) : (
                <AccessoryPane
                  loadout={accessories}
                  onChange={onAccessories}
                  status={result?.accessories}
                  actions={accessoryActions}
                />
              )),
          },
        ]}
      />
      <section
        className="builder-results"
        aria-label={t("nbResults")}
        aria-busy={pending}
      >
        {!result && !error && <p role="status">{t("ebEvaluating")}</p>}
        {result && <NinjaResults result={result} stale={pending} />}
      </section>
    </>
  );
}
