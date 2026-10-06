import { useCallback, useEffect, useMemo, useState } from "react";
import type { Category } from "./api";
import { errorMessage } from "./api";
import {
  gameDataApi,
  type AuditReport,
  type Finding,
  type IssueScope,
  type Severity,
} from "./gameDataApi";
import { t, tf, type MessageKey } from "./i18n";

const severities: Severity[] = ["ERROR", "WARNING", "INFO"];
const scopes: IssueScope[] = [
  "CATALOGUE",
  "NINJA",
  "EQUIPMENT",
  "ACCESSORY",
  "ASSET",
  "USER_DATA",
];
const findingKey = (f: Finding, i: number) =>
  `${i}|${f.code}|${f.entity_id ?? ""}|${f.path ?? ""}`;

/** The Library list a catalogue entry opens in, from its ID. */
export function libraryCategory(contentId: string | null): Category | null {
  if (!contentId) return null;
  if (contentId.startsWith("ninja:")) return "Ninjas";
  if (contentId.startsWith("equipment_set:")) return "Equipment";
  if (contentId.startsWith("accessory_set:")) return "Accessories";
  return null;
}

function matches(finding: Finding, needle: string): boolean {
  if (!needle) return true;
  return [
    finding.entity_id,
    finding.entity_name,
    finding.content_id,
    finding.code,
    finding.path,
    finding.message,
    ...(finding.details ?? []),
  ].some((value) => value?.toLocaleLowerCase().includes(needle));
}

