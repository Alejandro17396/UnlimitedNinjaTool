import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type Dispatch,
  type SetStateAction,
} from "react";
import type { Category, Summary } from "./api";
import { api, errorMessage } from "./api";
import { DraftEditor, openSession, type DraftSession } from "./DraftEditor";
import {
  gameDataApi,
  type AuditReport,
  type Draft,
  type DraftKind,
  type DraftVocabulary,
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

export type GameDataTab = "AUDIT" | Category;
const tabs: GameDataTab[] = ["AUDIT", "Ninjas", "Equipment", "Accessories"];
const kindOf: Record<Category, DraftKind> = {
  Ninjas: "ninja_definition",
  Equipment: "equipment_set_definition",
  Accessories: "accessory_set_definition",
};
/** What the Game Data Manager keeps while the user is elsewhere in the application (memory only:
 * a Draft is never persisted and is lost when the application closes). */
export interface GameDataSession {
  tab: GameDataTab;
  draft: DraftSession | null;
  query: Record<Category, string>;
  selected: Record<Category, string>;
}
export const emptyGameDataSession: GameDataSession = {
  tab: "AUDIT",
  draft: null,
  query: { Ninjas: "", Equipment: "", Accessories: "" },
  selected: { Ninjas: "", Equipment: "", Accessories: "" },
};

/** The text of a file the user chose, read in memory (nothing is copied anywhere). */
function readFile(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result ?? ""));
    reader.onerror = () => reject(reader.error);
    reader.readAsText(file);
  });
}

