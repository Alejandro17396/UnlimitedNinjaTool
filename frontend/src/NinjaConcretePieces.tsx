import { uiText, displayLabel } from "./i18n/presentation";
import type {
  ConcreteBuildPresentation,
  ConcreteGear,
} from "./ninjaGeneratorApi";
import { DetailsPopover } from "./ItemDetailsPopover";
import { LoadoutPreview } from "./PiecePreview";
import { Media } from "./Media";
import { tf } from "./i18n";

/** Uses the shared Generator/Builder preview; all mechanical states come from the bound read model. */
function PieceTile({
  piece,
  previews,
  label,
}: {
  piece: ConcreteGear["slots"][number];
  previews: ConcreteGear["previews"];
  label: string;
}) {
  const selection = piece.selection;
  if (!selection)
    return (
      <li>
        {displayLabel(piece.slot_label)}
        {uiText(": Missing")}
      </li>
    );
  const name = selection.piece_name ?? piece.slot_label;
  const title = `${selection.set_name ?? uiText("Unknown set")} ${name}`;
  const preview = previews.find(
    (p) =>
      p.slot === piece.slot &&
      p.set_id === selection.set_id &&
      p.piece_id === selection.piece_id &&
      p.stage === selection.stage,
  );
  return (
    <li className="ng-piece-tile">
      <DetailsPopover
        label={`${label} · ${displayLabel(piece.slot_label)} · ${title} · ${selection.stage} — ${uiText("Loadout preview")}`}
        className="preview-trigger"
        panelClassName="builder-preview"
        panelSize={{ width: 440, height: 480 }}
        content={
          <LoadoutPreview
            preview={preview}
            current={{
              piece_id: selection.piece_id,
              stage: selection.stage,
              title,
            }}
          />
        }
      >
        <Media id={piece.asset_id} name={title} className="piece-image" />
      </DetailsPopover>
      <span className="generated-slot-text">
        <b>{displayLabel(piece.slot_label)}</b>
        {name !== piece.slot_label && <small>{name}</small>}
        <small>{selection.set_name ?? uiText("Unknown set")}</small>
        <span className="tag" title={selection.stage_label}>
          {selection.stage}
        </span>
      </span>
    </li>
  );
}

export function NinjaConcretePieces({
  presentation,
  number,
}: {
  presentation: ConcreteBuildPresentation;
  number: string;
}) {
  return (
    <div className="ng-concrete-pieces">
      <section aria-label={uiText("Concrete Equipment")}>
        <h3>{uiText("Equipment")}</h3>
        <ul className="generated-slots ng-equipment-pieces">
          {presentation.equipment.slots.map((piece) => (
            <PieceTile
              key={piece.slot}
              piece={piece}
              previews={presentation.equipment.previews}
              label={`${uiText("Concrete Build")} ${number} · ${uiText("Equipment")}`}
            />
          ))}
        </ul>
      </section>
      <section aria-label={uiText("Concrete Accessories")}>
        <h3>{uiText("Accessories")}</h3>
        <div className="variant-pairs ng-accessory-pieces">
          {presentation.pairs.map((pair) => (
            <div
              key={pair.family}
              role="group"
              aria-label={tf("abPairGroup", {
                family: displayLabel(pair.category ?? pair.family ?? ""),
              })}
              className={pair.active ? "pair-block active" : "pair-block"}
            >
              <header className="pair-heading">
                <h3>{displayLabel(pair.family ?? "")}</h3>
                <span className="pair-status">
                  {pair.active
                    ? tf("abPairActive", {
                        set: pair.set_name ?? "",
                        stage: pair.stage_label ?? "",
                      })
                    : tf("abPairInactive", { reason: pair.reason ?? "" })}
                </span>
              </header>
              <ul className="generated-slots">
                {presentation.accessories.slots
                  .filter((piece) => piece.pair_family === pair.family)
                  .map((piece) => (
                    <PieceTile
                      key={piece.slot}
                      piece={piece}
                      previews={presentation.accessories.previews}
                      label={`${uiText("Concrete Build")} ${number} · ${uiText("Accessories")}`}
                    />
                  ))}
              </ul>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
