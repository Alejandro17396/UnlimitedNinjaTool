import {
  createContext,
  useContext,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import type { SelectionSnapshot } from "./comparisonApi";
import type { Scope } from "./playerScenarioSummary";
import type { StatTheme } from "./playerStatThemes";

export type TableMode = "individual" | "accumulated";
function defaults(formation = false) {
  return {
    mode: (formation ? "accumulated" : "individual") as TableMode,
    scope: "ALL" as Scope,
    theme: "all" as StatTheme,
    only: false,
    potential: false,
    damageLayers: false,
    layersOnly: false,
    hidden: {} as Record<string, ReadonlySet<string>>,
  };
}
function useSettings(pair: string, owners: string[], formation: boolean) {
  const [state, setState] = useState(() => ({ pair, ...defaults(formation) }));
  if (state.pair !== pair) setState({ pair, ...defaults(formation) });
  const update = (values: Partial<ReturnType<typeof defaults>>) =>
    setState((previous) => ({ ...previous, ...values }));
  return { state, update, owners };
}
const Context = createContext<ReturnType<typeof useSettings> | null>(null);
export function PlayerTableSession({
  a,
  b,
  revision,
  children,
}: {
  a: SelectionSnapshot | null;
  b: SelectionSnapshot | null;
  revision: number;
  children: ReactNode;
}) {
  // The same two captures can trade sides. A new capture or catalogue starts a new view.
  const { pair, owners } = useMemo(() => {
    const left = JSON.stringify(a),
      right = JSON.stringify(b);
    return {
      pair: JSON.stringify([revision, [left, right].sort()]),
      owners:
        left === right
          ? ["same", "same"]
          : left < right
            ? ["first", "second"]
            : ["second", "first"],
    };
  }, [a, b, revision]);
  const settings = useSettings(
    pair,
    owners,
    (a ?? b)?.recipe.type === "FORMATION_BUILD",
  );
  return <Context.Provider value={settings}>{children}</Context.Provider>;
}
export function usePlayerTableSettings() {
  const settings = useContext(Context);
  if (!settings)
    throw new Error("PlayerComparison requires PlayerTableSession");
  return settings;
}
