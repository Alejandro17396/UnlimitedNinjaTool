import { useId, useRef, useState } from "react";
import { ninjaBuilderApi, type ResolvedNinja } from "./api";
import { pairNames } from "./comparisonPresentation";
import type { ComparisonItem } from "./comparisonApi";
import { useEvaluation } from "./useEvaluation";
import { t, tf } from "./i18n";
import { ProseSections } from "./PlayerDetail";
import { ResolvedNinjaEffects, type AbilitySection } from "./NinjaDetails";

const sections = {
  Talent: ["cmpTalent", "cmpTalentRules"],
  Skill: ["cmpSkill", "cmpSkillRules"],
  "Normal Attack": ["cmpNormal", "cmpAttackRules"],
  Awakening: ["cmpAwakening", "cmpKitRules"],
} as const;
export type ReaderCache = Map<string, Promise<ResolvedNinja>>;

function Column({
  item,
  name,
  section,
  cache,
}: {
  item: ComparisonItem;
  name: string;
  section: AbilitySection;
  cache: ReaderCache;
}) {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const panelId = useId();
  const recipe = item.selection.recipe;
  const profile =
    recipe.type === "NINJA_BUILD" ? recipe.build.profile : undefined;
  const id = profile?.character_id;
  const stage = profile?.awakening_stage;
  const revision = item.catalogue.revision;
  const key = JSON.stringify([id, stage, revision]);
  const rules = useEvaluation(open && id && stage ? key : undefined, (k) => {
    let request = cache.get(k);
    if (!request) {
      request = ninjaBuilderApi.resolved(id!, stage!, revision).catch((e) => {
        cache.delete(k);
        throw e;
      });
      cache.set(k, request);
    }
    return request;
  });
  if (!profile) return <p>{t("cmpUnavailable")}</p>;
  const prose = item.recorded_prose?.filter((p) =>
    section === "Awakening"
      ? p.heading.includes("Awakening")
      : p.heading === section,
  );
  return (
    <article className="cmp-board cmp-reader">
      <h3>
        {name} · {stage}
      </h3>
      {section !== "Awakening" && stage !== "BASE" && (
        <small>{t("cmpBaseProse")}</small>
      )}
      {prose?.length ? (
        <ProseSections prose={prose} />
      ) : (
        <p>{t("originalMissing")}</p>
      )}
      <button
        type="button"
        className="cmp-rule-toggle"
        ref={trigger}
        aria-expanded={open}
        aria-controls={panelId}
        onClick={() => setOpen(!open)}
      >
        <span aria-hidden="true">{open ? "▾" : "▸"}</span>{" "}
        {tf(sections[section][1], { stage: profile.awakening_stage })}
      </button>
      <div id={panelId} hidden={!open}>
        {open &&
          (rules.pending ? (
            <p role="status">{t("loading")}</p>
          ) : rules.error ? (
            <p role="alert">
              {rules.error} <button onClick={rules.retry}>{t("retry")}</button>
            </p>
          ) : (
            rules.result && (
              <>
                <ResolvedNinjaEffects
                  resolved={rules.result}
                  section={section}
                />
                <button
                  type="button"
                  className="cmp-rule-end"
                  onClick={() => {
                    trigger.current?.focus();
                    setOpen(false);
                  }}
                >
                  {t("cmpCloseRules")}
                </button>
              </>
            )
          ))}
      </div>
    </article>
  );
}

export function ComparisonReader({
  a,
  b,
  cache,
}: {
  a: ComparisonItem;
  b: ComparisonItem;
  cache: ReaderCache;
}) {
  const [section, setSection] = useState<AbilitySection>("Skill");
  const names = pairNames(a, b);
  return (
    <>
      <div className="cmp-scope">
        {(Object.keys(sections) as AbilitySection[]).map((s) => (
          <button
            aria-pressed={s === section}
            key={s}
            onClick={() => setSection(s)}
          >
            {t(sections[s][0])}
          </button>
        ))}
      </div>
      {section === "Awakening" && <p>{t("cmpStageArchive")}</p>}
      <div className="cmp-reader-grid">
        {([a, b] as const).map((item, i) => (
          <Column
            key={JSON.stringify([
              i,
              item.selection.recipe,
              item.catalogue,
              section,
            ])}
            item={item}
            name={i === 0 ? names.a : names.b}
            section={section}
            cache={cache}
          />
        ))}
      </div>
    </>
  );
}
