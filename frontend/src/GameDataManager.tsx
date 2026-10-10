import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type Dispatch,
  type SetStateAction,
} from "react";
import type { Category } from "./api";
import { errorMessage } from "./api";
import { useDataEditing } from "./dataEditing";
import { DraftEditor, openSession, type DraftSession } from "./DraftEditor";
import {
  gameDataApi,
  stagedFilesOf,
  type AuditReport,
  type BackupInfo,
  type DeleteImpact,
  type Draft,
  type DraftKind,
  type DraftVocabulary,
  type Finding,
  type GameDataEntry,
  type IssueScope,
  type Severity,
  type WriteOutcome,
  type WriteRefusal,
  type WriteResponse,
} from "./gameDataApi";
import { t, tf, type MessageKey, useUiTextState } from "./i18n";
import { Media } from "./Media";
import { issueHelp, issueLabel } from "./issueLabels";
import { RecordedEntries } from "./RecordedEntries";
import { RefusalBox } from "./RefusalBox";
import { StatusesPanel } from "./StatusesPanel";
import { CatalogueUpdates } from "./CatalogueUpdates";
import { st } from "./statusManagementText";
import type { StatusDraft } from "./statusManagementApi";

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
  onOpenJson,
}: {
  onOpenInLibrary: (category: Category, contentId: string) => void;
  /** Opens the definition in a Draft at its JSON, on the given entry (data editing on only). */
  onOpenJson?: (contentId: string, path: string) => void;
}) {
  const [report, setReport] = useState<AuditReport>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useUiTextState();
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
      setError(() => errorMessage(e));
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
                    {tf("gdCodeOption", { code: issueLabel(c), count })}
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
                        <strong>{issueLabel(finding.code)}</strong>
                        <small>
                          {issueLabel(finding.code) !== finding.code &&
                            `${finding.code} · `}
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
              onOpenJson={onOpenJson}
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
  onOpenJson,
}: {
  finding: Finding | undefined;
  onOpenInLibrary: (category: Category, contentId: string) => void;
  onOpenJson?: (contentId: string, path: string) => void;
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
        <dt>{t("gdIssue")}</dt>
        <dd>{issueLabel(finding.code)}</dd>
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
        {issueHelp(finding.code) && (
          <>
            <dt>{t("gdIssueMeaning")}</dt>
            <dd data-testid="issue-help">{issueHelp(finding.code)}</dd>
          </>
        )}
      </dl>
      {finding.records && finding.records.length > 0 ? (
        <section className="gdm-details" aria-label={t("gdDetails")}>
          <h3>{t("gdDetails")}</h3>
          <RecordedEntries
            records={finding.records}
            onOpenJson={
              onOpenJson && finding.content_id
                ? (path) => onOpenJson(finding.content_id!, path)
                : undefined
            }
          />
        </section>
      ) : (
        finding.details &&
        finding.details.length > 0 && (
          <section className="gdm-details" aria-label={t("gdDetails")}>
            <h3>{t("gdDetails")}</h3>
            <ol>
              {finding.details.map((detail, i) => (
                <li key={i}>{detail}</li>
              ))}
            </ol>
          </section>
        )
      )}
      {category && finding.content_id && (
        <button onClick={() => onOpenInLibrary(category, finding.content_id!)}>
          {t("gdOpenInLibrary")}
        </button>
      )}
    </aside>
  );
}

export type GameDataTab =
  "AUDIT" | Category | "BACKUPS" | "STATUSES" | "UPDATES";
const tabs: GameDataTab[] = [
  "AUDIT",
  "Ninjas",
  "Equipment",
  "Accessories",
  "STATUSES",
  "UPDATES",
  "BACKUPS",
];
const tabLabel = (tab: GameDataTab): MessageKey =>
  tab === "AUDIT"
    ? "gdTabAudit"
    : tab === "BACKUPS"
      ? "gdTabBackups"
      : (`gdTab${tab}` as MessageKey);
