import { displayLabel } from "./i18n/presentation";
import { useState } from "react";
import type {
  BonusProgress,
  CatalogueBonus,
  Fact,
  PiecePreview,
  PreviewState,
  SetPreview,
} from "./api";
import { t, tf, type MessageKey } from "./i18n";
import { BonusText } from "./ItemDetailsPopover";

/**
 * Contents of the builders' contextual popovers. Both views only present data: the Library
 * preview shows catalogue records, the Loadout preview shows states, progress, effective stages
 * and potential bonuses that Rust already resolved for the current build.
 */

const stateLabel: Record<PreviewState, MessageKey> = {
  ACTIVE: "pvStateActive",
  INCOMPLETE: "pvStateIncomplete",
  BLOCKED: "pvStateBlocked",
  UNAVAILABLE: "pvStateUnavailable",
};
const stateIcon: Record<PreviewState, string> = {
  ACTIVE: "✓",
  INCOMPLETE: "◐",
  BLOCKED: "✕",
  UNAVAILABLE: "–",
};

/** State chip: colour is decorative, the label and icon carry the meaning. */
export function StatusBadge({ state }: { state: PreviewState }) {
  return (
    <span className={`status-badge status-${state.toLowerCase()}`}>
      <span aria-hidden="true">{stateIcon[state]}</span>
      {t(stateLabel[state])}
    </span>
  );
}

const signed = (value: string) => (value.startsWith("-") ? value : `+${value}`);
function StatLines({ stats }: { stats: Fact[] }) {
  return (
    <ul className="preview-stats">
      {stats.map((s) => (
        <li key={s.label}>
          {displayLabel(s.label)} <b>{signed(s.value)}</b>
        </li>
      ))}
    </ul>
  );
}

/** Recorded bonuses of a set at one stage (catalogue lookup by identifiers, no rule involved). */
export function bonusesFor(
  sets: SetPreview[],
  setId: string,
  stage: string,
): CatalogueBonus[] {
  return (
    sets.find((s) => s.set_id === setId)?.stages.find((s) => s.stage === stage)
      ?.bonuses ?? []
  );
}

export interface LibraryVariant {
  stage: string;
  stageLabel: string;
  stats: Fact[];
}

/** Library preview: what the catalogue records for this piece, for the chosen stage. */
export function LibraryPreview({
  title,
  setName,
  kindLabel,
  kind,
  variants,
  bonusesAt,
  initialStage,
}: {
  title: string;
  setName: string;
  /** Label of the kind line, e.g. "Type" or "Slot". */
  kindLabel: string;
  kind: string;
  variants: LibraryVariant[];
  bonusesAt: (stage: string) => CatalogueBonus[];
  /** Stage shown when the preview opens; the first variant when absent or not offered. */
  initialStage?: string;
}) {
  const [stage, setStage] = useState(
    variants.find((v) => v.stage === initialStage)?.stage ?? variants[0]?.stage,
  );
  const variant = variants.find((v) => v.stage === stage) ?? variants[0];
  const bonuses = variant ? bonusesAt(variant.stage) : [];
  return (
    <div className="preview library-preview">
      <span className="eyebrow">{t("pvLibraryEyebrow")}</span>
      <header className="preview-title">
        <strong>{title}</strong>
        {variant && <span className="tag">{variant.stageLabel}</span>}
      </header>
      <p className="preview-meta">
        {t("pvSet")}: <b>{setName}</b> · {kindLabel}:{" "}
        <b>{displayLabel(kind)}</b>
      </p>
      {variants.length > 1 && (
        <div
          role="group"
          aria-label={t("pvStageChoice")}
          className="preview-stages"
        >
          {variants.map((v) => (
            <button
              key={v.stage}
              type="button"
              aria-pressed={v.stage === variant?.stage}
              onClick={() => setStage(v.stage)}
            >
              {v.stageLabel}
            </button>
          ))}
        </div>
      )}
      {variant && (
        <>
          <h4>{t("pvStats")}</h4>
          <StatLines stats={variant.stats} />
        </>
      )}
      <h4>{t("pvBonuses")}</h4>
      {!bonuses.length && <p className="muted">{t("pvNoBonuses")}</p>}
      {bonuses.map((b) => (
        <section key={b.label} className="preview-bonus recorded">
          <h5>{b.label}</h5>
          <BonusText bonus={b.text} />
        </section>
      ))}
      <p className="muted preview-note">{t("pvCatalogueNote")}</p>
    </div>
  );
}

function ProgressRow({ row }: { row: BonusProgress }) {
  return (
    <section
      className={`bonus-progress state-${row.state.toLowerCase()}`}
      aria-label={row.label}
    >
      <h4>
        <span className="progress-label">{row.label}</span>
        <span className="progress-count">
          {row.current}/{row.required}
          {row.effective_stage_label ? ` · ${row.effective_stage_label}` : ""}
        </span>
        <StatusBadge state={row.state} />
      </h4>
      {row.reason && <p className="preview-reason">{row.reason}</p>}
      {row.note && <p className="muted">{row.note}</p>}
      {row.active && (
        <div className="preview-bonus active">
          <span className="kind-label">
            {tf("pvActiveBonus", { stage: row.effective_stage_label ?? "" })}
          </span>
          <BonusText bonus={row.active} />
        </div>
      )}
      {row.potential && (
        <div className="preview-bonus potential">
          <span className="kind-label">
            {tf("pvPotentialBonus", { stage: row.potential.stage_label })}
          </span>
          <small className="muted">{t("pvPotentialNote")}</small>
          <BonusText bonus={row.potential.bonus} />
        </div>
      )}
    </section>
  );
}

/**
 * Loadout preview: the piece's own contribution and the state of the bonuses it takes part in,
 * for the current build. `preview` comes from the latest evaluation; while a newer selection is
 * still being evaluated (`preview` missing or stale) it shows an updating notice instead.
 */
export function LoadoutPreview({
  preview,
  current,
}: {
  preview?: PiecePreview;
  current: { piece_id: string; stage: string; title: string };
}) {
  if (
    !preview ||
    preview.piece_id !== current.piece_id ||
    preview.stage !== current.stage
  )
    return (
      <div className="preview loadout-preview">
        <strong>{current.title}</strong>
        <p role="status" className="muted">
          {t("pvUpdating")}
        </p>
      </div>
    );
  return (
    <div className="preview loadout-preview">
      <span className="eyebrow">{t("pvLoadoutEyebrow")}</span>
      <header className="preview-title">
        <strong>{preview.name}</strong>
        <span className="tag">{preview.stage_label}</span>
      </header>
      <h4>{t("pvContribution")}</h4>
      <StatLines stats={preview.contribution} />
      {preview.set_progress && (
        <h3 className="set-progress">
          {tf("pvSetProgress", {
            set: preview.set_name,
            current: preview.set_progress.current,
            required: preview.set_progress.required,
          })}
        </h3>
      )}
      {preview.bonuses.map((row) => (
        <ProgressRow key={`${row.kind}/${row.label}`} row={row} />
      ))}
    </div>
  );
}
