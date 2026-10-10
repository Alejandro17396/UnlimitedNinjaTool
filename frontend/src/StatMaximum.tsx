import {
  engineText,
  contributionLabel,
  scopeLabel as displayScope,
} from "./i18n/engine-presentation";
import { displayLabel } from "./i18n/presentation";
import { useEffect, useRef, useState } from "react";
import {
  errorMessage,
  type BuildCommon,
  type MaximumResult,
  type MaximumStatus,
  type SingleStatObjective,
  type EquipmentLoadout,
  type AccessoryLoadout,
} from "./api";
import { ConfirmDialog } from "./SavedDialogs";
import { occupiedCount, sameSelections } from "./SavedLoadouts";
import {
  t,
  tf,
  type MessageKey,
  resolveUiText,
  type UiText,
  useLocale,
} from "./i18n";

type Loadout = EquipmentLoadout | AccessoryLoadout;
type Evaluation = BuildCommon & {
  equipped: {
    piece_id: string;
    set_name: string;
    name: string;
    stage: string;
  }[];
};
const statusText: Record<Exclude<MaximumStatus, "EXACT">, MessageKey> = {
  NO_VALID_LOADOUT: "maximumNoLoadout",
  NO_COMPATIBLE_CONTRIBUTION: "maximumNoContribution",
  UNSUPPORTED_OBJECTIVE: "maximumUnsupported",
  WORK_LIMIT_EXCEEDED: "maximumLimit",
};

/** A deliberately small, explicit calculation. Identity excludes thresholds and ALL/ANY.
 * Comparator is part of identity only when it defines Accessories relevance.
 * Each Generator mounts a new instance on objective/pool/scope changes, so neither completed
 * answers nor in-flight answers can survive scope changes. No calculation runs on mount. */
export function StatMaximum<L extends Loadout, B extends Evaluation, S>({
  objective,
  label,
  kindLabel,
  scopeLabel,
  calculate,
  builderDraft,
  onOpenInBuilder,
  disabled = false,
}: {
  objective: SingleStatObjective;
  label: string;
  kindLabel: string;
  scopeLabel: string;
  calculate: () => Promise<MaximumResult<L, B, S>>;
  builderDraft: L;
  onOpenInBuilder: (loadout: L) => void;
  disabled?: boolean;
}) {
  useLocale();
  const [state, setState] = useState<{
    busy: boolean;
    result?: MaximumResult<L, B, S>;
    error?: UiText;
  }>();
  const [open, setOpen] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const mounted = useRef(true);
  const attempt = useRef(0);
  const trigger = useRef<HTMLButtonElement>(null);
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
  function apply() {
    if (!state?.result?.witness) return;
    const copy = JSON.parse(JSON.stringify(state.result.witness.loadout)) as L;
    setConfirm(false);
    onOpenInBuilder(copy);
  }
  const result = state?.result;
  return (
    <>
      <button
        ref={trigger}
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
          className="stat-maximum"
          aria-label={t("maximumPanel")}
          data-objective={`${objective.stat_id}|${objective.kind_id}`}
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
            {displayScope(
              result
                ? `${result.pool.label} · ${result.scope_label}`
                : scopeLabel,
            )}
          </p>
          <p className="muted">{t("maximumHint")}</p>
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
                  {tf("maximumValue", { value: result.maximum_text ?? "" })}
                </p>
                {result.witness && (
                  <>
                    <details>
                      <summary>{t("maximumWitness")}</summary>
                      <ul>
                        {result.witness.evaluation.equipped.map((p) => (
                          <li key={p.piece_id}>
                            {p.name} · {p.set_name} · {p.stage}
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
                      onClick={() => {
                        const loadout = result.witness!.loadout;
                        if (
                          occupiedCount(builderDraft) &&
                          !sameSelections(builderDraft, loadout)
                        )
                          setConfirm(true);
                        else apply();
                      }}
                    >
                      {t("maximumOpenBuilder")}
                    </button>
                  </>
                )}
              </>
            ) : (
              <>
                <p role="status">{t(statusText[result.status])}</p>
                {result.reason && (
                  <p className="muted">{engineText(result.reason)}</p>
                )}
              </>
            ))}
          {confirm && (
            <ConfirmDialog
              title={t("maximumReplaceTitle")}
              body={t("maximumReplaceMessage")}
              confirm={t("maximumOpenBuilder")}
              busy={false}
              error=""
              onConfirm={apply}
              onCancel={() => setConfirm(false)}
              restore={trigger}
            />
          )}
        </section>
      )}
    </>
  );
}
