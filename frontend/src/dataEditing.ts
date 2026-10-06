import { useCallback, useState } from "react";

/**
 * "Enable data editing": a user preference that protects the catalogue from accidental changes. It
 * is not a password and not catalogue data. Off (the default), the Game Data Manager only audits
 * and views; on, it offers Drafts, Apply, Archive, Delete and Restore. The first activation shows
 * a warning that must be confirmed (`acknowledged` remembers it). Kept in the webview's local
 * storage, which lives in this profile's data folder; if storage is unavailable it is simply off.
 */
export interface DataEditing {
  enabled: boolean;
  acknowledged: boolean;
}
export const DATA_EDITING_KEY = "unlimitedNinja.gameData.editing";
const off: DataEditing = { enabled: false, acknowledged: false };

export function readDataEditing(): DataEditing {
  try {
    const raw = window.localStorage.getItem(DATA_EDITING_KEY);
    if (!raw) return off;
    const value = JSON.parse(raw) as Partial<DataEditing>;
    return {
      enabled: value.enabled === true,
      acknowledged: value.acknowledged === true,
    };
  } catch {
    return off;
  }
}
function writeDataEditing(value: DataEditing) {
  try {
    window.localStorage.setItem(DATA_EDITING_KEY, JSON.stringify(value));
  } catch {
    // Not remembered: it stays as set for this session.
  }
}
export function useDataEditing() {
  const [state, setState] = useState<DataEditing>(readDataEditing);
  const set = useCallback((next: DataEditing) => {
    writeDataEditing(next);
    setState(next);
  }, []);
  return {
    ...state,
    /** Turns editing on (the caller shows the first-activation warning while `acknowledged` is false). */
    enable: () => set({ enabled: true, acknowledged: true }),
    disable: () => set({ enabled: false, acknowledged: state.acknowledged }),
  };
}
