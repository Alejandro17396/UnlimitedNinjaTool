import type { RecordedEntry } from "./gameDataApi";
import { t } from "./i18n";

const text = (value: unknown) =>
  typeof value === "string" ? value : JSON.stringify(value, null, 2);

/** The entries a finding is about, exactly as the data records them: each one with its JSON
 * pointer and every field it has (an editorial note's `note` first, then the others). Nothing is
 * summarized or reworded. `onOpenJson` (optional) opens the definition's JSON at that entry. */
export function RecordedEntries({
  records,
  onOpenJson,
}: {
  records: RecordedEntry[];
  onOpenJson?: (path: string) => void;
}) {
  return (
    <ol className="gdm-records" aria-label={t("gdRecords")}>
      {records.map((record, i) => {
        const value = record.value;
        const fields =
          value && typeof value === "object" && !Array.isArray(value)
            ? Object.entries(value as Record<string, unknown>).sort(
                ([a], [b]) => Number(b === "note") - Number(a === "note"),
              )
            : null;
        return (
          <li key={`${i}-${record.path}`} data-testid="recorded-entry">
            <div className="gdm-record-head">
              <code>{record.path}</code>
              {onOpenJson && (
                <button onClick={() => onOpenJson(record.path)}>
                  {t("gdOpenInJson")}
                </button>
              )}
            </div>
            {fields ? (
              <dl className="gdm-record-fields">
                {fields.map(([key, field]) => (
                  <div key={key}>
                    <dt>{key}</dt>
                    <dd>{text(field)}</dd>
                  </div>
                ))}
              </dl>
            ) : (
              <p className="gdm-record-value">{text(value)}</p>
            )}
          </li>
        );
      })}
    </ol>
  );
}
