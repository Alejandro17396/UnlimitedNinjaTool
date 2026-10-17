import { useState } from "react";
import type { Detail, EffectRow, Prose } from "./api";
import { DataTable, type Column } from "./DataTable";
import { Media, Modal } from "./Media";
import { ItemDetailsPopover, BonusText } from "./ItemDetailsPopover";
import { t } from "./i18n";
import { StatusText } from "./StatusHelp";
import { ccChanceText } from "./ccPresentation";
import { displayLabel } from "./i18n/presentation";
import { CompareButton } from "./ComparisonActions";
export const effectColumns: Column<EffectRow>[] = (
  [
    "effect",
    "value",
    "target",
    "trigger",
    "source",
    "operation",
    "stacking",
    "cap",
    "chance",
    "duration",
    "condition",
  ] as const
).map((id) => ({
  id,
  get label() {
    return t(id);
  },
  value: (row) => row[id],
  render:
    id === "effect"
      ? (row: EffectRow) => (
          <StatusText
            text={row.status_help ? row.effect : displayLabel(row.effect)}
            reference={row.status_help ?? undefined}
            effectRowId={row.id}
          />
        )
      : id === "chance"
        ? (row: EffectRow) => ccChanceText(row.chance)
        : undefined,
  visible: ["effect", "value", "target", "trigger", "source"].includes(id),
}));
export function EffectTable({ rows }: { rows: EffectRow[] }) {
  return <DataTable rows={rows} columns={effectColumns} rowId={(r) => r.id} />;
}
export function PlayerDetail({
  detail,
  equipment = false,
  stage,
  comparePieces = false,
}: {
  detail: Detail;
  equipment?: boolean;
  stage?: string;
  comparePieces?: boolean;
}) {
  const [preview, setPreview] = useState<{
    id: string;
    name: "statsCard" | "skillPreview";
  }>();
  const player = detail.player;
  const cards = detail.assets.filter((a) => a.role === "STATS_CARD");
  const previews = detail.assets.filter((a) => a.role === "SKILL_PREVIEW");
  const groups = [...new Set(player.pieces.map((p) => p.group))];
  return (
    <>
      <dl className="facts">
        {player.facts.map((f) => (
          <div key={f.label}>
            <dt>{displayLabel(f.label)}</dt>
            <dd>
              {displayLabel(f.value)}
              {f.growth !== null && (
                <small>
                  {t("growth")} {f.growth}
                </small>
              )}
            </dd>
          </div>
        ))}
      </dl>
      {(cards.length > 0 || previews.length > 0) && (
        <div className="media-strip">
          {cards.map((a) => (
            <button
              className="stats-card-button"
              key={a.asset_id}
              aria-label={t("enlarge")}
              onClick={() => setPreview({ id: a.asset_id, name: "statsCard" })}
            >
              <Media
                id={a.asset_id}
                name={t("statsCard")}
                className="stats-card"
              />
              <span>{t("enlarge")} ↗</span>
            </button>
          ))}
          <div>
            {previews.map((a) => (
              <button
                className="primary"
                key={a.asset_id}
                onClick={() =>
                  setPreview({ id: a.asset_id, name: "skillPreview" })
                }
              >
                {t("skillPreview")} ▷
              </button>
            ))}
          </div>
        </div>
      )}
      <ProseSections prose={player.prose} />
      {groups.map((group) => (
        <section className="piece-group" key={group}>
          <h3>{displayLabel(group)}</h3>
          <div className="piece-grid">
            {player.pieces
              .filter((p) => p.group === group)
              .map((p) => (
                <ItemDetailsPopover
                  key={p.id}
                  piece={p}
                  stage={stage ?? player.bonuses.find((b) => b.stage)?.stage}
                  actions={
                    equipment && comparePieces && stage ? (
                      <CompareButton
                        recipe={{
                          type: "EQUIPMENT_PIECE",
                          selection: {
                            set_id: detail.id,
                            piece_id: p.id,
                            stage,
                          },
                        }}
                        name={`${detail.name} · ${p.name}`}
                        origin="LIBRARY"
                      />
                    ) : undefined
                  }
                  bonuses={
                    equipment
                      ? player.bonuses
                      : player.bonuses.filter((b) => b.piece_ids.includes(p.id))
                  }
                >
                  <Media
                    id={
                      detail.assets.find(
                        (a) => a.entity_id === p.id && a.role === "ITEM_IMAGE",
                      )?.asset_id
                    }
                    name={p.name}
                    className="piece-image"
                  />
                  <div>
                    <h4>{p.name}</h4>
                    {p.stats.map((s) => (
                      <p key={s.label}>
                        {displayLabel(s.label)} <strong>{s.value}</strong>
                      </p>
                    ))}
                  </div>
                </ItemDetailsPopover>
              ))}
          </div>
        </section>
      ))}
      {(player.editorial_notes?.length ?? 0) > 0 && (
        <section className="editorial-notes" aria-label={t("editorialNotes")}>
          <h3>{t("editorialNotes")}</h3>
          {player.editorial_notes?.map((note, index) => (
            <p key={index}>
              {note.note}{" "}
              <small>
                {note.source} - {note.validation}
              </small>
            </p>
          ))}
        </section>
      )}
      {player.bonuses.length > 0 && (
        <section>
          <h3>{t("bonuses")}</h3>
          {player.bonuses.map((b, i) => (
            <article className="bonus-card" key={i}>
              <h4>
                {b.heading} {b.stage && <span className="tag">{b.stage}</span>}
              </h4>
              <BonusText bonus={b} />
            </article>
          ))}
        </section>
      )}
      {preview && (
        <Modal title={t(preview.name)} onClose={() => setPreview(undefined)}>
          <Media
            id={preview.id}
            name={t(preview.name)}
            className="expanded-media"
          />
        </Modal>
      )}
    </>
  );
}

/** Original catalogue text, shared with compact Ninja inspection. */
export function ProseSections({ prose }: { prose: Prose[] }) {
  return (
    <div className="prose-sections">
      {prose.map((p, i) => (
        <section className="prose-card" key={`${p.heading}-${i}`}>
          <span className="eyebrow">{displayLabel(p.heading)}</span>
          <h3>{p.name}</h3>
          {p.original ? (
            <>
              <p className="original-text" lang={p.original.language}>
                <StatusText text={p.original.text} heading={p.name} />
              </p>
              <small>
                {t("provenance")}: {p.original.provenance}
              </small>
            </>
          ) : (
            <p className="muted">{t("originalMissing")}</p>
          )}
          {p.note && (
            <p className="interpretation">
              <strong>{t("interpretation")}:</strong> {p.note}
            </p>
          )}
        </section>
      ))}
    </div>
  );
}
