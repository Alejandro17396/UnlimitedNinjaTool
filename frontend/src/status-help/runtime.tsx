import { useEffect, useState, type ReactNode } from "react";
import { statusManagementApi, type StatusEntry } from "../statusManagementApi";
import { setCustomHelpDefinitions, type HelpDefinition } from "./recognition";
import { st as t } from "../statusManagementText";

export function removalText(policy: string | null): string {
  return policy === "CLEANSABLE"
    ? "Can be cleansed."
    : policy === "SPECIAL"
      ? "Special removal rules apply."
      : policy
        ? "Cannot be removed."
        : "Removal rules have not been confirmed.";
}
export function statusHelpDefinition(
  entry: Pick<
    StatusEntry,
    | "id"
    | "name"
    | "category"
    | "description"
    | "aliases"
    | "default_magnitude"
    | "removal_policy"
  > & { icon?: StatusEntry["icon"]; builtin_icon?: string | null },
): HelpDefinition {
  return {
    edited: true,
    id: entry.id,
    name: entry.name,
    category:
      entry.category === "BUFF"
        ? "Buff"
        : entry.category === "DEBUFF"
          ? "Debuff"
          : entry.category === "CONTROL"
            ? "Control"
            : entry.category,
    description: entry.description,
    aliases: [...new Set([entry.name, ...entry.aliases])],
    defaultMagnitude: entry.default_magnitude ?? undefined,
    removal: removalText(entry.removal_policy),
    recognition: "named",
    iconVariants: [],
    evidence: [],
    iconAssetId: entry.icon?.id,
    icon: entry.builtin_icon ?? undefined,
  };
}
const refreshEvent = "status-help-catalogue-changed";
export function refreshStatusHelp() {
  window.dispatchEvent(new Event(refreshEvent));
}

/** Read catalogue help once before rendering, and refresh after every GDM write/restore. */
export function RuntimeStatusHelp({ children }: { children: ReactNode }) {
  const [ready, setReady] = useState(false);
  const [error, setError] = useState("");
  const [retry, setRetry] = useState(0);
  useEffect(() => {
    let live = true;
    let generation = 0;
    const load = async () => {
      const current = ++generation;
      try {
        const entries = await statusManagementApi.list();
        if (!live || current !== generation) return;
        setCustomHelpDefinitions(
          entries.filter((e) => e.custom || e.edited).map(statusHelpDefinition),
        );
        setError("");
        setReady(true);
      } catch (e) {
        if (live && current === generation) setError(String(e));
      }
    };
    void load();
    window.addEventListener(refreshEvent, load);
    return () => {
      live = false;
      window.removeEventListener(refreshEvent, load);
    };
  }, [retry]);
  return (
    <>
      {error && (
        <div role="alert" className="error">
          <p>
            {t("stLoadError")} {error}
          </p>
          <button onClick={() => setRetry((v) => v + 1)}>{t("stRetry")}</button>
        </div>
      )}
      {ready ? children : !error && <p role="status">{t("stLoading")}</p>}
    </>
  );
}
