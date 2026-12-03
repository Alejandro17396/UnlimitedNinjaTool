import { useState } from "react";
import { api } from "./api";
import { t, useLocale } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { mainSkill } from "./mainSkills";
import { mainTalent } from "./mainBuild";
import { ProseSections } from "./PlayerDetail";
import { StatusText } from "./StatusHelp";
import { useEvaluation } from "./useEvaluation";

interface Props {
  characterId: string;
  awakeningStage: string;
  isMain: boolean;
  talent?: string | null;
  skill?: string | null;
}

export function CombatAbilities({
  characterId,
  awakeningStage,
  isMain,
  talent,
  skill,
}: Props) {
  const es = useLocale() === "es";
  const [selected, setIndex] = useState<number>();
  const detail = useEvaluation(isMain ? undefined : characterId, (id) =>
    api.detail("Ninjas", id),
  );
  if (isMain) {
    const selected = mainTalent(talent);
    const active = mainSkill(skill);
    return (
      <div className="combat-abilities">
        <strong>{displayLabel("Talent")}</strong>
        {selected ? (
          <section>
            <h4>{selected.name}</h4>
            <p lang="en">
              <StatusText heading={selected.name} text={selected.description} />
            </p>
          </section>
        ) : (
          <p>{t("fbMainNote")}</p>
        )}
        <strong>{displayLabel("Skill")}</strong>
        {active ? (
          <section>
            <h4>{active.name}</h4>
            <p lang="en">
              <StatusText heading={active.name} text={active.description} />
            </p>
          </section>
        ) : (
          <p>{t("battleNoMainSkill")}</p>
        )}
      </div>
    );
  }
  if (detail.error)
    return (
      <p role="alert">
        {detail.error} <button onClick={detail.retry}>{t("retry")}</button>
      </p>
    );
  if (detail.pending || !detail.result)
    return <p role="status">{t("loadingDetail")}</p>;
  const entries = detail.result.player.prose;
  const index =
    selected ??
    Math.max(
      0,
      entries.findIndex(
        (p) =>
          p.awakening_stage === awakeningStage &&
          p.heading === "Talent Awakening",
      ),
    );
  const entry = entries[index] ?? entries[0];
  const activeStage = awakeningStage === "BASE" ? "Base" : awakeningStage;
  if (!entry) return <p>{t("originalMissing")}</p>;
  return (
    <div className="combat-abilities">
      <strong>
        {es ? "Despertar en combate" : "Combat awakening"} · {activeStage}
      </strong>
      {entries.length > 1 && (
        <select
          aria-label={t("battleReadAbility")}
          value={index}
          onChange={(event) => setIndex(Number(event.currentTarget.value))}
        >
          {entries.map((item, i) => (
            <option key={i} value={i}>
              {displayLabel(item.heading)} · {item.name}
              {item.awakening_stage === awakeningStage
                ? es
                  ? " · Etapa elegida"
                  : " · Selected stage"
                : ""}
            </option>
          ))}
        </select>
      )}
      <ProseSections prose={[entry]} />
    </div>
  );
}
