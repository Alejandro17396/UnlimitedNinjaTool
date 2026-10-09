import { useEffect, useState, type ComponentProps } from "react";
import { GuidedDiscovery } from "./GuidedDiscovery";
import { MechanicalDiscovery } from "./MechanicalDiscovery";
import { controlText } from "./ControlDiscovery";

export function DiscoveryEvaluation(
  props: ComponentProps<typeof GuidedDiscovery>,
) {
  const [model, setModel] = useState("MECHANICAL");
  const ninja = props.session.kind === "NINJA";
  const [visitedNinjas, setVisitedNinjas] = useState(ninja);
  useEffect(() => {
    if (ninja) setVisitedNinjas(true);
  }, [ninja]);
  return (
    <div className="mechanical-review">
      <div className="discovery-navigation">
        <fieldset className="gd-choice">
          <legend>Show</legend>
          <div
            className="gd-segmented"
            role="radiogroup"
            aria-label="Entity kind"
          >
            {(["NINJA", "EQUIPMENT", "ACCESSORY"] as const).map((kind) => (
              <button
                key={kind}
                type="button"
                role="radio"
                aria-checked={props.session.kind === kind}
                onClick={() => props.update({ kind, page: 0, selected: null })}
              >
                {kind === "NINJA"
                  ? "Ninjas"
                  : kind === "EQUIPMENT"
                    ? "Equipment"
                    : "Accessories"}
              </button>
            ))}
          </div>
        </fieldset>
        <fieldset className="gd-choice">
          <legend>Evaluation</legend>
          <div className="gd-segmented">
            <button
              type="button"
              disabled={!ninja}
              aria-pressed={ninja && model === "MECHANICAL"}
              onClick={() => setModel("MECHANICAL")}
            >
              Mechanical Impact
            </button>
            <button
              type="button"
              aria-pressed={!ninja || model === "CURRENT"}
              onClick={() => {
                if (ninja) setModel("CURRENT");
              }}
            >
              Current Profiles
            </button>
          </div>
        </fieldset>
        <p className="muted discovery-model-note">
          {ninja
            ? controlText(
                "Mechanical Impact: five independent profiles. CC bands use adaptive MAX catalogue references.",
                "Mechanical Impact: cinco perfiles independientes. Las bandas de CC utilizan referencias adaptativas del catálogo MAX.",
              )
            : "Equipment and Accessories use Current Profiles. Your Ninja evaluation and filters are retained."}
        </p>
      </div>
      <div
        className="discovery-band-legend"
        aria-label="Band order, lowest to highest"
      >
        <small>Band order:</small>
        {(
          ["Minor", "Moderate", "High", "Very High", "Exceptional"] as const
        ).map((band, i) => (
          <span
            key={band}
            className={`gd-band gd-band-${band.toLowerCase().replace(" ", "_")}`}
            title={`${i + 1} of 5 — ${band}`}
          >
            {i + 1} · {band}
          </span>
        ))}
      </div>
      {(visitedNinjas || ninja) && (
        <div
          className="mechanical-content"
          hidden={!ninja || model !== "MECHANICAL"}
        >
          <MechanicalDiscovery {...props} />
        </div>
      )}
      {(!ninja || model === "CURRENT") && (
        <GuidedDiscovery {...props} hideKind />
      )}
    </div>
  );
}