function ImportPanel({
  onDraft,
  onCancel,
}: {
  onDraft: (draft: Draft) => void;
  onCancel: () => void;
}) {
  const [text, setText] = useState("");
  const [label, setLabel] = useState<string | null>(null);
  const [issues, setIssues] = useState<Finding[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const run = async () => {
    setBusy(true);
    setError("");
    try {
      const outcome = await gameDataApi.importDraft(text, label);
      if (outcome.draft) onDraft(outcome.draft);
      else setIssues(outcome.issues);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="gdm-import" aria-label={t("gdImportTitle")}>
      <h3>{t("gdImportTitle")}</h3>
      <p className="muted">{t("gdImportHelp")}</p>
      <label className="gdf-field">
        {t("gdImportFile")}
        <input
          type="file"
          accept=".json,application/json"
          onChange={async (e) => {
            const file = e.target.files?.[0];
            if (!file) return;
            setText(await readFile(file));
            setLabel(file.name);
            setIssues([]);
          }}
        />
      </label>
      {label && (
        <p className="muted">{tf("gdImportFileLoaded", { name: label })}</p>
      )}
      <label className="gdf-field">
        {t("gdImportText")}
        <textarea
          className="gdd-json-text"
          spellCheck={false}
          value={text}
          onChange={(e) => {
            setText(e.target.value);
            setIssues([]);
          }}
        />
      </label>
      {issues.length > 0 && (
        <div className="error" role="alert">
          <p>{t("gdImportRefused")}</p>
          <ul>
            {issues.map((issue, i) => (
              <li key={i}>
                <code>{issue.code}</code> {issue.message}
              </li>
            ))}
          </ul>
        </div>
      )}
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      <div className="gdm-toolbar">
        <button
          className="primary"
          disabled={busy || !text.trim()}
          onClick={() => void run()}
        >
          {t("gdImportRun")}
        </button>
        <button onClick={onCancel}>{t("gdCancel")}</button>
      </div>
    </section>
  );
}

function CatalogueTab({
  category,
  query,
  selected,
  onQuery,
  onSelect,
  onOpen,
  onView,
}: {
  category: Category;
  query: string;
  selected: string;
  onQuery: (query: string) => void;
  onSelect: (id: string) => void;
  onOpen: (open: () => Promise<Draft>) => void;
  /** View = the entry's read-only detail in its Library list (the Audit's navigation). */
  onView: (category: Category, contentId: string) => void;
}) {
  const [rows, setRows] = useState<Summary[]>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const [importing, setImporting] = useState(false);
  useEffect(() => {
    let current = true;
    setRows(undefined);
    setError("");
    api
      .list(category)
      .then((list) => current && setRows(list))
      .catch((e) => current && setError(errorMessage(e)));
    return () => {
      current = false;
    };
  }, [category, attempt]);
  const needle = query.trim().toLocaleLowerCase();
  const visible = (rows ?? []).filter(
    (row) =>
      !needle ||
      row.name.toLocaleLowerCase().includes(needle) ||
      row.id.toLocaleLowerCase().includes(needle),
  );
  const chosen = rows?.find((row) => row.id === selected);
  return (
    <section className="gdm-catalogue-tab" aria-label={category}>
      <div className="gdm-toolbar">
        <h2>{t(`gdTab${category}` as MessageKey)}</h2>
        <div className="gdm-actions">
          <button
            onClick={() => onOpen(() => gameDataApi.newDraft(kindOf[category]))}
          >
            {t("gdNewDraft")}
          </button>
          <button onClick={() => setImporting(true)}>
            {t("gdImportJson")}
          </button>
        </div>
      </div>
      {importing && (
        <ImportPanel
          onDraft={(draft) => {
            setImporting(false);
            onOpen(async () => draft);
          }}
          onCancel={() => setImporting(false)}
        />
      )}
      {error && (
        <div className="error" role="alert">
          <p>{error}</p>
          <button onClick={() => setAttempt((a) => a + 1)}>{t("retry")}</button>
        </div>
      )}
      <label className="gdf-field gdm-search">
        {t("gdListSearch")}
        <input
          type="search"
          value={query}
          onChange={(e) => onQuery(e.target.value)}
        />
      </label>
      {!rows && !error && (
        <p role="status" className="muted">
          {t("gdListLoading")}
        </p>
      )}
      {rows && (
        <>
          <p className="count" role="status">
            {tf("gdListCount", { shown: visible.length, total: rows.length })}
          </p>
          <div className="gdm-body">
            {visible.length === 0 ? (
              <p className="empty">{t("gdListEmpty")}</p>
            ) : (
              <ul
                className="gdm-list gdm-entries"
                aria-label={t(`gdTab${category}` as MessageKey)}
              >
                {visible.map((row) => (
                  <li key={row.id}>
                    <button
                      aria-pressed={selected === row.id}
                      onClick={() => onSelect(row.id)}
                    >
                      <span className="gdm-line">
                        <strong>{row.name}</strong>
                        <small>{row.id}</small>
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
            <aside className="gdm-detail" aria-label={t("gdDetail")}>
              {chosen ? (
                <>
                  <strong>{chosen.name}</strong>
                  <p>
                    <code>{chosen.id}</code>
                  </p>
                  <div className="gdm-actions">
                    <button onClick={() => onView(category, chosen.id)}>
                      {t("gdView")}
                    </button>
                    <button
                      onClick={() =>
                        onOpen(() => gameDataApi.editDraft(chosen.id))
                      }
                    >
                      {t("gdEditDraft")}
                    </button>
                    <button
                      onClick={() =>
                        onOpen(() => gameDataApi.duplicateDraft(chosen.id))
                      }
                    >
                      {t("gdDuplicateDraft")}
                    </button>
                  </div>
                </>
              ) : (
                <span className="muted">{t("gdChooseEntry")}</span>
              )}
            </aside>
          </div>
        </>
      )}
    </section>
  );
}

/** Tools / Manage Game Data: the Audit, and Drafts of Ninjas, Equipment and Accessory sets (New,
 * Edit, Duplicate, Import JSON; validated and previewed). Nothing here can change game data:
 * there is no Apply, Delete, Archive or Restore. */
export function GameDataManager({
  onOpenInLibrary,
  session: shared,
  setSession: setShared,
}: {
  onOpenInLibrary: (category: Category, contentId: string) => void;
  session?: GameDataSession;
  setSession?: Dispatch<SetStateAction<GameDataSession>>;
}) {
  const [local, setLocal] = useState(emptyGameDataSession);
  const session = shared ?? local;
  const setSession = setShared ?? setLocal;
  const [vocabulary, setVocabulary] = useState<DraftVocabulary>();
  const [opening, setOpening] = useState(false);
  const [error, setError] = useState("");
  const setDraft: Dispatch<SetStateAction<DraftSession | null>> = useCallback(
    (action) =>
      setSession((s) => ({
        ...s,
        draft: typeof action === "function" ? action(s.draft) : action,
      })),
    [setSession],
  );
  // The form's closed vocabularies, read once a Draft is open.
  useEffect(() => {
    if (!session.draft || vocabulary) return;
    gameDataApi
      .vocabulary()
      .then(setVocabulary)
      .catch((e) => setError(errorMessage(e)));
  }, [session.draft, vocabulary]);
  const open = async (make: () => Promise<Draft>) => {
    setOpening(true);
    setError("");
    try {
      const draft = await make();
      setSession((s) => ({ ...s, draft: openSession(draft) }));
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setOpening(false);
    }
  };
  return (
    <section className="gdm" aria-label={t("gdTitle")}>
      <span className="eyebrow">{t("gdEyebrow")}</span>
      <h1>{t("gdTitle")}</h1>
      <p className="gdm-intro">{t("gdIntro")}</p>
      <p className="notice">{t("gdReadOnly")}</p>
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      {session.draft ? (
        <DraftEditor
          session={session.draft}
          setSession={setDraft}
          vocabulary={vocabulary}
          onClose={() => setDraft(null)}
        />
      ) : (
        <>
          <div
            className="detail-tabs gdm-tabs"
            role="tablist"
            aria-label={t("gdTabs")}
          >
            {tabs.map((tab) => (
              <button
                key={tab}
                role="tab"
                aria-selected={session.tab === tab}
                onClick={() => setSession((s) => ({ ...s, tab }))}
              >
                {t(
                  tab === "AUDIT"
                    ? "gdTabAudit"
                    : (`gdTab${tab}` as MessageKey),
                )}
              </button>
            ))}
          </div>
          {opening && (
            <p role="status" className="muted">
              {t("gdOpening")}
            </p>
          )}
          {session.tab === "AUDIT" ? (
            <Audit onOpenInLibrary={onOpenInLibrary} />
          ) : (
            <CatalogueTab
              key={session.tab}
              category={session.tab}
              query={session.query[session.tab]}
              selected={session.selected[session.tab]}
              onQuery={(query) =>
                setSession((s) =>
                  s.tab === "AUDIT"
                    ? s
                    : { ...s, query: { ...s.query, [s.tab]: query } },
                )
              }
              onSelect={(id) =>
                setSession((s) =>
                  s.tab === "AUDIT"
                    ? s
                    : { ...s, selected: { ...s.selected, [s.tab]: id } },
                )
              }
              onOpen={(make) => void open(make)}
              onView={onOpenInLibrary}
            />
          )}
        </>
      )}
    </section>
  );
}