const kindOf: Record<Category, DraftKind> = {
  Ninjas: "ninja_definition",
  Equipment: "equipment_set_definition",
  Accessories: "accessory_set_definition",
};
/** What the Game Data Manager keeps while the user is elsewhere in the application (memory only:
 * a Draft is never persisted and is lost when the application closes). */
export interface GameDataSession {
  statusDraft?: StatusDraft | null;
  tab: GameDataTab;
  draft: DraftSession | null;
  query: Record<Category, string>;
  selected: Record<Category, string>;
  /** The last successful write, shown until dismissed. */
  lastWrite?: WriteOutcome | null;
}
export const emptyGameDataSession: GameDataSession = {
  tab: "AUDIT",
  draft: null,
  query: { Ninjas: "", Equipment: "", Accessories: "" },
  selected: { Ninjas: "", Equipment: "", Accessories: "" },
};

/** The answer of a write: `outcome` on success, otherwise a refusal (or a thrown error). */
async function runWrite(
  write: () => Promise<WriteResponse>,
  onDone: (outcome: WriteOutcome) => void,
  onRefused: (refusal: WriteRefusal) => void,
) {
  const response = await write();
  if (response.outcome) onDone(response.outcome);
  else if (response.refusal) onRefused(response.refusal);
}
const megabytes = (size: number) => `${(size / 1_048_576).toFixed(1)} MB`;
const shortTime = (iso: string | null) =>
  iso ? iso.replace("T", " ").replace("Z", " UTC") : t("gdNotAvailable");

/** Off by default; the first activation explains backups and asks for confirmation. */
function DataEditingSwitch({
  editing,
}: {
  editing: ReturnType<typeof useDataEditing>;
}) {
  const [confirming, setConfirming] = useState(false);
  return (
    <div className="gdm-editing" data-testid="data-editing">
      <span className={editing.enabled ? "gdm-ok" : "muted"}>
        {editing.enabled ? t("gdEditingOn") : t("gdEditingOff")}
      </span>
      {editing.enabled ? (
        <button onClick={editing.disable}>{t("gdDisableEditing")}</button>
      ) : (
        <button
          onClick={() =>
            editing.acknowledged ? editing.enable() : setConfirming(true)
          }
        >
          {t("gdEnableEditing")}
        </button>
      )}
      {confirming && (
        <div
          className="gdd-confirm"
          role="alertdialog"
          aria-label={t("gdEnableEditingTitle")}
        >
          <strong>{t("gdEnableEditingTitle")}</strong>
          <p>{t("gdEnableEditingText")}</p>
          <p>{t("gdEnableEditingBackups")}</p>
          <button
            className="primary"
            onClick={() => {
              editing.enable();
              setConfirming(false);
            }}
          >
            {t("gdEnableEditingConfirm")}
          </button>
          <button onClick={() => setConfirming(false)}>{t("gdCancel")}</button>
        </div>
      )}
    </div>
  );
}

function originLabel(entry: GameDataEntry): string {
  return t(`gdOrigin${entry.origin}` as MessageKey);
}
function EntryBadges({ entry }: { entry: GameDataEntry }) {
  return (
    <span className="gdm-badges">
      <span className="gdm-badge gdm-origin">{originLabel(entry)}</span>
      {entry.locally_modified && (
        <span className="gdm-badge gdm-warning">{t("gdBadgeModified")}</span>
      )}
      {entry.media_modified && (
        <span className="gdm-badge gdm-warning">
          {t("gdBadgeImagesModified")}
        </span>
      )}
      {entry.archived && (
        <span className="gdm-badge gdm-archived">{t("gdBadgeArchived")}</span>
      )}
    </span>
  );
}

type Confirm =
  | { kind: "ARCHIVE" | "UNARCHIVE"; entry: GameDataEntry }
  | { kind: "DELETE"; entry: GameDataEntry; impact?: DeleteImpact };
