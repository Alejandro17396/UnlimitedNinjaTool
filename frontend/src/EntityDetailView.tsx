import { useState, type ReactNode } from "react";
import type { Category, Detail, Field } from "./api";
import { t } from "./i18n";
import { SetDetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { EffectTable, PlayerDetail } from "./PlayerDetail";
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
  const [view, setView] = useState<"overview" | "structured" | "technical">(
    "overview",
  );
  const variant =
    detail.player.variants.find((v) => v.stage === stage) ??
    detail.player.variants[0];
  const selectedDetail = variant
    ? { ...detail, player: { ...detail.player, ...variant } }
    : detail;
  return (
    <PopoverProvider scope={`${detail.id}/${variant?.stage ?? ""}/${view}`}>
      <header className="entity-header">
        <Media
          id={
            detail.assets.find(
              (a) => a.entity_id === detail.id && a.role === "PORTRAIT",
            )?.asset_id
          }
          name={detail.name}
          className="portrait"
        />
        <div>
          <span className="eyebrow">
            {eyebrow ?? `${category} / ${t("definition")}`}
          </span>
          <h2>{detail.name}</h2>
          <p className="muted">{note ?? t("readOnly")}</p>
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
            stage={variant?.stage}
          />
        )}
      </header>
      <div className="set-context">
        {detail.player.variants.length > 0 && (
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
      {view === "overview" && (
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
          <EffectTable
            key={variant?.stage ?? detail.id}
            rows={selectedDetail.player.effects}
          />
        </>
      )}
      {view === "technical" && (
        <details className="technical">
          <summary>{t("technical")}</summary>
          <code>{detail.id}</code>
          <RuntimeDetails />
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
