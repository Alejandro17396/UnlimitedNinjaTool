import { t, tf } from "./i18n";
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
}: {
  label: string;
  piece?: SlotPiece;
  onStage: (stage: string) => void;
  onRemove: () => void;
  /** Display text of a stage value (e.g. an unrecorded stage); the value itself is unchanged. */
  formatStage?: (stage: string) => string;
}) {
  if (!piece) {
    return (
      <div role="group" aria-label={label} className="slot-card empty">
        <p>{tf("slotEmpty", { slot: label })}</p>
      </div>
    );
  }
  return (
    <div role="group" aria-label={label} className="slot-card">
      <Media id={piece.imageId} name={piece.title} className="piece-image" />
      <div className="slot-body">
        <span className="slot-label">{label}</span>
        <strong>{piece.title}</strong>
        {piece.stats.map((s) => (
          <span key={s.label} className="slot-stat">
            {s.label} <b>{s.value.startsWith("-") ? s.value : `+${s.value}`}</b>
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
              {formatStage(s)}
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