function Audit({
  onOpenInLibrary,
}: {
  onOpenInLibrary: (category: Category, contentId: string) => void;
}) {
  const [report, setReport] = useState<AuditReport>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [shown, setShown] = useState<Record<Severity, boolean>>({
    ERROR: true,
    WARNING: true,
    INFO: true,
  });
  const [scope, setScope] = useState<IssueScope | "ALL">("ALL");
  const [code, setCode] = useState<string>("ALL");
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<string>("");

  const run = useCallback(async () => {
    setBusy(true);
    setError("");
    try {
      const next = await gameDataApi.audit();
      setReport(next);
      setSelected("");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }, []);
  // The Audit is read-only and quick: it runs when the tool opens, and again on request.
  useEffect(() => {
    void run();
  }, [run]);

  // The issue types of THIS report, in the order the report lists them (most severe first), with
  // how many findings each has. Nothing is hard-coded: a refreshed report brings its own.
  const codes = useMemo(() => {
    const counts = new Map<string, number>();
    for (const f of report?.findings ?? [])
      counts.set(f.code, (counts.get(f.code) ?? 0) + 1);
    return [...counts.entries()];
  }, [report]);
  const activeCode = codes.some(([c]) => c === code) ? code : "ALL";
  const needle = query.trim().toLocaleLowerCase();
  const visible = useMemo(
    () =>
      (report?.findings ?? [])
        .map((finding, index) => ({ finding, key: findingKey(finding, index) }))
        .filter(
          ({ finding }) =>
            shown[finding.severity] &&
            (scope === "ALL" || finding.scope === scope) &&
            (activeCode === "ALL" || finding.code === activeCode) &&
            matches(finding, needle),
        ),
    [report, shown, scope, activeCode, needle],
  );
  const current = visible.find((v) => v.key === selected)?.finding;

  return (
    <section className="gdm-audit" aria-label={t("gdAudit")}>
      <div className="gdm-toolbar">
        <h2>{t("gdAudit")}</h2>
        <button className="primary" disabled={busy} onClick={() => void run()}>
          {busy ? t("gdRunning") : report ? t("gdRefresh") : t("gdRun")}
        </button>
      </div>
      {error && (
        <div className="error" role="alert">
          <p>{error}</p>
          <button onClick={() => void run()}>{t("retry")}</button>
        </div>
      )}
      {!report && !error && (
        <p role="status" className="muted">
          {busy ? t("gdRunning") : t("gdNotRun")}
        </p>
      )}
      {report && (
        <>
          <div className="gdm-catalogue" data-testid="audit-catalogue">
            <strong>
              {tf("gdCatalogue", { identity: report.catalogue.identity })}
            </strong>
            <span>
              {tf("gdCatalogueCounts", {
                ninjas: report.catalogue.ninjas,
                equipment: report.catalogue.equipment_sets,
                accessories: report.catalogue.accessory_sets,
                assets: report.catalogue.assets,
              })}
            </span>
            <span className="muted">
              {tf("gdBase", {
                pack: report.catalogue.pack_id,
                version: report.catalogue.pack_version,
                revision: report.catalogue.revision,
              })}
            </span>
            <span className={report.catalogue.valid ? "gdm-ok" : "gdm-bad"}>
              {report.catalogue.valid ? t("gdValid") : t("gdInvalid")}
            </span>
          </div>
          <div
            className="gdm-counters"
            role="group"
            aria-label={t("gdSeverity")}
          >
            {severities.map((severity) => {
              const count =
                severity === "ERROR"
                  ? report.summary.errors
                  : severity === "WARNING"
                    ? report.summary.warnings
                    : report.summary.info;
              return (
                <button
                  key={severity}
                  className={`gdm-counter gdm-${severity.toLowerCase()}`}
                  aria-pressed={shown[severity]}
                  onClick={() =>
                    setShown((s) => ({ ...s, [severity]: !s[severity] }))
                  }
                >
                  <span className="gdm-count" data-testid={`count-${severity}`}>
                    {count}
                  </span>
                  {t(`gd${severity}` as MessageKey)}
                </button>
              );
            })}
          </div>
          <div className="gdm-filters">
            <label>
              {t("gdScope")}
              <select
                value={scope}
                onChange={(e) => setScope(e.target.value as IssueScope | "ALL")}
              >
                <option value="ALL">{t("gdScopeAll")}</option>
                {scopes.map((s) => (
                  <option key={s} value={s}>
                    {t(`gdScope${s}` as MessageKey)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              {t("gdCodeFilter")}
              <select
                value={activeCode}
                onChange={(e) => setCode(e.target.value)}
              >
                <option value="ALL">{t("gdCodeAll")}</option>
                {codes.map(([c, count]) => (
                  <option key={c} value={c}>
                    {tf("gdCodeOption", { code: c, count })}
                  </option>
                ))}
              </select>
            </label>
            <label>
              {t("gdSearch")}
              <input
                type="search"
                placeholder={t("gdSearchHint")}
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
            </label>
          </div>
          <p className="count" role="status">
            {tf("gdShown", {
              shown: visible.length,
              total: report.findings.length,
            })}
          </p>
          <div className="gdm-body">
            {report.findings.length === 0 ? (
              <p className="empty">{t("gdNoFindings")}</p>
            ) : visible.length === 0 ? (
              <p className="empty">{t("gdNoMatch")}</p>
            ) : (
              <ul className="gdm-list" aria-label={t("gdFindings")}>
                {visible.map(({ finding, key }) => (
                  <li key={key}>
                    <button
                      aria-pressed={selected === key}
                      onClick={() => setSelected(key)}
                    >
                      <span
                        className={`gdm-badge gdm-${finding.severity.toLowerCase()}`}
                      >
                        {t(`gdSev${finding.severity}` as MessageKey)}
                      </span>
                      <span className="gdm-line">
                        <strong>{finding.code}</strong>
                        <small>
                          {t(`gdScope${finding.scope}` as MessageKey)}
                          {finding.entity_name || finding.entity_id
                            ? ` · ${finding.entity_name ?? finding.entity_id}`
                            : ""}
                        </small>
                        <span className="gdm-message">{finding.message}</span>
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
            <FindingDetail
              finding={current}
              onOpenInLibrary={onOpenInLibrary}
            />
          </div>
        </>
      )}
    </section>
  );
}

function FindingDetail({
  finding,
  onOpenInLibrary,
}: {
  finding: Finding | undefined;
  onOpenInLibrary: (category: Category, contentId: string) => void;
}) {
  if (!finding)
    return (
      <aside className="gdm-detail muted" aria-label={t("gdDetail")}>
        {t("gdChoose")}
      </aside>
    );
  const category = libraryCategory(finding.content_id);
  const none = t("gdNotAvailable");
  return (
    <aside className="gdm-detail" aria-label={t("gdDetail")}>
      <span className={`gdm-badge gdm-${finding.severity.toLowerCase()}`}>
        {t(`gdSev${finding.severity}` as MessageKey)}
      </span>
      <dl className="fields">
        <dt>{t("gdCode")}</dt>
        <dd>
          <code>{finding.code}</code>
        </dd>
        <dt>{t("gdArea")}</dt>
        <dd>{t(`gdScope${finding.scope}` as MessageKey)}</dd>
        <dt>{t("gdEntity")}</dt>
        <dd>{finding.entity_name ?? none}</dd>
        <dt>{t("gdEntityId")}</dt>
        <dd>
          <code>{finding.entity_id ?? none}</code>
        </dd>
        <dt>{t("gdEntry")}</dt>
        <dd>
          <code>{finding.content_id ?? none}</code>
        </dd>
        <dt>{t("gdPath")}</dt>
        <dd>
          <code>{finding.path || none}</code>
        </dd>
        <dt>{t("gdMessage")}</dt>
        <dd className="gdm-full-message">{finding.message}</dd>
      </dl>
      {finding.details && finding.details.length > 0 && (
        <section className="gdm-details" aria-label={t("gdDetails")}>
          <h3>{t("gdDetails")}</h3>
          <ol>
            {finding.details.map((detail, i) => (
              <li key={i}>{detail}</li>
            ))}
          </ol>
        </section>
      )}
      {category && finding.content_id && (
        <button onClick={() => onOpenInLibrary(category, finding.content_id!)}>
          {t("gdOpenInLibrary")}
        </button>
      )}
    </aside>
  );
}

/** Tools / Manage Game Data. In this version it only audits: it has no way to change any data. */
export function GameDataManager({
  onOpenInLibrary,
}: {
  onOpenInLibrary: (category: Category, contentId: string) => void;
}) {
  return (
    <section className="gdm" aria-label={t("gdTitle")}>
      <span className="eyebrow">{t("gdEyebrow")}</span>
      <h1>{t("gdTitle")}</h1>
      <p className="gdm-intro">{t("gdIntro")}</p>
      <p className="notice">{t("gdReadOnly")}</p>
      <Audit onOpenInLibrary={onOpenInLibrary} />
    </section>
  );
}
