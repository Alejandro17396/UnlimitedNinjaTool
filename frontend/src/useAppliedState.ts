import { useState } from "react";

/**
 * Where a filter keeps its applied query. By default it is the hook's own state (a Builder's
 * filter lasts as long as the Builder is mounted). A caller that wants the filter to survive
 * navigation passes the owning state instead; the query is plain serializable data either way.
 */
export interface Persisted<T> {
  value: T | undefined;
  set: (next: T | undefined) => void;
}
export function useAppliedState<T>(
  persist?: Persisted<T>,
): [T | undefined, (next: T | undefined) => void] {
  const [local, setLocal] = useState<T>();
  return persist ? [persist.value, persist.set] : [local, setLocal];
}
