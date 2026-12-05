import { Fragment, useMemo, useState } from "react";
import type { Detail, Prose } from "../api";
import { t, useLocale } from "../i18n";
import { displayLabel } from "../i18n/presentation";
import { Media, Modal } from "../Media";
import { StatusText } from "../StatusHelp";
import {
  projectStatusMentions,
  recognizeStatuses,
  useStatusHelpVersion,
} from "../status-help/recognition";
import {
  groupedText,
  hasUntranslatedLines,
  readAbilities,
  sourceLine,
  type AbilityKind,
  type Ability,
  type ReadingMode,
} from "./reading";
import "./reader.css";

const kindLabel = (kind: AbilityKind) =>
  t(
    kind === "Talent"
      ? "cmpTalent"
      : kind === "Skill"
        ? "cmpSkill"
        : "cmpNormal",
  );
const preference = "library.ninjas.reading";

function useSourceAnnotations(prose: Prose) {
  const version = useStatusHelpVersion();
  return useMemo(() => {
    const full = (prose.original?.text ?? "").replace(/\r\n/g, "\n");
    const mentions = recognizeStatuses(full, { heading: prose.name });
    return (text: string, source: string, start = full.indexOf(source)) => {
      const subset =
        start === 0 && full === source
          ? mentions
          : mentions
              .filter((m) => m.start >= start && m.end <= start + source.length)
              .map((m) => ({
                ...m,
                start: m.start - start,
                end: m.end - start,
              }));
      return projectStatusMentions(text, source, subset);
    };
  }, [prose, version]);
}

export function SourcePassage({ prose }: { prose: Prose }) {
  const locale = useLocale();
  const original = prose.original;
  const annotations = useSourceAnnotations(prose);
  if (!original) return <p className="muted">{t("originalMissing")}</p>;
  if (locale !== "es" || !/^en\b/i.test(original.language))
    return (
      <p className="original-text" lang={original.language}>
        <StatusText text={original.text} heading={prose.name} />
      </p>
    );
  const lines = original.text.split(/\r?\n/);
  let offset = 0;
  return (
    <p
      className="original-text"
      lang={
        lines.every(
          (line) =>
            sourceLine(line, original.language, locale).language ===
            original.language,
        )
          ? original.language
          : locale
      }
    >
      {lines.map((source, i) => {
        const { text, language } = sourceLine(
          source,
          original.language,
          locale,
        );
        const start = offset;
        offset = start + source.length + 1;
        return (
          <Fragment key={i}>
            {i > 0 && "\n"}
            <span lang={language}>
              <StatusText
                text={text}
                sourceMentions={annotations(text, source, start)}
              />
            </span>
          </Fragment>
        );
      })}
    </p>
  );
}

function Passage({ ability, mode }: { ability: Ability; mode: ReadingMode }) {
  const locale = useLocale();
  const groups = useMemo(() => groupedText(ability, locale), [ability, locale]);
  const annotations = useSourceAnnotations(ability.prose);
  return (
    <>
      <h3>{ability.title}</h3>
      {mode === "source" || !groups.size ? (
        <SourcePassage prose={ability.prose} />
      ) : (
        [...groups].map(([key, lines]) => (
          <section key={key} className="nr-group">
            <h4>{t(key)}</h4>
            {lines.map((line, i) => (
              <p key={i} lang={line.language}>
                <StatusText
                  text={line.text}
                  sourceMentions={annotations(line.text, line.source)}
                />
              </p>
            ))}
          </section>
        ))
      )}
      {locale === "es" && hasUntranslatedLines(ability.prose) && (
        <small className="muted">{t("nrFallback")}</small>
      )}
    </>
  );
}

