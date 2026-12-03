import { useMemo, useRef, useState } from "react";
import {
  ninjaBuilderApi,
  savedNinjaApi,
  type AccessoryLoadout,
  type EquipmentLoadout,
  type NinjaBuildDraft,
  type NinjaProfile,
  type Summary,
} from "./api";
import { emptyAccessoryLoadout } from "./AccessoryBuilder";
import { emptyLoadout } from "./EquipmentBuilder";
import { t } from "./i18n";
import { NinjaBuildEditor, type NinjaTab } from "./NinjaBuildEditor";
import { NinjaDetails } from "./NinjaDetails";
import { NinjaSelector } from "./NinjaSelector";
import { viewOfNinjaBuild } from "./ninjaView";
import { PopoverProvider } from "./PopoverProvider";
import { SavedNinjaControls } from "./SavedNinjaBuilds";
import { useEvaluation } from "./useEvaluation";
import { CompareButton } from "./Comparison";

import { PvpEditor, reviewPvp } from "./PvpEditor";

export type { NinjaTab } from "./NinjaBuildEditor";
/**
 * The Ninja Build draft and its editor state. It is held by the app for the session (it survives
 * navigating to another view, not a restart) and belongs only to the Ninja Builder: the standalone
 * Equipment and Accessory builders have drafts of their own, and Saved Loadouts are the explicit,
 * copying bridge between them. Nothing here is saved.
 */
export interface NinjaSession {
  savedId?: number;
  pvp?: NinjaBuildDraft["pvp"];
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
            pvp: session.pvp,
            equipment: session.equipment,
            accessories: session.accessories,
          }
        : undefined,
    [ninja, session.equipment, session.accessories, session.pvp],
  );
  const evaluation = useEvaluation(draft, ninjaBuilderApi.evaluate);
  const view = useMemo(
    () => (evaluation.result ? viewOfNinjaBuild(evaluation.result) : undefined),
    [evaluation.result],
  );

  // "Load" copies a saved build over the whole draft (Ninja, Nature, Awakening and both
  // loadouts); the open tab stays. Nothing stays linked to the saved build.
  const loadBuild = (saved: NinjaBuildDraft, savedId: number) =>
    update((s) => ({
      ...s,
      ninja: saved.profile,
      savedId,
      pvp: saved.pvp,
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
            pvp: undefined,
            savedId: undefined,
            ninja: {
              character_id: next.id,
              nature: "NONE",
              awakening_stage: "BASE",
            },
          },
    );
  const patch = (change: Partial<NinjaProfile>) =>
    update((s) =>
      s.ninja
        ? {
            ...s,
            pvp: change.awakening_stage ? reviewPvp(s.pvp) : s.pvp,
            ninja: { ...s.ninja, ...change },
          }
        : s,
    );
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
            <CompareButton
              recipe={draft ? { type: "NINJA_BUILD", build: draft } : undefined}
            />
          </div>
        </header>
        <p className="notice">{t("nbNotice")}</p>
        <div className="ninja-toolbar">
          <SavedNinjaControls
            api={savedNinjaApi}
            build={draft}
            savedId={session.savedId}
            onSaved={(savedId) => update((s) => ({ ...s, savedId }))}
            onLoad={loadBuild}
          />
        </div>
        {ninja && (
          <PvpEditor
            key={ninja.character_id}
            value={session.pvp}
            onChange={(pvp) => update((s) => ({ ...s, pvp }))}
          />
        )}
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
          <NinjaBuildEditor
            profile={ninja}
            equipment={session.equipment}
            accessories={session.accessories}
            onProfile={patch}
            onEquipment={(equipment) =>
              update((s) => ({ ...s, equipment, pvp: reviewPvp(s.pvp) }))
            }
            onAccessories={(accessories) =>
              update((s) => ({ ...s, accessories, pvp: reviewPvp(s.pvp) }))
            }
            tab={session.tab}
            onTab={(tab: NinjaTab) => update((s) => ({ ...s, tab }))}
            ninjaOptions={ready}
            result={view}
            pending={evaluation.pending}
            error={evaluation.error}
            onRetry={evaluation.retry}
            optionsError={
              options.error
                ? { message: options.error, retry: options.retry }
                : undefined
            }
            changeRef={changeRef}
            detailsRef={detailsRef}
            onChange={() => setSelecting(true)}
            onDetails={() => setInspecting(true)}
          />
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
