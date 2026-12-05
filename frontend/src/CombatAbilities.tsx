import { useState } from "react";
import { api } from "./api";
import { t } from "./i18n";
import { mainSkill } from "./mainSkills";
import { mainTalent } from "./mainBuild";
import { SourcePassage } from "./ninja-library/NinjaLibraryOverview";
import { readAbilities, type AbilityKind } from "./ninja-library/reading";
import { StatusText } from "./StatusHelp";
import { useEvaluation } from "./useEvaluation";

interface Props {
  characterId: string;
  isMain?: boolean;
  previewStage?: string;
  talent?: string | null;
  skill?: string | null;
}

function kindLabel(kind: AbilityKind) {
  return t(
    kind === "Talent"
      ? "cmpTalent"
      : kind === "Skill"
        ? "cmpSkill"
        : "cmpNormal",
  );
}

export function CombatAbilities({
  characterId,
  isMain,
  previewStage,
  talent,
  skill,
}: Props) {
  const [selected, select] = useState<number>();
  const detail = useEvaluation(isMain ? undefined : characterId, (id) =>
    api.detail("Ninjas", id),
  );
  if (detail.error)
    return (
      <p role="alert">
        {detail.error} <button onClick={detail.retry}>{t("retry")}</button>
      </p>
    );
  if (!isMain && (detail.pending || !detail.result))
    return <p role="status">{t("loadingDetail")}</p>;

  const abilities = readAbilities(
    detail.result?.player.prose ?? [],
    characterId,
  );
  const sections = isMain
    ? (
        [
          ["Talent", mainTalent(talent)],
          ["Skill", mainSkill(skill)],
        ] as const
      ).map(([kind, entry]) => ({
        label: kindLabel(kind),
        title: entry?.name,
        stage: undefined,
        content: entry ? (
          <p lang="en">
            <StatusText heading={entry.name} text={entry.description} />
          </p>
        ) : (
          <p>{t(kind === "Talent" ? "fbMainNote" : "battleNoMainSkill")}</p>
        ),
      }))
    : (["Talent", "Skill", "Normal Attack"] as const)
        .flatMap((kind) => {
          const matches = abilities.filter((a) => a.kind === kind);
          return matches.map((ability, i) => ({
            label: kindLabel(kind) + (matches.length > 1 ? " " + (i + 1) : ""),
            ability,
          }));
        })
        .flatMap(({ label, ability }) => [
          {
            label,
            title: ability.title,
            stage: undefined,
            prose: ability.prose,
          },
          ...ability.awakenings.map((prose) => ({
            label: label + " · " + (prose.awakening_stage ?? t("nbAwakening")),
            title: prose.name.split(" · ").slice(1).join(" · ") || prose.name,
            stage: prose.awakening_stage,
            prose,
          })),
        ])
        .sort((a, b) => Number(!!a.stage) - Number(!!b.stage))
        .map(({ prose, title, ...entry }) => ({
          ...entry,
          title:
            prose.original?.text.split(/\r?\n/, 1)[0].trim() === title
              ? undefined
              : title,
          content: <SourcePassage prose={prose} />,
        }));
  const index =
    selected ??
    Math.max(
      0,
      sections.findIndex((s) => s.stage === previewStage),
    );
  const entry = sections[index];
  if (!entry) return <p>{t("originalMissing")}</p>;
  return (
    <div className="combat-abilities">
      <div
        className="combat-ability-buttons"
        role="group"
        aria-label={t("battleReadAbility")}
      >
        {sections.map((s, i) => (
          <button key={i} aria-pressed={i === index} onClick={() => select(i)}>
            {s.label}
          </button>
        ))}
      </div>
      {entry.title && <h4>{entry.title}</h4>}
      {entry.content}
    </div>
  );
}
