import { displayLabel } from "./i18n/presentation";
import { useMemo, type RefObject } from "react";
import {
  api,
  ninjaBuilderApi,
  type AbilityEffects,
  type ResolvedNinja,
} from "./api";
import { t, tf } from "./i18n";
import { EffectTable, PlayerDetail } from "./PlayerDetail";
import { DrawerFrame } from "./SemanticFilters";
import { Tabs } from "./Tabs";
import { useEvaluation } from "./useEvaluation";

function Ability({ ability }: { ability: AbilityEffects }) {
  return (
    <section className="resolved-group">
      <h4>{displayLabel(ability.label)}</h4>
      {ability.rows.length ? (
        <EffectTable rows={ability.rows} />
      ) : (
        <p className="muted">{t("cmpNoSectionRules")}</p>
      )}
    </section>
  );
}

export type AbilitySection = "Talent" | "Skill" | "Normal Attack" | "Awakening";

export function ResolvedNinjaEffects({
  resolved,
  section = "Awakening",
}: {
  resolved: ResolvedNinja;
  section?: AbilitySection;
}) {
  const full = section === "Awakening";
  const talent = full || section === "Talent";
  const normal =
    (full || section === "Normal Attack") && resolved.normal_attack;
  const skills = full || section === "Skill" ? resolved.skills : [];
  return (
    <>
      {talent && <p className="notice">{t("nbResolvedHint")}</p>}
      {talent &&
        resolved.talent.map((group, i) => (
          <section
            className="resolved-group"
            key={`${displayLabel(group.label)}-${i}`}
          >
            <h4>{displayLabel(group.label)}</h4>
            <EffectTable rows={group.rows} />
          </section>
        ))}
      {talent &&
        resolved.removed_groups.map((r) => (
          <p className="muted" key={r.group_id}>
            {r.label}
          </p>
        ))}
      {full && resolved.pending_patches > 0 && (
        <p className="muted">
          {tf("nbPendingPatches", { count: resolved.pending_patches })}
        </p>
      )}
      {(normal || skills.length > 0) && (
        <>
          {full && <h3>{t("nbActions")}</h3>}
          <p className="muted">{t("nbActionsHint")}</p>
          {normal && <Ability ability={normal} />}
          {skills.map((s) => (
            <Ability key={s.skill_id} ability={s} />
          ))}
        </>
      )}
      {!full &&
        !(talent && resolved.talent.length) &&
        !normal &&
        !skills.length && <p className="muted">{t("cmpNoSectionRules")}</p>}
    </>
  );
}

/**
 * Drawer with everything about the selected Ninja that does not fit its card: the catalogue
 * detail as recorded (reusing the catalogue's own view) and, next to it, the effects that are in
 * force at the selected awakening, as resolved by Rust. React never rebuilds what an awakening
 * adds, replaces or removes.
 */
export function NinjaDetails({
  characterId,
  stage,
  stageLabel,
  trigger,
  onClose,
}: {
  characterId: string;
  stage: string;
  stageLabel: string;
  trigger: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
}) {
  const detail = useEvaluation(characterId, (id) => api.detail("Ninjas", id));
  const key = useMemo(() => ({ characterId, stage }), [characterId, stage]);
  const resolved = useEvaluation(key, (k) =>
    ninjaBuilderApi.resolved(k.characterId, k.stage),
  );
  return (
    <DrawerFrame
      title={t("nbDetails")}
      closeLabel={t("nbDetailsClose")}
      initialFocus="button"
      className="ninja-details"
      trigger={trigger}
      onClose={onClose}
    >
      <Tabs
        label={t("nbDetailsViews")}
        tabs={[
          {
            id: "resolved",
            label: tf("nbDetailsResolved", { stage: stageLabel }),
            content: (
              <>
                {resolved.error && (
                  <div role="alert" className="error">
                    {resolved.error}{" "}
                    <button onClick={resolved.retry}>{t("retry")}</button>
                  </div>
                )}
                {!resolved.result && !resolved.error && (
                  <p role="status">{t("loadingDetail")}</p>
                )}
                {resolved.result && (
                  <ResolvedNinjaEffects resolved={resolved.result} />
                )}
              </>
            ),
          },
          {
            id: "source",
            label: t("nbDetailsSource"),
            content: (
              <>
                {detail.error && (
                  <div role="alert" className="error">
                    {detail.error}{" "}
                    <button onClick={detail.retry}>{t("retry")}</button>
                  </div>
                )}
                {!detail.result && !detail.error && (
                  <p role="status">{t("loadingDetail")}</p>
                )}
                {detail.result && <PlayerDetail detail={detail.result} />}
              </>
            ),
          },
        ]}
      />
    </DrawerFrame>
  );
}