function Stats({ detail }: { detail: Detail }) {
  const cards = detail.assets.filter((a) => a.role === "STATS_CARD");
  const [expanded, setExpanded] = useState("");
  const attributes = detail.player.facts.filter(
    (f) =>
      f.growth != null ||
      ["Agility", "Chakra", "Force", "Power"].includes(f.label),
  );
  const metadata = detail.player.facts.filter((f) => !attributes.includes(f));
  return (
    <div className="nr-stats">
      {attributes.length > 0 && (
        <table>
          <thead>
            <tr>
              <th>{t("nrAttribute")}</th>
              <th>{t("nrBase")}</th>
              <th>{t("nbColGrowth")}</th>
            </tr>
          </thead>
          <tbody>
            {attributes.map((f) => (
              <tr key={f.label}>
                <th scope="row">{displayLabel(f.label)}</th>
                <td>{displayLabel(f.value)}</td>
                <td>{f.growth ?? "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {cards.map((a, i) => (
        <div key={a.asset_id}>
          <button
            aria-expanded={expanded === a.asset_id}
            onClick={() =>
              setExpanded(expanded === a.asset_id ? "" : a.asset_id)
            }
          >
            {t("enlarge")}
            {cards.length > 1 && ` · ${i + 1}`}
          </button>
          {expanded === a.asset_id && (
            <Media
              id={a.asset_id}
              name={t("statsCard")}
              className="expanded-media"
            />
          )}
        </div>
      ))}
      {metadata.length > 0 && (
        <dl className="nr-meta">
          {metadata.map((f) => (
            <div key={f.label}>
              <dt>{displayLabel(f.label)}</dt>
              <dd>{displayLabel(f.value)}</dd>
            </div>
          ))}
        </dl>
      )}
    </div>
  );
}

function Awakening({ prose }: { prose: Prose }) {
  const label = prose.awakening_stage?.replace(/^AW(\d+)$/, "Awakening $1");
  const name = prose.name.split(" · ").slice(1).join(" · ");
  return (
    <div>
      <h4>
        {displayLabel(label ?? prose.name)}
        {name && !prose.original?.text.includes(name) && ` · ${name}`}
      </h4>
      <SourcePassage prose={prose} />
    </div>
  );
}

export function NinjaLibraryOverview({ detail }: { detail: Detail }) {
  const locale = useLocale();
  const abilities = useMemo(
    () => readAbilities(detail.player.prose, detail.id),
    [detail.player.prose, detail.id],
  );
  const talent = abilities.find((a) => a.kind === "Talent");
  const actions = [
    ...abilities.filter((a) => a.kind === "Skill"),
    ...abilities.filter((a) => a.kind === "Normal Attack"),
  ];
  const [selected, setSelected] = useState(0);
  const action = actions[selected];
  const [side, setSide] = useState<"talent" | "action">(
    talent ? "talent" : "action",
  );
  const [mode, setMode] = useState<ReadingMode>(() =>
    localStorage.getItem(preference) === "source" ? "source" : "grouped",
  );
  const [modal, setModal] = useState<
    "stats" | "awakenings" | { asset: string }
  >();
  const count = abilities.reduce((sum, a) => sum + a.awakenings.length, 0);
  const previews = detail.assets.filter((a) => a.role === "SKILL_PREVIEW");
  return (
    <div className="ninja-reader">
      <div className="nr-tools">
        <div className="nr-choices" role="group" aria-label={t("nrReading")}>
          {(["grouped", "source"] as const).map((value) => (
            <button
              key={value}
              aria-pressed={mode === value}
              onClick={() => {
                setMode(value);
                localStorage.setItem(preference, value);
              }}
            >
              {t(
                value === "grouped"
                  ? "nrGrouped"
                  : locale === "es"
                    ? "nrFaithful"
                    : "nrSource",
              )}
            </button>
          ))}
        </div>
        {count > 0 && (
          <button onClick={() => setModal("awakenings")}>
            {t("nrAwakenings")} ({count})
          </button>
        )}
        {(detail.player.facts.length > 0 ||
          detail.assets.some((a) => a.role === "STATS_CARD")) && (
          <button onClick={() => setModal("stats")}>{t("nrStats")}</button>
        )}
        {previews.map((a, i) => (
          <button
            key={a.asset_id}
            onClick={() => setModal({ asset: a.asset_id })}
          >
            ▷ {t("skillPreview")}
            {previews.length > 1 && ` · ${i + 1}`}
          </button>
        ))}
      </div>
      {talent && action && (
        <div className="nr-small nr-choices">
          <button
            aria-pressed={side === "talent"}
            onClick={() => setSide("talent")}
          >
            {t("cmpTalent")}
          </button>
          <button
            aria-pressed={side === "action"}
            onClick={() => setSide("action")}
          >
            {t("nrActions")}
          </button>
        </div>
      )}
      <div className="nr-columns" data-side={side}>
        {talent && (
          <section className="nr-panel nr-talent">
            <div className="nr-kicker">{kindLabel(talent.kind)}</div>
            <Passage ability={talent} mode={mode} />
          </section>
        )}
        {action && (
          <section className="nr-panel nr-action">
            {actions.length > 1 ? (
              <div
                className="nr-choices nr-moves"
                role="group"
                aria-label={t("nrActions")}
              >
                {actions.map((a, i) => (
                  <button
                    key={i}
                    aria-pressed={selected === i}
                    onClick={() => setSelected(i)}
                  >
                    {actions.filter((x) => x.kind === a.kind).length > 1
                      ? a.title
                      : kindLabel(a.kind)}
                  </button>
                ))}
              </div>
            ) : (
              <div className="nr-kicker">{kindLabel(action.kind)}</div>
            )}
            <Passage key={selected} ability={action} mode={mode} />
          </section>
        )}
      </div>
      {modal && (
        <Modal
          title={t(
            modal === "stats"
              ? "nrStats"
              : modal === "awakenings"
                ? "nrAwakenings"
                : "skillPreview",
          )}
          onClose={() => setModal(undefined)}
        >
          {modal === "stats" ? (
            <Stats detail={detail} />
          ) : modal === "awakenings" ? (
            <div className="nr-awakenings">
              {abilities
                .filter((a) => a.awakenings.length)
                .map((a, i) => (
                  <section key={i}>
                    <h3>
                      {kindLabel(a.kind)} · {a.title}
                    </h3>
                    {a.awakenings.map((p, j) => (
                      <Awakening key={j} prose={p} />
                    ))}
                  </section>
                ))}
            </div>
          ) : (
            <Media
              id={modal.asset}
              name={t("skillPreview")}
              className="expanded-media"
            />
          )}
        </Modal>
      )}
    </div>
  );
}
