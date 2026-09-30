import { useMemo, useRef, useState } from "react";
import {
  ninjaBuilderApi,
  savedAccessoryApi,
  savedEquipmentApi,
  savedNinjaApi,
  type AccessoryLoadout,
  type EquipmentLoadout,
  type NatureCode,
  type NinjaBuildDraft,
  type NinjaBuildIssue,
  type NinjaProfile,
  type Summary,
} from "./api";
import { AccessoryPane, emptyAccessoryLoadout } from "./AccessoryBuilder";
import { BuilderActions } from "./BuilderActions";
import { EquipmentPane, emptyLoadout } from "./EquipmentBuilder";
import { t, tf } from "./i18n";
import { NinjaCard } from "./NinjaCard";
import { NinjaDetails } from "./NinjaDetails";
import { NinjaResults, scopeLabel } from "./NinjaResults";
import { NinjaSelector } from "./NinjaSelector";
import { PopoverProvider } from "./PopoverProvider";
import { SavedNinjaControls } from "./SavedNinjaBuilds";
import { Tabs } from "./Tabs";
import { useEvaluation } from "./useEvaluation";

export type NinjaTab = "equipment" | "accessories";
/**
 * The Ninja Build draft and its editor state. It is held by the app for the session (it survives
 * navigating to another view, not a restart) and belongs only to the Ninja Builder: the standalone
 * Equipment and Accessory builders have drafts of their own, and Saved Loadouts are the explicit,
 * copying bridge between them. Nothing here is saved.
 */
export interface NinjaSession {
  /** Absent until a Ninja is chosen: the builder is for one Ninja. */
  ninja: NinjaProfile | null;
  equipment: EquipmentLoadout;
  accessories: AccessoryLoadout;
  tab: NinjaTab;
}
export const emptyNinjaSession = (): NinjaSession => ({
  ninja: null,
  equipment: emptyLoadout(),
  accessories: emptyAccessoryLoadout(),
  tab: "equipment",
});
export type SessionUpdate = (change: (s: NinjaSession) => NinjaSession) => void;

const count = (loadout: object) =>
  Object.values(loadout).filter(Boolean).length;

