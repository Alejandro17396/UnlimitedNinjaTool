import { useCallback, useEffect, useRef, useState } from "react";
import { errorMessage } from "./api";

/**
 * Loads what a builder's Library is made of (its options command) once per attempt. Shared by the
 * standalone builders and by the Ninja Builder's editors so that none of them repeats the effect.
 * `retry` starts a new attempt and clears the previous data, as the standalone builders always did.
 */
export function useBuilderOptions<R>(load: () => Promise<R>) {
  const [data, setData] = useState<R>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const loader = useRef(load);
  loader.current = load;
  useEffect(() => {
    let current = true;
    setError("");
    setData(undefined);
    loader
      .current()
      .then((r) => {
        if (current) setData(r);
      })
      .catch((e) => {
        if (current) setError(errorMessage(e));
      });
    return () => {
      current = false;
    };
  }, [attempt]);
  const retry = useCallback(() => setAttempt((a) => a + 1), []);
  return { data, error, retry };
}
