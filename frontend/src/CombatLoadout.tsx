import { useState } from "react";
import type { FormationMemberResult, PiecePreview } from "./api";
import { t, tf } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { DetailsPopover, BonusText } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { LoadoutPreview } from "./PiecePreview";

function EquippedItems({ pieces }: { pieces: PiecePreview[] }) {
  const [slot, setSlot] = useState<string>();
  const piece = pieces.find((p) => p.slot === slot) ?? pieces[0];
  if (!piece) return <p>{t("battleNone")}</p>;
  const active = piece.bonuses.filter(
    (row) => row.state === "ACTIVE" && row.active,
  );
  return (
    <>
      <div className="combat-items">
        {pieces.map((p) => (
          <span
            key={p.slot}
            className={p === piece ? "selected" : undefined}
            onMouseEnter={() => setSlot(p.slot)}
            onFocus={() => setSlot(p.slot)}
            onClick={() => setSlot(p.slot)}
          >
            <DetailsPopover
              label={tf("pvLoadoutLabel", { title: p.name })}
              className="preview-trigger"
              panelClassName="builder-preview"
              panelSize={{ width: 440, height: 480 }}
              content={
                <LoadoutPreview
                  preview={p}
                  current={{
                    piece_id: p.piece_id,
                    stage: p.stage,
                    title: p.name,
                  }}
                />
              }
            >
              <Media id={p.asset_id} name={p.name} className="piece-image" />
            </DetailsPopover>
          </span>
        ))}
      </div>
      <div className="combat-piece-detail" key={piece.slot}>
        <strong>{piece.name}</strong>{" "}
        <span className="tag">{piece.stage_label}</span>
        <small>
          {piece.set_name} · {displayLabel(piece.slot)}
        </small>
        {piece.contribution.map((f) => (
          <span key={f.label}>
            {displayLabel(f.label)}{" "}
            <b>{f.value.startsWith("-") ? f.value : "+" + f.value}</b>
          </span>
        ))}
        {active.length > 0 && (
          <details>
            <summary>{t("battleActiveSet")}</summary>
            {active.map((row) => (
              <details key={row.kind + row.label}>
                <summary>
                  {row.label} · {row.effective_stage_label}
                </summary>
                {row.active && <BonusText bonus={row.active} />}
              </details>
            ))}
          </details>
        )}
      </div>
    </>
  );
}

export function CombatLoadout({ build }: { build?: FormationMemberResult }) {
  const [kind, setKind] = useState<"equipment" | "accessories">("equipment");
  return (
    <>
      <div className="combat-tabs combat-gear-tabs">
        {(["equipment", "accessories"] as const).map((k) => (
          <button key={k} aria-pressed={kind === k} onClick={() => setKind(k)}>
            {t(k === "equipment" ? "Equipment" : "Accessories")}
          </button>
        ))}
      </div>
      {build && (
        <EquippedItems
          key={build.member_id + kind}
          pieces={build[kind].previews}
        />
      )}
    </>
  );
}
