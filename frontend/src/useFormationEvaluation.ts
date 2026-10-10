import { resolveUiText, type UiText } from "./i18n";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  errorMessage,
  formationApi,
  type FormationEvaluation,
  type ManualFormation,
} from "./api";
import { mechanicalKey, occupied } from "./formationSession";

/**
 * Asks Rust to evaluate the WHOLE Formation whenever something mechanical changes: a member's
 * Nature, Awakening, gear or loadout, or a member added, removed, replaced or loaded. The input is
 * `mechanicalKey`, so selecting a member, changing a tab, opening a chooser, renaming, saving or
 * reordering never evaluates anything. Each request remembers the document epoch and the key it was
 * made for, and only a request that is still current may publish.
 *
 * The result of an older configuration stays visible while the new one is computed, but only for a
 * member that is still the same instance (`member_id`): a member that was just added or replaced
 * has no entry in it, so it can never show the result of the member it replaced. `pending` says the
 * published result is not current.
 */
export function useFormationEvaluation(
  formation: ManualFormation,
  epoch: number,
  evaluate: (
    formation: ManualFormation,
  ) => Promise<FormationEvaluation> = formationApi.evaluate,
) {
  const key = mechanicalKey(formation);
  const empty = occupied(formation) === 0;
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<{
    epoch: number;
    key: string;
    result?: FormationEvaluation;
    error?: UiText;
  }>();
  const latest = useRef(formation);
  latest.current = formation;
  const call = useRef(evaluate);
  call.current = evaluate;
  useEffect(() => {
    if (empty) {
      setState(undefined);
      return;
    }
    let current = true;
    call
      .current(latest.current)
      .then((result) => {
        if (current) setState({ epoch, key, result });
      })
      .catch((e) => {
        if (current) setState({ epoch, key, error: () => errorMessage(e) });
      });
    return () => {
      current = false;
    };
  }, [epoch, key, empty, attempt]);
  const retry = useCallback(() => {
    setState(undefined);
    setAttempt((a) => a + 1);
  }, []);
  const mine = state?.epoch === epoch;
  const fresh = mine && state?.key === key;
  return {
    // Never a result of another document.
    result: mine && state?.error === undefined ? state?.result : undefined,
    error:
      fresh && state?.error !== undefined
        ? resolveUiText(state.error)
        : undefined,
    pending: !empty && !fresh,
    retry,
  };
}
