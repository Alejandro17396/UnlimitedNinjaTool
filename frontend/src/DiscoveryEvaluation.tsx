import { useState, type ComponentProps } from "react";
import type { GuidedDiscovery } from "./GuidedDiscovery";
import { MechanicalDiscovery } from "./MechanicalDiscovery";
import { GearDiscovery } from "./GearDiscovery";
import { MechanicalBand } from "./MechanicalBand";
import { controlText as x } from "./ControlDiscovery";
import { useLocale } from "./i18n";

export function DiscoveryEvaluation(
  props: ComponentProps<typeof GuidedDiscovery>,
) {
  useLocale();
  const kind = props.session.kind;
  const [visited, setVisited] = useState([kind]);
  function show(next: typeof kind) {
    setVisited((old) => (old.includes(next) ? old : [...old, next]));
    props.update({ kind: next, page: 0, selected: null });
  }
  return (
    <div className="mechanical-review">
      <div className="discovery-navigation">
        <fieldset className="gd-choice">
          <legend>{x("Show", "Mostrar")}</legend>
          <div
            className="gd-segmented"
            role="radiogroup"
            aria-label={x("Entity kind", "Tipo de entidad")}
          >
            {(["NINJA", "EQUIPMENT", "ACCESSORY"] as const).map((k) => (
              <button
                key={k}
                type="button"
                role="radio"
                aria-checked={kind === k}
                onClick={() => show(k)}
              >
                {k === "NINJA"
                  ? "Ninjas"
                  : k === "EQUIPMENT"
                    ? x("Equipment", "Equipos")
                    : x("Accessories", "Accesorios")}
              </button>
            ))}
          </div>
        </fieldset>
      </div>
      <div
        className="discovery-band-legend"
        aria-label={x(
          "Band order, lowest to highest",
          "Valoraciones, de menor a mayor",
        )}
      >
        <small>{x("Band order:", "Valoraciones:")}</small>
        {(
          ["MINOR", "MODERATE", "HIGH", "VERY_HIGH", "EXCEPTIONAL"] as const
        ).map((b) => (
          <MechanicalBand key={b} band={b} />
        ))}
      </div>
      {(visited.includes("NINJA") || kind === "NINJA") && (
        <div className="mechanical-content" hidden={kind !== "NINJA"}>
          <MechanicalDiscovery {...props} />
        </div>
      )}
      {(["EQUIPMENT", "ACCESSORY"] as const).map(
        (k) =>
          (visited.includes(k) || kind === k) && (
            <div className="mechanical-content" hidden={kind !== k} key={k}>
              <GearDiscovery {...props} kind={k} active={kind === k} />
            </div>
          ),
      )}
    </div>
  );
}
