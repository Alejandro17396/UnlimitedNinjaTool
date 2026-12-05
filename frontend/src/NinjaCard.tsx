import { displayLabel } from "./i18n/presentation";
import type { RefObject } from "react";
import type {
  NatureCode,
  NinjaAttribute,
  NinjaOptions,
  NinjaProfile,
} from "./api";
import { t, tf } from "./i18n";
import { Media } from "./Media";

const number = new Intl.NumberFormat("en-US");
export const attributeText = (a: Pick<NinjaAttribute, "value">) =>
  a.value === null ? t("nbNotRecorded") : number.format(a.value);

/**
 * The selected Ninja, always recognisable: portrait, identity, registered attributes with their
 * growth, and the two choices that belong to the build (Nature and Awakening). Everything shown
 * is what the catalogue records or what Rust answered; no attribute is combined with anything.
 */
export function NinjaCard({
  profile,
  options,
  natureSelectors,
  inFormation = false,
  changeLabel,
  changeRef,
  detailsRef,
  onNature,
  onAwakening,
  onChange,
  onDetails,
}: {
  profile: NinjaProfile;
  /** Absent while Rust is still answering for this Ninja. */
  options: NinjaOptions | undefined;
  /** Resolved effects that select by Nature, from the last evaluation (unknown before it). */
  natureSelectors: number | undefined;
  /**
   * Inside a Formation the Ninja's own effects are not the only ones that can select it by Nature:
   * an ally's effect or gear may, so having none of its own never means that Nature changes nothing.
   */
  inFormation?: boolean;
  /** The text of the button that changes the Ninja (a Formation calls it Replace). */
  changeLabel?: string;
  changeRef: RefObject<HTMLButtonElement | null>;
  detailsRef: RefObject<HTMLButtonElement | null>;
  onNature: (nature: NatureCode) => void;
  onAwakening: (stage: string) => void;
  onChange: () => void;
  onDetails: () => void;
}) {
  const known = options?.awakening_stages.some(
    (s) => s.stage === profile.awakening_stage,
  );
  const attributes = (
    <dl className="ninja-attributes" aria-label={t("nbAttributes")}>
      {(options?.attributes ?? []).map((a) => (
        <div key={a.code}>
          <dt>{displayLabel(a.label)}</dt>
          <dd>
            {attributeText(a)}
            {a.growth !== null && (
              <small>{tf("nbGrowth", { value: a.growth })}</small>
            )}
          </dd>
        </div>
      ))}
    </dl>
  );
  return (
    <section className="ninja-card" aria-label={t("nbSelected")}>
      <Media
        id={options?.portrait_id}
        name={options?.name ?? profile.character_id}
        className="ninja-portrait"
      />
      <div className="ninja-identity">
        <span className="eyebrow">{t("nbNinja")}</span>
        <h2>{options?.name ?? t("nbLoadingNinja")}</h2>
        {options && (
          <p className="muted">
            {[
              displayLabel(options.role.label),
              options.combat_type
                ? displayLabel(options.combat_type.label)
                : undefined,
              options.rating,
            ]
              .filter(Boolean)
              .join(" · ")}
          </p>
        )}
        <div className="ninja-actions">
          <button ref={changeRef} onClick={onChange}>
            {changeLabel ?? t("nbChangeNinja")}
          </button>
          <button ref={detailsRef} disabled={!options} onClick={onDetails}>
            {t("nbDetails")}
          </button>
        </div>
      </div>
      <details className="wb-attributes">
        <summary>{t("nbAttributes")}</summary>
        {attributes}
      </details>
      <div className="ninja-choices">
        <label>
          {t("nbNature")}
          <select
            value={profile.nature}
            disabled={!options}
            onChange={(e) => onNature(e.target.value as NatureCode)}
          >
            {(
              options?.natures ?? [
                { code: profile.nature, label: profile.nature },
              ]
            ).map((n) => (
              <option key={n.code} value={n.code}>
                {displayLabel(n.label)}
              </option>
            ))}
          </select>
        </label>
        {natureSelectors !== undefined && (
          <small className="muted">
            {natureSelectors === 0
              ? t(inFormation ? "fbNatureNoOwnEffect" : "nbNatureNoEffect")
              : tf(
                  natureSelectors === 1
                    ? "nbNatureEffectsOne"
                    : "nbNatureEffects",
                  {
                    count: natureSelectors,
                  },
                )}
          </small>
        )}
        <label>
          {t("nbAwakening")}
          <select
            value={profile.awakening_stage}
            disabled={!options}
            onChange={(e) => onAwakening(e.target.value)}
          >
            {(options?.awakening_stages ?? []).map((s) => (
              <option key={s.stage} value={s.stage}>
                {displayLabel(s.label)}
              </option>
            ))}
            {options && !known && (
              <option value={profile.awakening_stage}>
                {tf("nbAwakeningUnavailable", {
                  stage: profile.awakening_stage,
                })}
              </option>
            )}
            {!options && (
              <option value={profile.awakening_stage}>
                {profile.awakening_stage}
              </option>
            )}
          </select>
        </label>
      </div>
    </section>
  );
}
