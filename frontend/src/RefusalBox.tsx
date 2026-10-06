import type { WriteRefusal } from "./gameDataApi";
import { t } from "./i18n";

/** A refused catalogue write: why, and the structured issues when there are some. A refused
 * write changed nothing (catalogue, revision and caches are as they were). */
export function RefusalBox({ refusal }: { refusal: WriteRefusal }) {
  return (
    <div className="error" role="alert" data-testid="write-refusal">
      <p>
        <strong>{t("gdRefused")}</strong> {refusal.message}
      </p>
      {refusal.issues.length > 0 && (
        <ul>
          {refusal.issues.map((issue, i) => (
            <li key={i}>
              <code>{issue.code}</code> {issue.message}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
