import { useState, type ReactNode } from "react";
import type { Category, Detail, Field } from "./api";
import { t, useLocale } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { NinjaLibraryOverview } from "./ninja-library/NinjaLibraryOverview";
import { SetReader, stageName } from "./set-library/SetReader";
import { SetDetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { EffectTable, PlayerDetail, ProseSections } from "./PlayerDetail";
import { PopoverProvider } from "./PopoverProvider";
import { RuntimeDetails } from "./RuntimeDetails";
import { CompareLibraryButton } from "./Comparison";

function Fields({ fields }: { fields: Field[] }) {
  return (
    <dl className="fields">
      {fields.map((field, i) =>
        field.children.length > 0 ? (
          <div className="field-group" key={`${field.label}-${i}`}>
            <dt>{field.label.replaceAll("_", " ")}</dt>
            <dd>
              <Fields fields={field.children} />
            </dd>
          </div>
        ) : (
          <div className="field" key={`${field.label}-${i}`}>
            <dt>{field.label.replaceAll("_", " ")}</dt>
            <dd>
              {field.children.length > 0 ? (
                <Fields fields={field.children} />
              ) : field.value === null ? (
                <span className="muted">{t("noData")}</span>
              ) : (
                String(field.value)
              )}
            </dd>
          </div>
        ),
      )}
    </dl>
  );
}
export function Sections({ fields }: { fields: Field[] }) {
  return (
    <div className="sections">
      {fields.map((field, i) => (
        <details className="section" key={field.label} open={i < 2}>
          <summary>{field.label}</summary>
          <Fields fields={field.children.length ? field.children : [field]} />
        </details>
      ))}
    </div>
  );
}
/** The Library view of one definition: what the Library shows for a stored entry, and what the
 * Game Data Manager's Preview shows for a Draft (same view, the Draft's data). */
export function EntityDetailView({
  category,
  detail,
  actions,
  eyebrow,
  note,
}: {
  category: Category;
  detail: Detail;
  actions?: ReactNode;
  eyebrow?: string;
  note?: string;
}) {
  const [stage, setStage] = useState("");
  const ninjaLibrary = category === "Ninjas" && !eyebrow;
  const setLibrary =
    !eyebrow && (category === "Equipment" || category === "Accessories");
  const [total, setTotal] = useState(false);
  const [changes, setChanges] = useState(false);
  const [source, setSource] = useState("");
  const locale = useLocale();
  const fact = (label: string) =>
    detail.player.facts.find((f) => f.label === label)?.value;
  const year = detail.release_year ?? fact("Release Year");
  const released =
    year && detail.release_month
      ? new Intl.DateTimeFormat(locale, {
          month: "long",
          year: "numeric",
          timeZone: "UTC",
        }).format(Date.UTC(Number(year), detail.release_month - 1, 15))
      : year;
  const [view, setView] = useState<"overview" | "structured" | "technical">(
    "overview",
  );
  const variant =
    detail.player.variants.find((v) => v.stage === stage) ??
    detail.player.variants[0];
  const selectedDetail = variant
    ? { ...detail, player: { ...detail.player, ...variant } }
    : detail;
  const currentStage =
    variant?.stage ?? selectedDetail.player.bonuses.find((b) => b.stage)?.stage;
  const sources = [
    ...new Set(selectedDetail.player.effects.map((r) => r.source)),
  ];
  const activeSource = sources.includes(source) ? source : "";
  return (
    <PopoverProvider scope={`${detail.id}/${variant?.stage ?? ""}/${view}`}>
      <header
        className={
          ninjaLibrary || setLibrary
            ? "entity-header ninja-entry-header"
            : "entity-header"
        }
      >
        <Media
          id={
            detail.assets.find(
              (a) => a.entity_id === detail.id && a.role === "PORTRAIT",
            )?.asset_id ??
            (setLibrary
              ? detail.assets.find((a) => a.role === "ITEM_IMAGE")?.asset_id
              : undefined)
          }
          name={detail.name}
          className="portrait"
        />
        <div>
          {!ninjaLibrary && !setLibrary && (
            <span className="eyebrow">
              {eyebrow ?? `${category} / ${t("definition")}`}
            </span>
          )}
          <h2>{detail.name}</h2>
          <p className="muted">
            {ninjaLibrary
              ? [
                  detail.role ?? fact("Role / Formation"),
                  detail.combat_type ?? fact("Combat Type"),
                  released,
                ]
                  .filter(Boolean)
                  .map((value) => displayLabel(String(value)))
                  .join(" · ")
              : setLibrary
                ? t(category)
                : (note ?? t("readOnly"))}
          </p>
        </div>
        {actions}
        {!eyebrow && (
          <CompareLibraryButton
            domain={
              category === "Ninjas"
                ? "NINJA"
                : category === "Equipment"
                  ? "EQUIPMENT"
                  : "ACCESSORY"
            }
            id={detail.id}
            stage={setLibrary ? currentStage : variant?.stage}
          />
        )}
      </header>
      {!ninjaLibrary && (
        <div
          className={setLibrary ? "set-context set-stage-bar" : "set-context"}
        >
          {setLibrary && (
            <div className="set-switch" role="group" aria-label={t("variant")}>
              {detail.player.variants.length ? (
                detail.player.variants.map((v) => (
                  <button
                    key={v.stage}
                    aria-pressed={currentStage === v.stage}
                    onClick={() => setStage(v.stage)}
                  >
                    {stageName(v.stage)}
                  </button>
                ))
              ) : (
                <span className="tag">
                  {currentStage
                    ? stageName(currentStage)
                    : t("stageNotRecorded")}
                </span>
              )}
            </div>
          )}
          {setLibrary &&
            view === "overview" &&
            currentStage !== "BASE" &&
            detail.player.variants.some((v) => v.stage === "BASE") && (
              <label className="set-change-filter" title={t("setChanges")}>
                <input
                  type="checkbox"
                  checked={changes}
                  onChange={(event) => setChanges(event.target.checked)}
                />
                {t("setOnly")} <small>· Base</small>
              </label>
            )}
          {!setLibrary && detail.player.variants.length > 0 && (
            <label className="variant-picker">
              {t("variant")}
              <select
                aria-label={t("variant")}
                value={variant?.stage}
                onChange={(e) => setStage(e.target.value)}
              >
                {detail.player.variants.map((v) => (
                  <option key={v.stage} value={v.stage}>
                    {v.stage}
                  </option>
                ))}
              </select>
            </label>
          )}
          {category === "Equipment" && (
            <SetDetailsPopover
              name={detail.name}
              bonuses={selectedDetail.player.bonuses}
              stage={variant?.stage}
            />
          )}
        </div>
      )}
      <div className="detail-tabs" role="tablist" aria-label={t("definition")}>
        {(["overview", "structured", "technical"] as const).map((v) => (
          <button
            key={v}
            role="tab"
            aria-selected={view === v}
            onClick={() => setView(v)}
          >
            {t(v)}
          </button>
        ))}
      </div>
      {view === "overview" && ninjaLibrary && (
        <NinjaLibraryOverview key={detail.id} detail={detail} />
      )}
      {view === "overview" && setLibrary && (
        <SetReader
          key={detail.id}
          detail={selectedDetail}
          stage={currentStage}
          equipment={category === "Equipment"}
          total={total}
          setTotal={setTotal}
          changes={changes}
        />
      )}
      {view === "overview" && !ninjaLibrary && !setLibrary && (
        <PlayerDetail
          key={variant?.stage ?? detail.id}
          detail={selectedDetail}
          equipment={category === "Equipment"}
          comparePieces={!eyebrow}
          stage={variant?.stage}
        />
      )}
      {view === "structured" && (
        <>
          <p className="notice">{t("individual")}</p>
          {setLibrary && sources.length > 1 && (
            <label className="set-source-filter">
              {t("setSourceFilter")}{" "}
              <select
                value={activeSource}
                onChange={(e) => setSource(e.target.value)}
              >
                <option value="">{t("setAllBonuses")}</option>
                {sources.map((s) => (
                  <option key={s} value={s}>
                    {displayLabel(s)}
                  </option>
                ))}
              </select>
            </label>
          )}
          <EffectTable
            key={(variant?.stage ?? detail.id) + activeSource}
            rows={
              setLibrary && activeSource
                ? selectedDetail.player.effects.filter(
                    (r) => r.source === activeSource,
                  )
                : selectedDetail.player.effects
            }
          />
        </>
      )}
      {view === "technical" && (
        <details className="technical">
          <summary>{t("technical")}</summary>
          <code>{detail.id}</code>
          <RuntimeDetails />
          {setLibrary && (
            <details className="section">
              <summary>
                {t("setStageData")} · {currentStage ?? t("stageNotRecorded")}
              </summary>
              <pre>
                {JSON.stringify(
                  {
                    stage: currentStage,
                    pieces: selectedDetail.player.pieces,
                    bonuses: selectedDetail.player.bonuses,
                    editorial_notes: selectedDetail.player.editorial_notes,
                  },
                  null,
                  2,
                )}
              </pre>
            </details>
          )}
          {ninjaLibrary && (
            <details className="section">
              <summary>{t("nrSourceNotes")}</summary>
              <ProseSections prose={detail.player.prose} />
              {detail.player.editorial_notes?.map((n, i) => (
                <p key={i}>
                  {n.note}{" "}
                  <small>
                    {n.source} · {n.validation}
                  </small>
                </p>
              ))}
            </details>
          )}
          <Sections fields={detail.sections} />
          <details className="section">
            <summary>{t("assets")}</summary>
            <pre>{JSON.stringify(detail.assets, null, 2)}</pre>
          </details>
        </details>
      )}
    </PopoverProvider>
  );
}
