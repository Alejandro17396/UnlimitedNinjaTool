import { displayLabel } from "./i18n/presentation";
import type { ReactNode } from "react";
import { t, tf } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";

export interface SlotPiece {
  title: string;
  imageId?: string | null;
  stage: string;
  stages: string[];
  stats: { label: string; value: string }[];
}

/** Compact loadout slot: empty placeholder, or the equipped piece with stage and Remove. */
export function LoadoutSlotCard({
  label,
  piece,
  onStage,
  onRemove,
  formatStage = (stage) => stage,
  preview,
  thumbnailOnly = false,
  warning,
}: {
  label: string;
  thumbnailOnly?: boolean;
  piece?: SlotPiece;
  onStage: (stage: string) => void;
  onRemove: () => void;
  /** Display text of a stage value (e.g. an unrecorded stage); the value itself is unchanged. */
  formatStage?: (stage: string) => string;
  /** Contextual preview opened from the image or placeholder (hover, click to pin). */
  preview?: ReactNode;
  /** Why this piece needs attention (for example an incompatible weapon); the piece is kept. */
  warning?: string;
}) {
  if (!piece) {
    if (thumbnailOnly)
      return (
        <span
          className="formation-thumb empty"
          role="img"
          aria-label={tf("slotEmpty", { slot: label })}
          title={tf("slotEmpty", { slot: label })}
        >
          –
        </span>
      );
    return (
      <div role="group" aria-label={label} className="slot-card empty">
        <p>{tf("slotEmpty", { slot: label })}</p>
      </div>
    );
  }
  const image = (
    <Media id={piece.imageId} name={piece.title} className="piece-image" />
  );
  const thumbnail = preview ? (
    <DetailsPopover
      label={tf("pvLoadoutLabel", { title: piece.title })}
      className="preview-trigger"
      panelClassName="builder-preview"
      panelSize={{ width: 440, height: 480 }}
      content={preview}
    >
      {image}
    </DetailsPopover>
  ) : (
    image
  );
  if (thumbnailOnly)
    return (
      <div className="formation-thumb" role="group" aria-label={label}>
        {thumbnail}
      </div>
    );
  return (
    <div
      role="group"
      aria-label={label}
      className={warning ? "slot-card needs-attention" : "slot-card"}
    >
      {thumbnail}
      <div className="slot-body">
        <span className="slot-label">{label}</span>
        <strong>{piece.title}</strong>
        {warning && <span className="slot-warning">{warning}</span>}
        {piece.stats.map((s) => (
          <span key={s.label} className="slot-stat">
            {displayLabel(s.label)}{" "}
            <b>{s.value.startsWith("-") ? s.value : `+${s.value}`}</b>
          </span>
        ))}
      </div>
      <div className="slot-actions">
        <select
          aria-label={tf("slotStage", { slot: label })}
          value={piece.stage}
          disabled={piece.stages.length < 2}
          onChange={(e) => onStage(e.target.value)}
        >
          {piece.stages.map((s) => (
            <option key={s} value={s}>
              {displayLabel(formatStage(s))}
            </option>
          ))}
        </select>
        <button
          aria-label={tf("slotRemoveLabel", { slot: label })}
          onClick={onRemove}
        >
          {t("slotRemove")}
        </button>
      </div>
    </div>
  );
}
