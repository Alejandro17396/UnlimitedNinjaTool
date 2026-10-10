import { resolveUiText, type UiText } from "./i18n";
import { useCallback, useEffect, useRef, useState } from "react";
import { errorMessage } from "./api";

/**
 * Asks Rust to evaluate a loadout whenever it changes. Only the newest request may
 * publish; the previous result stays visible (`pending`) until it is replaced, while an
 * error clears it. Pass `undefined` to defer evaluation (and to drop the previous result). Reusable by other builders.
 */
export function useEvaluation<L, R>(
  input: L | undefined,
  evaluate: (input: L) => Promise<R>,
) {
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<{
    input: L;
    result?: R;
    error?: UiText;
  }>();
  const call = useRef(evaluate);
  call.current = evaluate;
  useEffect(() => {
    if (input === undefined) {
      setState(undefined);
      return;
    }
    let current = true;
    call
      .current(input)
      .then((result) => {
        if (current) setState({ input, result });
      })
      .catch((e) => {
        if (current) setState({ input, error: () => errorMessage(e) });
      });
    return () => {
      current = false;
    };
  }, [input, attempt]);
  const retry = useCallback(() => {
    setState(undefined);
    setAttempt((a) => a + 1);
  }, []);
  return {
    result: state?.error === undefined ? state?.result : undefined,
    error:
      state?.input === input && state?.error !== undefined
        ? resolveUiText(state.error)
        : undefined,
    pending: input !== undefined && state?.input !== input,
    retry,
  };
}