function Issues({ issues }: { issues: NinjaBuildIssue[] }) {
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

export function NinjaBuilder({
  session,
  update,
}: {
  session: NinjaSession;
  update: SessionUpdate;
}) {
  const { ninja } = session;
  const [selecting, setSelecting] = useState(false);
  const [inspecting, setInspecting] = useState(false);
  // Editors mount the first time their tab opens and then stay mounted (hidden), so search,
  // filters and pages survive switching tabs without evaluating anything twice.
  const [visited, setVisited] = useState<NinjaTab[]>([session.tab]);
  const changeRef = useRef<HTMLButtonElement>(null);
  const detailsRef = useRef<HTMLButtonElement>(null);
  const selectRef = useRef<HTMLButtonElement>(null);

  const options = useEvaluation(ninja?.character_id, ninjaBuilderApi.options);
  const ready =
    options.result && options.result.character_id === ninja?.character_id
      ? options.result
      : undefined;
  // One evaluation for the whole build; switching tabs does not change its input.
  const draft = useMemo<NinjaBuildDraft | undefined>(
    () =>
      ninja
        ? {
            profile: ninja,
            equipment: session.equipment,
            accessories: session.accessories,
          }
        : undefined,
    [ninja, session.equipment, session.accessories],
  );
  const evaluation = useEvaluation(draft, ninjaBuilderApi.evaluate);
  const result = evaluation.result;

  // "Load" copies a saved build over the whole draft (Ninja, Nature, Awakening and both
  // loadouts); the open tab stays. Nothing stays linked to the saved build.
  const loadBuild = (saved: NinjaBuildDraft) =>
    update((s) => ({
      ...s,
      ninja: saved.profile,
      equipment: saved.equipment,
      accessories: saved.accessories,
    }));
  const setNinja = (next: Summary) =>
    // Changing Ninja keeps Equipment and Accessories exactly as they are; the awakening goes back
    // to a stage every Ninja has and the Nature to its neutral value, so nothing chosen for the
    // previous Ninja carries over silently.
    update((s) =>
      s.ninja?.character_id === next.id
        ? s
        : {
            ...s,
            ninja: {
              character_id: next.id,
              nature: "NONE",
              awakening_stage: "BASE",
            },
          },
    );
  const patch = (change: Partial<NinjaProfile>) =>
    update((s) => (s.ninja ? { ...s, ninja: { ...s.ninja, ...change } } : s));
  const setEquipment = (equipment: EquipmentLoadout) =>
    update((s) => ({ ...s, equipment }));
  const setAccessories = (accessories: AccessoryLoadout) =>
    update((s) => ({ ...s, accessories }));
  const openTab = (tab: NinjaTab) => {
    setVisited((v) => (v.includes(tab) ? v : [...v, tab]));
    update((s) => ({ ...s, tab }));
  };
  const weaponRules = ready?.weapon_rules;
  const stageLabel =
    ready?.awakening_stages.find((s) => s.stage === ninja?.awakening_stage)
      ?.label ??
    ninja?.awakening_stage ??
    "";

  return (
    <PopoverProvider scope="ninja-builder">
      <section
        className="equipment-builder ninja-builder"
        aria-label={t("NinjaBuilder")}
      >
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("nbEyebrow")}</span>
            <h1>{t("NinjaBuilder")}</h1>
            <p className="muted">{t("nbIntro")}</p>
          </div>
        </header>
        <p className="notice">{t("nbNotice")}</p>
        <div className="ninja-toolbar">
          <SavedNinjaControls
            api={savedNinjaApi}
            build={draft}
            onLoad={loadBuild}
          />
        </div>
        {!ninja ? (
          <section className="ninja-empty" aria-label={t("nbNoNinja")}>
            <span className="seal" aria-hidden="true">
              忍
            </span>
            <h2>{t("nbNoNinja")}</h2>
            <p className="muted">{t("nbNoNinjaHint")}</p>
            <button
              ref={selectRef}
              className="primary"
              onClick={() => setSelecting(true)}
            >
              {t("nbSelectNinja")}
            </button>
          </section>
        ) : (
          <>
            <NinjaCard
              profile={ninja}
              options={ready}
              natureSelectors={result?.ninja.nature_selector_effects}
              changeRef={changeRef}
              detailsRef={detailsRef}
              onNature={(nature: NatureCode) => patch({ nature })}
              onAwakening={(awakening_stage) => patch({ awakening_stage })}
              onChange={() => setSelecting(true)}
              onDetails={() => setInspecting(true)}
            />
            {options.error && (
              <div role="alert" className="error">
                {options.error}{" "}
                <button onClick={options.retry}>{t("retry")}</button>
              </div>
            )}
            {evaluation.error && (
              <div role="alert" className="error">
                {evaluation.error}{" "}
                <button onClick={evaluation.retry}>{t("retry")}</button>
              </div>
            )}
            {result && result.issues.length > 0 && (
              <Issues issues={result.issues} />
            )}
            <Tabs
              label={t("nbEditorTabs")}
              active={session.tab}
              onActive={(id) => openTab(id as NinjaTab)}
              tabs={[
                {
                  id: "equipment",
                  label: t("Equipment"),
                  badge: `${count(session.equipment)}/6`,
                  content: visited.includes("equipment") && (
                    <EquipmentPane
                      loadout={session.equipment}
                      onChange={setEquipment}
                      previews={result?.equipment.previews}
                      weaponRules={weaponRules}
                      actions={
                        <BuilderActions
                          kind="equipment"
                          api={savedEquipmentApi}
                          loadout={session.equipment}
                          onChange={setEquipment}
                          empty={emptyLoadout}
                        />
                      }
                    />
                  ),
                },
                {
                  id: "accessories",
                  label: t("Accessories"),
                  badge: `${count(session.accessories)}/8`,
                  content: visited.includes("accessories") && (
                    <AccessoryPane
                      loadout={session.accessories}
                      onChange={setAccessories}
                      status={result?.accessories}
                      actions={
                        <BuilderActions
                          kind="accessory"
                          api={savedAccessoryApi}
                          loadout={session.accessories}
                          onChange={setAccessories}
                          empty={emptyAccessoryLoadout}
                        />
                      }
                    />
                  ),
                },
              ]}
            />
            <section
              className="builder-results"
              aria-label={t("nbResults")}
              aria-busy={evaluation.pending}
            >
              {!result && !evaluation.error && (
                <p role="status">{t("ebEvaluating")}</p>
              )}
              {result && (
                <NinjaResults result={result} stale={evaluation.pending} />
              )}
            </section>
          </>
        )}
        {selecting && (
          <NinjaSelector
            current={ninja?.character_id ?? null}
            trigger={ninja ? changeRef : selectRef}
            onClose={() => setSelecting(false)}
            onSelect={(next) => {
              setNinja(next);
              setSelecting(false);
            }}
          />
        )}
        {inspecting && ninja && (
          <NinjaDetails
            characterId={ninja.character_id}
            stage={ninja.awakening_stage}
            stageLabel={stageLabel}
            trigger={detailsRef}
            onClose={() => setInspecting(false)}
          />
        )}
      </section>
    </PopoverProvider>
  );
}