function DeleteReferences({ impact }: { impact: DeleteImpact["impact"] }) {
  const records = [
    ...impact.collections.map((r) => ({ ...r, group: "gdRefCollections" })),
    ...impact.saved_ninja_builds.map((r) => ({ ...r, group: "gdRefBuilds" })),
    ...impact.saved_equipment_loadouts.map((r) => ({
      ...r,
      group: "gdRefEquipment",
    })),
    ...impact.saved_accessory_loadouts.map((r) => ({
      ...r,
      group: "gdRefAccessories",
    })),
    ...impact.formations.map((r) => ({ ...r, group: "gdRefFormations" })),
    ...impact.definitions.map((r) => ({ ...r, group: "gdRefDefinitions" })),
  ];
  if (records.length === 0) return <p>{t("gdDeleteNoReferences")}</p>;
  return (
    <ul className="gdd-impact" data-testid="delete-references">
      {records.map((r, i) => (
        <li key={i}>
          {t(r.group as MessageKey)}: {r.name}
        </li>
      ))}
    </ul>
  );
}

function ConfirmDialog({
  confirm,
  busy,
  onConfirm,
  onCancel,
}: {
  confirm: Confirm;
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const { entry } = confirm;
  const title = t(`gdConfirm${confirm.kind}` as MessageKey);
  const blocked =
    confirm.kind === "DELETE" && (!confirm.impact || !confirm.impact.deletable);
  return (
    <div className="gdd-confirm" role="alertdialog" aria-label={title}>
      <strong>
        {title}: {entry.name}
      </strong>
      <p>
        <code>{entry.id}</code>
      </p>
      {confirm.kind === "ARCHIVE" && <p>{t("gdArchiveText")}</p>}
      {confirm.kind === "UNARCHIVE" && <p>{t("gdUnarchiveText")}</p>}
      {confirm.kind === "DELETE" &&
        (!confirm.impact ? (
          <p role="status">{t("gdDeleteChecking")}</p>
        ) : (
          <>
            <p>{t("gdDeleteText")}</p>
            <h4>{t("gdDeleteReferences")}</h4>
            <DeleteReferences impact={confirm.impact.impact} />
            {confirm.impact.refusal && (
              <RefusalBox refusal={confirm.impact.refusal} />
            )}
          </>
        ))}
      <p className="muted">{t("gdBackupFirst")}</p>
      <button
        className="primary"
        disabled={busy || blocked}
        onClick={onConfirm}
      >
        {busy ? t("gdWriting") : title}
      </button>
      <button disabled={busy} onClick={onCancel}>
        {t("gdCancel")}
      </button>
    </div>
  );
}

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
  const [error, setError] = useUiTextState();
  const run = async () => {
    setBusy(true);
    setError("");
    try {
      const outcome = await gameDataApi.importDraft(text, label);
      if (outcome.draft) onDraft(outcome.draft);
      else setIssues(outcome.issues);
    } catch (e) {
      setError(() => errorMessage(e));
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

type Shown = "ACTIVE" | "ARCHIVED" | "ALL";
function CatalogueTab({
  category,
  query,
  selected,
  editing,
  onQuery,
  onSelect,
  onOpen,
  onView,
  onWritten,
}: {
  category: Category;
  query: string;
  selected: string;
  /** Data editing is enabled: Drafts and writes are offered. */
  editing: boolean;
  onQuery: (query: string) => void;
  onSelect: (id: string) => void;
  onOpen: (open: () => Promise<Draft>) => void;
  /** View = the entry's read-only detail in its Library list (the Audit's navigation). */
  onView: (category: Category, contentId: string) => void;
  onWritten: (outcome: WriteOutcome) => void;
}) {
  const [rows, setRows] = useState<GameDataEntry[]>();
  const [revision, setRevision] = useState<number>();
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  const [importing, setImporting] = useState(false);
  const [shown, setShown] = useState<Shown>("ACTIVE");
  const [confirm, setConfirm] = useState<Confirm | null>(null);
  const [busy, setBusy] = useState(false);
  const [refusal, setRefusal] = useState<WriteRefusal | null>(null);
  useEffect(() => {
    let current = true;
    setRows(undefined);
    setError("");
    Promise.all([gameDataApi.entries(kindOf[category]), gameDataApi.revision()])
      .then(([list, info]) => {
        if (!current) return;
        setRows(list);
        setRevision(info.revision);
      })
      .catch((e) => current && setError(() => errorMessage(e)));
    return () => {
      current = false;
    };
  }, [category, attempt]);
  const needle = query.trim().toLocaleLowerCase();
  const visible = (rows ?? []).filter(
    (row) =>
      (shown === "ALL" || row.archived === (shown === "ARCHIVED")) &&
      (!needle ||
        row.name.toLocaleLowerCase().includes(needle) ||
        row.id.toLocaleLowerCase().includes(needle)),
  );
  const chosen = rows?.find((row) => row.id === selected);
  const ask = async (next: Confirm) => {
    setRefusal(null);
    setConfirm(next);
    if (next.kind === "DELETE") {
      try {
        const impact = await gameDataApi.deleteImpact(next.entry.id);
        setConfirm((c) =>
          c?.kind === "DELETE" && c.entry.id === next.entry.id
            ? { ...c, impact }
            : c,
        );
      } catch (e) {
        setConfirm(null);
        setError(() => errorMessage(e));
      }
    }
  };
  const write = async () => {
    if (!confirm || revision === undefined || busy) return;
    setBusy(true);
    setError("");
    try {
      await runWrite(
        () =>
          confirm.kind === "DELETE"
            ? gameDataApi.deleteEntry(confirm.entry.id, revision)
            : gameDataApi.archive(
                confirm.entry.id,
                confirm.kind === "ARCHIVE",
                revision,
              ),
        (outcome) => {
          setConfirm(null);
          onWritten(outcome);
          setAttempt((a) => a + 1);
        },
        (refused) => {
          setConfirm(null);
          setRefusal(refused);
        },
      );
    } catch (e) {
      setConfirm(null);
      setError(() => errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="gdm-catalogue-tab" aria-label={category}>
      <div className="gdm-toolbar">
        <h2>{t(`gdTab${category}` as MessageKey)}</h2>
        {editing && (
          <div className="gdm-actions">
            <button
              onClick={() =>
                onOpen(() => gameDataApi.newDraft(kindOf[category]))
              }
            >
              {t("gdNewDraft")}
            </button>
            <button onClick={() => setImporting(true)}>
              {t("gdImportJson")}
            </button>
          </div>
        )}
      </div>
      {importing && editing && (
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
      {refusal && <RefusalBox refusal={refusal} />}
      <div className="gdm-filters">
        <label className="gdf-field gdm-search">
          {t("gdListSearch")}
          <input
            type="search"
            value={query}
            onChange={(e) => onQuery(e.target.value)}
          />
        </label>
        <label className="gdf-field">
          {t("gdShownFilter")}
          <select
            value={shown}
            onChange={(e) => setShown(e.target.value as Shown)}
          >
            <option value="ACTIVE">{t("gdShownACTIVE")}</option>
            <option value="ARCHIVED">{t("gdShownARCHIVED")}</option>
            <option value="ALL">{t("gdShownALL")}</option>
          </select>
        </label>
      </div>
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
                        <EntryBadges entry={row} />
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
            <aside className="gdm-detail" aria-label={t("gdDetail")}>
              {chosen ? (
                <>
                  <div className="gdm-entry-head">
                    {category === "Ninjas" && (
                      <Media
                        id={chosen.portrait_id}
                        name={chosen.name}
                        className="avatar"
                      />
                    )}
                    <div>
                      <strong>{chosen.name}</strong>
                      <p>
                        <code>{chosen.id}</code>
                      </p>
                    </div>
                  </div>
                  <EntryBadges entry={chosen} />
                  <dl className="fields">
                    <dt>{t("gdOrigin")}</dt>
                    <dd>{originLabel(chosen)}</dd>
                    <dt>{t("gdModifiedAt")}</dt>
                    <dd>{shortTime(chosen.modified_at)}</dd>
                    {chosen.archived && (
                      <>
                        <dt>{t("gdArchivedAt")}</dt>
                        <dd>{shortTime(chosen.archived_at)}</dd>
                      </>
                    )}
                  </dl>
                  {chosen.archived && (
                    <p className="notice">{t("gdArchivedNote")}</p>
                  )}
                  <div className="gdm-actions">
                    <button onClick={() => onView(category, chosen.id)}>
                      {t("gdView")}
                    </button>
                    {editing && (
                      <>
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
                        {chosen.restorable && (
                          <button
                            onClick={() =>
                              onOpen(() =>
                                gameDataApi.restoreOriginalDraft(chosen.id),
                              )
                            }
                          >
                            {t("gdRestoreOriginal")}
                          </button>
                        )}
                        <button
                          onClick={() =>
                            void ask({
                              kind: chosen.archived ? "UNARCHIVE" : "ARCHIVE",
                              entry: chosen,
                            })
                          }
                        >
                          {chosen.archived ? t("gdUnarchive") : t("gdArchive")}
                        </button>
                        {chosen.deletable && (
                          <button
                            className="danger"
                            onClick={() =>
                              void ask({ kind: "DELETE", entry: chosen })
                            }
                          >
                            {t("gdDelete")}
                          </button>
                        )}
                      </>
                    )}
                  </div>
                  {editing &&
                    !chosen.restorable &&
                    chosen.origin !== "LOCAL" && (
                      <p className="muted">{t("gdRestoreUnavailable")}</p>
                    )}
                  {confirm && confirm.entry.id === chosen.id && (
                    <ConfirmDialog
                      confirm={confirm}
                      busy={busy}
                      onConfirm={() => void write()}
                      onCancel={() => setConfirm(null)}
                    />
                  )}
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

/** The catalogue backups: when, which revision, why, how big; Restore with data editing on. */
function BackupsTab({
  editing,
  onWritten,
}: {
  editing: boolean;
  onWritten: (outcome: WriteOutcome) => void;
}) {
  const [rows, setRows] = useState<BackupInfo[]>();
  const [revision, setRevision] = useState<number>();
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  const [confirm, setConfirm] = useState<BackupInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [refusal, setRefusal] = useState<WriteRefusal | null>(null);
  useEffect(() => {
    let current = true;
    setError("");
    Promise.all([gameDataApi.backups(), gameDataApi.revision()])
      .then(([list, info]) => {
        if (!current) return;
        setRows(list);
        setRevision(info.revision);
      })
      .catch((e) => current && setError(() => errorMessage(e)));
    return () => {
      current = false;
    };
  }, [attempt]);
  const restore = async () => {
    if (!confirm || revision === undefined || busy) return;
    setBusy(true);
    setRefusal(null);
    setError("");
    try {
      await runWrite(
        () => gameDataApi.restoreBackup(confirm.file_name, revision),
        (outcome) => {
          setConfirm(null);
          onWritten(outcome);
          setAttempt((a) => a + 1);
        },
        (refused) => {
          setConfirm(null);
          setRefusal(refused);
        },
      );
    } catch (e) {
      setConfirm(null);
      setError(() => errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="gdm-backups" aria-label={t("gdTabBackups")}>
      <div className="gdm-toolbar">
        <h2>{t("gdTabBackups")}</h2>
        <button onClick={() => setAttempt((a) => a + 1)}>
          {t("gdBackupsRefresh")}
        </button>
      </div>
      <p className="muted">{t("gdBackupsHelp")}</p>
      {revision !== undefined && <p>{tf("gdBackupsCurrent", { revision })}</p>}
      {error && (
        <div className="error" role="alert">
          <p>{error}</p>
          <button onClick={() => setAttempt((a) => a + 1)}>{t("retry")}</button>
        </div>
      )}
      {refusal && <RefusalBox refusal={refusal} />}
      {!rows && !error && (
        <p role="status" className="muted">
          {t("gdListLoading")}
        </p>
      )}
      {rows && rows.length === 0 && (
        <p className="empty">{t("gdBackupsNone")}</p>
      )}
      {rows && rows.length > 0 && (
        <div className="table-scroll">
          <table className="gdm-backup-table" aria-label={t("gdTabBackups")}>
            <thead>
              <tr>
                <th>{t("gdBackupDate")}</th>
                <th>{t("gdBackupRevision")}</th>
                <th>{t("gdBackupReason")}</th>
                <th>{t("gdBackupEntity")}</th>
                <th>{t("gdBackupSize")}</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {rows.map((backup) => (
                <tr key={backup.file_name}>
                  <td>{shortTime(backup.created_at)}</td>
                  <td>{backup.revision ?? t("gdNotAvailable")}</td>
                  <td>
                    {backup.operation ?? backup.reason}
                    {backup.legacy && (
                      <small className="muted"> · {t("gdBackupLegacy")}</small>
                    )}
                  </td>
                  <td>
                    {backup.content_name ??
                      backup.content_id ??
                      t("gdNotAvailable")}
                  </td>
                  <td className="numeric">{megabytes(backup.size)}</td>
                  <td>
                    {editing && (
                      <button
                        disabled={busy}
                        onClick={() => {
                          setRefusal(null);
                          setConfirm(backup);
                        }}
                      >
                        {t("gdRestoreBackup")}
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {confirm && (
        <div
          className="gdd-confirm"
          role="alertdialog"
          aria-label={t("gdRestoreBackupTitle")}
        >
          <strong>{t("gdRestoreBackupTitle")}</strong>
          <p>
            {tf("gdRestoreBackupText", {
              date: shortTime(confirm.created_at),
              revision: confirm.revision ?? "?",
            })}
          </p>
          <p className="muted">{t("gdRestoreBackupSafety")}</p>
          <button
            className="primary"
            disabled={busy}
            onClick={() => void restore()}
          >
            {busy ? t("gdWriting") : t("gdRestoreBackup")}
          </button>
          <button disabled={busy} onClick={() => setConfirm(null)}>
            {t("gdCancel")}
          </button>
        </div>
      )}
    </section>
  );
}

/** Tools / Manage Game Data: the Audit, the catalogue's Ninjas, Equipment and Accessory sets with
 * their provenance and state, Drafts (New, Edit, Duplicate, Import JSON, Restore original;
 * validated, previewed and applied), Archive/Unarchive, Delete of custom content and the Backups.
 * Every change needs "Enable data editing" and takes a backup first. */
export function GameDataManager({
  onOpenInLibrary,
  onCatalogueChanged,
  session: shared,
  setSession: setShared,
}: {
  onOpenInLibrary: (category: Category, contentId: string) => void;
  /** A write changed the catalogue: the App refreshes everything it cached from it. */
  onCatalogueChanged?: (outcome: WriteOutcome) => void;
  session?: GameDataSession;
  setSession?: Dispatch<SetStateAction<GameDataSession>>;
}) {
  const [local, setLocal] = useState(emptyGameDataSession);
  const session = shared ?? local;
  const setSession = setShared ?? setLocal;
  const editing = useDataEditing();
  const [vocabulary, setVocabulary] = useState<DraftVocabulary>();
  const [opening, setOpening] = useState(false);
  const [error, setError] = useUiTextState();
  const written = (outcome: WriteOutcome) => {
    setVocabulary(undefined);
    setSession((s) => ({ ...s, lastWrite: outcome }));
    onCatalogueChanged?.(outcome);
  };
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
      .catch((e) => setError(() => errorMessage(e)));
  }, [session.draft, vocabulary]);
  /** Opens a Draft; with `jsonFocus`, on its JSON panel at that entry (e.g. from a finding). */
  const open = async (make: () => Promise<Draft>, jsonFocus?: string) => {
    setOpening(true);
    setError("");
    try {
      const draft = await make();
      const opened = openSession(draft);
      setSession((s) => ({
        ...s,
        draft: jsonFocus ? { ...opened, panel: "JSON", jsonFocus } : opened,
        lastWrite: null,
      }));
    } catch (e) {
      setError(() => errorMessage(e));
    } finally {
      setOpening(false);
    }
  };
  const closeDraft = () => {
    // Images chosen for a Draft that is not applied are staged only: discard them.
    const staged = session.draft ? stagedFilesOf(session.draft.draft) : [];
    setDraft(null);
    void gameDataApi.discardStaged(staged).catch(() => undefined);
  };
  const last = session.lastWrite;
  return (
    <section className="gdm" aria-label={t("gdTitle")}>
      <span className="eyebrow">{t("gdEyebrow")}</span>
      <h1>{t("gdTitle")}</h1>
      <p className="gdm-intro">{t("gdIntro")}</p>
      <DataEditingSwitch editing={editing} />
      <p className="notice">
        {editing.enabled ? t("gdEditingNotice") : t("gdReadOnly")}
      </p>
      {last && (
        <div className="gdm-success" role="status" data-testid="write-success">
          <p>
            <strong>
              {tf("gdWriteDone", {
                operation: t(`gdOperation${last.operation}` as MessageKey),
                name: last.content_name ?? last.content_id ?? "",
              })}
            </strong>
          </p>
          <p>
            {tf("gdWriteRevision", {
              previous: last.previous_revision,
              revision: last.revision,
              identity: last.identity,
            })}
          </p>
          <p className="muted">
            {tf("gdWriteBackup", { backup: last.backup })}
          </p>
          <button
            onClick={() => setSession((s) => ({ ...s, lastWrite: null }))}
          >
            {t("gdDismiss")}
          </button>
        </div>
      )}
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
          editing={editing.enabled}
          onClose={closeDraft}
          onApplied={(outcome) => {
            // Applied: the Draft is done (its staged images are now assets).
            setDraft(null);
            written(outcome);
          }}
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
                disabled={session.statusDraft != null}
                onClick={() => setSession((s) => ({ ...s, tab }))}
              >
                {tab === "STATUSES"
                  ? st("stTitle")
                  : tab === "UPDATES"
                    ? t("gdTabUpdates")
                    : t(tabLabel(tab))}
              </button>
            ))}
          </div>
          {opening && (
            <p role="status" className="muted">
              {t("gdOpening")}
            </p>
          )}
          {session.tab === "AUDIT" ? (
            <Audit
              onOpenInLibrary={onOpenInLibrary}
              onOpenJson={
                editing.enabled
                  ? (id, path) =>
                      void open(() => gameDataApi.editDraft(id), path)
                  : undefined
              }
            />
          ) : session.tab === "BACKUPS" ? (
            <BackupsTab editing={editing.enabled} onWritten={written} />
          ) : session.tab === "UPDATES" ? (
            <CatalogueUpdates editing={editing.enabled} onWritten={written} />
          ) : session.tab === "STATUSES" ? (
            <StatusesPanel
              editing={editing.enabled}
              draft={session.statusDraft ?? null}
              setDraft={(statusDraft) =>
                setSession((s) => ({ ...s, statusDraft }))
              }
              onWritten={written}
            />
          ) : (
            <CatalogueTab
              key={session.tab}
              category={session.tab}
              query={session.query[session.tab]}
              selected={session.selected[session.tab]}
              editing={editing.enabled}
              onQuery={(query) =>
                setSession((s) =>
                  s.tab === "AUDIT" ||
                  s.tab === "BACKUPS" ||
                  s.tab === "STATUSES" ||
                  s.tab === "UPDATES"
                    ? s
                    : { ...s, query: { ...s.query, [s.tab]: query } },
                )
              }
              onSelect={(id) =>
                setSession((s) =>
                  s.tab === "AUDIT" ||
                  s.tab === "BACKUPS" ||
                  s.tab === "STATUSES" ||
                  s.tab === "UPDATES"
                    ? s
                    : { ...s, selected: { ...s.selected, [s.tab]: id } },
                )
              }
              onOpen={(make) => void open(make)}
              onView={onOpenInLibrary}
              onWritten={written}
            />
          )}
        </>
      )}
    </section>
  );
}
