import { useUiTextState } from "./i18n";
import { useCallback, useEffect, useRef, useState } from "react";
import { errorMessage } from "./api";

/**
 * Loads what a builder's Library is made of (its options command) once per attempt. Shared by the
 * standalone builders and by the Ninja Builder's editors so that none of them repeats the effect.
 * `retry` starts a new attempt and clears the previous data, as the standalone builders always did.
 *
 * `key` names the inputs of the load (a Generator's Candidate Source). When it changes the options
 * are asked for again and the previous ones stay on screen until the new ones arrive (`loading`
 * says so), so the form around them is not torn down by a change of source. If the new load fails,
 * `error` is set; the data kept is then only what was last known, and whoever reads `error` must
 * not treat it as the answer for the new key.
 */
export function useBuilderOptions<R>(load: () => Promise<R>, key = "") {
  const [data, setData] = useState<R>();
  const [loadedKey, setLoadedKey] = useState<string>();
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  const loader = useRef(load);
  loader.current = load;
  const previousAttempt = useRef(attempt);
  useEffect(() => {
    let current = true;
    setError("");
    if (previousAttempt.current !== attempt) {
      previousAttempt.current = attempt;
      setData(undefined);
      setLoadedKey(undefined);
    }
    loader
      .current()
      .then((r) => {
        if (!current) return;
        setData(r);
        setLoadedKey(key);
      })
      .catch((e) => {
        if (current) setError(() => errorMessage(e));
      });
    return () => {
      current = false;
    };
  }, [attempt, key]);
  const retry = useCallback(() => setAttempt((a) => a + 1), []);
  return { data, error, retry, loading: !error && loadedKey !== key };
}
