import {
  engineText,
  contributionLabel,
  scopeLabel as displayScope,
} from "./i18n/engine-presentation";
import { displayLabel } from "./i18n/presentation";
import { useEffect, useRef, useState } from "react";
import { errorMessage, type MaximumStatus, type NinjaBuildDraft } from "./api";
import type { NinjaMaximumResult } from "./ninjaGeneratorApi";
import {
  t,
  tf,
  type MessageKey,
  resolveUiText,
  type UiText,
  useLocale,
} from "./i18n";

const statusText: Record<Exclude<MaximumStatus, "EXACT">, MessageKey> = {
  NO_VALID_LOADOUT: "nmNoBuild",
  NO_COMPATIBLE_CONTRIBUTION: "maximumNoContribution",
  UNSUPPORTED_OBJECTIVE: "maximumUnsupported",
  WORK_LIMIT_EXCEEDED: "maximumLimit",
};

/**
 * Find maximum for the Ninja Generator: the exact maximum of ONE stat over the candidates the form
 * selects (Ninjas, Awakenings, Natures, opponent, Equipment and Accessory pools and scopes). It is
 * the form WITHOUT its requirements: thresholds, ALL/ANY and the other criteria are not applied,
 * because the point is to learn the range before choosing thresholds. Nothing is written back, the
 * Generate results are untouched, and it only runs when asked. The owner remounts it (a new `key`)
 * whenever anything the result depends on changes, so neither a finished answer nor an in-flight
 * one can outlive its universe. Rust certifies the value (EXACT) or says why it cannot.
 */
export function NinjaMaximum({
  label,
  kindLabel,
  calculate,
  ninjaName,
  onOpenInBuilder,
  disabled = false,
}: {
  label: string;
  kindLabel: string;
  calculate: () => Promise<NinjaMaximumResult>;
  /** The name of a Ninja identity, for the witness. */
  ninjaName: (id: string) => string;
  /** Receives the witness; the owner asks before replacing a different Builder draft. */
  onOpenInBuilder: (build: NinjaBuildDraft) => void;
  disabled?: boolean;
}) {
  useLocale();
  const [state, setState] = useState<{
    busy: boolean;
    result?: NinjaMaximumResult;
    error?: UiText;
  }>();
  const [open, setOpen] = useState(false);
  const mounted = useRef(true);
  const attempt = useRef(0);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      attempt.current++;
    };
  }, []);
  async function find() {
    const number = ++attempt.current;
    setOpen(true);
    setState({ busy: true });
    try {
      const result = await calculate();
      if (mounted.current && number === attempt.current)
        setState({ busy: false, result });
    } catch (error) {
      if (mounted.current && number === attempt.current)
        setState({ busy: false, error: () => errorMessage(error) });
    }
  }
  const result = state?.result;
  const witness = result?.witness;
  return (
    <>
      <button
        type="button"
        className="maximum-trigger"
        aria-label={tf("maximumFindFor", {
          stat: displayLabel(label),
          kind: displayLabel(kindLabel),
        })}
        aria-expanded={open}
        disabled={disabled || state?.busy}
        onClick={() => void find()}
      >
        {t("maximumFind")}
      </button>
      {open && (
        <section
          className="stat-maximum ninja-maximum"
          aria-label={t("maximumPanel")}
        >
          <header>
            <strong>
              {displayLabel(label)} · {displayLabel(kindLabel)}
            </strong>
            <button type="button" onClick={() => setOpen(false)}>
              {t("maximumHide")}
            </button>
          </header>
          <p className="muted">
            {result ? displayScope(result.scope_label) : ""}
          </p>
          <p className="muted">{t("nmHint")}</p>
          {state?.busy && <p role="status">{t("maximumCalculating")}</p>}
          {state?.error && (
            <p className="error" role="alert">
              {engineText(resolveUiText(state.error))}
            </p>
          )}
          {result &&
            (result.status === "EXACT" ? (
              <>
                <p className="maximum-value">
                  {tf("nmValue", { value: result.maximum_text ?? "" })}
                </p>
                <p className="muted" data-testid="ninja-maximum-universe">
                  {tf("nmUniverse", {
                    ninjas: result.universe.ninjas,
                    contexts: result.universe.contexts,
                  })}
                </p>
                {result.breakdown && (
                  <p data-testid="ninja-maximum-breakdown">
                    {tf("nmBreakdown", {
                      ninja: result.breakdown.ninja,
                      equipment: result.breakdown.equipment,
                      accessories: result.breakdown.accessories,
                    })}
                  </p>
                )}
                {result.relevance_basis === "OBJECTIVE" && (
                  <p className="muted">{t("nmRelevanceObjective")}</p>
                )}
                {witness && (
                  <>
                    <p data-testid="ninja-maximum-witness">
                      {tf("nmWitness", {
                        ninja: ninjaName(witness.build.profile.character_id),
                        awakening: witness.build.profile.awakening_stage,
                        nature: witness.build.profile.nature,
                      })}
                    </p>
                    <details>
                      <summary>{t("maximumWitness")}</summary>
                      <ul>
                        {[
                          ...witness.evaluation.equipment.slots,
                          ...witness.evaluation.accessories.slots,
                        ].map((slot) => (
                          <li key={slot.slot}>
                            {displayLabel(slot.slot_label)}:{" "}
                            {slot.selection
                              ? `${slot.selection.piece_name ?? slot.selection.piece_id} · ${
                                  slot.selection.set_name ?? ""
                                } · ${slot.selection.stage_label}`
                              : "—"}
                          </li>
                        ))}
                      </ul>
                    </details>
                    <details>
                      <summary>{t("maximumContributions")}</summary>
                      <ul>
                        {result.contributions.map((p, i) => (
                          <li key={i}>
                            {contributionLabel(p.label)} ·{" "}
                            {displayLabel(p.stat)}: {engineText(p.value)}
                          </li>
                        ))}
                      </ul>
                    </details>
                    <button
                      type="button"
                      onClick={() =>
                        onOpenInBuilder(
                          JSON.parse(
                            JSON.stringify(witness.build),
                          ) as NinjaBuildDraft,
                        )
                      }
                    >
                      {t("nmOpenBuilder")}
                    </button>
                  </>
                )}
                <p className="muted">{t("nmPrecision")}</p>
              </>
            ) : (
              <>
                <p role="status">{t(statusText[result.status])}</p>
                {result.reason && (
                  <p className="muted">{engineText(result.reason)}</p>
                )}
              </>
            ))}
        </section>
      )}
    </>
  );
}
