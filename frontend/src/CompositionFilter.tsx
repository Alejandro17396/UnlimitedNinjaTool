import { useEffect, useRef, useState } from "react";
import { t, tf } from "./i18n";

/**
 * Compositions searched by default: the usual ways of spreading six pieces over sets. Every other
 * composition Rust offers stays reachable under "Advanced compositions". This is only a way to
 * choose; the query still carries the concrete compositions that end up selected.
 */
export const STANDARD_COMPOSITIONS = ["6", "4+2", "2+2+2"];

interface Offered {
  parts: number[];
  label: string;
}
const keyOf = (c: Offered) => c.parts.join("+");

export function CompositionFilter({
  offered,
  selected,
  onChange,
}: {
  offered: Offered[];
  /** Selected compositions as `2+2+2`. */
  selected: string[];
  onChange: (selected: string[]) => void;
}) {
  const standard = offered.filter((c) =>
    STANDARD_COMPOSITIONS.includes(keyOf(c)),
  );
  const advanced = offered.filter(
    (c) => !STANDARD_COMPOSITIONS.includes(keyOf(c)),
  );
  const standardKeys = standard.map(keyOf);
  const chosenStandard = standardKeys.filter((k) => selected.includes(k));
  const chosenAdvanced = advanced.filter((c) => selected.includes(keyOf(c)));
  // An advanced choice must never hide behind a closed section.
  const [open, setOpen] = useState(chosenAdvanced.length > 0);
  const all =
    standardKeys.length > 0 && chosenStandard.length === standardKeys.length;
  const some = chosenStandard.length > 0 && !all;
  const parent = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (parent.current) parent.current.indeterminate = some;
  }, [some]);
  const toggle = (key: string) =>
    onChange(
      selected.includes(key)
        ? selected.filter((k) => k !== key)
        : [...selected, key],
    );
  const toggleStandard = () =>
    onChange(
      all
        ? selected.filter((k) => !standardKeys.includes(k))
        : [...selected, ...standardKeys.filter((k) => !selected.includes(k))],
    );
  return (
    <div
      className="composition-filter"
      role="group"
      aria-label={t("egComposition")}
    >
      <h3>{t("egComposition")}</h3>
      <p className="muted">{t("egCompositionHint")}</p>
      <div className="composition-standard">
        <label className="composition-option composition-parent">
          <input
            ref={parent}
            type="checkbox"
            checked={all}
            onChange={toggleStandard}
          />
          {t("egCompositionStandard")}
        </label>
        <div className="composition-children">
          {standard.map((c) => (
            <label className="composition-option" key={keyOf(c)}>
              <input
                type="checkbox"
                checked={selected.includes(keyOf(c))}
                onChange={() => toggle(keyOf(c))}
              />
              {c.label}
            </label>
          ))}
        </div>
      </div>
      {advanced.length > 0 && (
        <div className="composition-advanced">
          <button
            type="button"
            className="composition-advanced-toggle"
            aria-expanded={open}
            aria-controls="composition-advanced-list"
            onClick={() => setOpen((o) => !o)}
          >
            <span aria-hidden="true">{open ? "▾" : "▸"}</span>{" "}
            {t("egCompositionAdvanced")}
            {chosenAdvanced.length > 0 && (
              <span className="muted">
                {" "}
                ·{" "}
                {tf("egCompositionAdvancedCount", {
                  count: chosenAdvanced.length,
                })}
              </span>
            )}
          </button>
          {open && (
            <div id="composition-advanced-list">
              <p className="muted composition-warning">
                {t("egCompositionWarning")}
              </p>
              <div className="composition-children">
                {advanced.map((c) => (
                  <label className="composition-option" key={keyOf(c)}>
                    <input
                      type="checkbox"
                      checked={selected.includes(keyOf(c))}
                      onChange={() => toggle(keyOf(c))}
                    />
                    {c.label}
                  </label>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
      {selected.length === 0 && (
        <p className="muted" role="status">
          {t("egCompositionNone")}
        </p>
      )}
    </div>
  );
}
