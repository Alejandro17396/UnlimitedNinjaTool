/** The Draft screen of the Game Data Manager: one Draft (in memory), its Form, its JSON, its
 * Validation and its Preview. There is no Apply: nothing here can change the catalogue. */
import { useEffect, useState, type Dispatch, type SetStateAction } from "react";
import type { Category } from "./api";
import { errorMessage } from "./api";
import { DraftForm, type FormContext } from "./DraftForm";
import {
  formatDocument,
  parseDocument,
  setAt,
  type Json,
  type JsonObject,
  type Path,
} from "./draftDocument";
import { EntityDetailView } from "./EntityDetailView";
import {
  gameDataApi,
  type Draft,
  type DraftEvaluation,
  type DraftKind,
  type DraftVocabulary,
  type Finding,
} from "./gameDataApi";
import { t, tf, type MessageKey } from "./i18n";

export type DraftPanel = "FORM" | "JSON" | "VALIDATION" | "PREVIEW";
const panels: DraftPanel[] = ["FORM", "JSON", "VALIDATION", "PREVIEW"];

/** A Draft being worked on, with what the screen needs around it. Memory only. */
export interface DraftSession {
  draft: Draft;
  /** The document when the Draft was opened: anything else is a change to confirm on close. */
  initial: string;
  /** EDIT: the stored definition, whose identities the form shows read-only. */
  original: JsonObject | null;
  panel: DraftPanel;
  /** What the JSON editor shows; may be temporarily broken while typing. */
  jsonText: string;
  evaluation?: DraftEvaluation;
  /** The document (and base revision) the evaluation is about. */
  evaluated?: string;
  evaluationError?: string;
}
export function openSession(draft: Draft): DraftSession {
  const parsed = parseDocument(draft.document);
  return {
    draft,
    initial: draft.document,
    original: draft.mode === "EDIT" && parsed.value ? parsed.value : null,
    panel: "FORM",
    jsonText: draft.document,
  };
}
const evaluationKey = (draft: Draft) =>
  `${draft.base_revision}\u0000${draft.document}`;

export const categoryOfKind = (kind: DraftKind): Category =>
  kind === "ninja_definition"
    ? "Ninjas"
    : kind === "equipment_set_definition"
      ? "Equipment"
      : "Accessories";

function IssueList({ issues }: { issues: Finding[] }) {
  if (issues.length === 0) return <p className="empty">{t("gdNoIssues")}</p>;
  return (
    <ul className="gdm-list gdd-issues" aria-label={t("gdPanelVALIDATION")}>
      {issues.map((issue, i) => (
        <li key={`${i}|${issue.code}|${issue.path ?? ""}`}>
          <div className="gdd-issue">
            <span className={`gdm-badge gdm-${issue.severity.toLowerCase()}`}>
              {t(`gdSev${issue.severity}` as MessageKey)}
            </span>
            <span className="gdm-line">
              <strong>{issue.code}</strong>
              <small>
                {[issue.entity_id, issue.path].filter(Boolean).join(" · ")}
              </small>
              <span className="gdd-message">{issue.message}</span>
            </span>
          </div>
        </li>
      ))}
    </ul>
  );
}

const show = (value: unknown) =>
  value === undefined || value === null
    ? t("gdDiffAbsent")
    : typeof value === "string"
      ? value
      : JSON.stringify(value);

function PreviewPanel({ session }: { session: DraftSession }) {
  const evaluation = session.evaluation!;
  const { change, impact } = evaluation;
  const id = evaluation.content_id ?? "?";
  const kind = t(`gdKind${session.draft.kind}` as MessageKey);
  const referenced =
    impact.collections.length +
    impact.saved_ninja_builds.length +
    impact.saved_equipment_loadouts.length +
    impact.saved_accessory_loadouts.length +
    impact.formations.length +
    impact.definitions.length;
  return (
    <div className="gdd-preview">
      <section aria-label={t("gdChange")}>
        <h3>{t("gdChange")}</h3>
        {change.mode === "CREATE" && <p>{tf("gdChangeCreate", { id })}</p>}
        {change.mode === "DUPLICATE" && (
          <p>
            {tf("gdChangeDuplicate", { id, source: change.target_id ?? "?" })}
          </p>
        )}
        {change.mode === "EDIT" &&
          (change.no_changes ? (
            <p className="gdm-ok" data-testid="no-changes">
              {t("gdChangeNone")}
            </p>
          ) : (
            <>
              <p>{tf("gdChangeEntries", { count: change.entries.length })}</p>
              {!change.canonical && <p className="muted">{t("gdChangeRaw")}</p>}
              <table className="gdd-diff" aria-label={t("gdChange")}>
                <thead>
                  <tr>
                    <th>{t("gdDiffPath")}</th>
                    <th>{t("gdDiffBefore")}</th>
                    <th>{t("gdDiffAfter")}</th>
                  </tr>
                </thead>
                <tbody>
                  {change.entries.map((entry) => (
                    <tr
                      key={entry.path}
                      className={`gdd-${entry.change.toLowerCase()}`}
                    >
                      <td>
                        <code>{entry.path}</code>
                      </td>
                      <td>{show(entry.before)}</td>
                      <td>{show(entry.after)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </>
          ))}
      </section>
      <section aria-label={t("gdImpact")}>
        <h3>{t("gdImpact")}</h3>
        {change.mode !== "EDIT" ? (
          <p className="muted">{t("gdImpactNone")}</p>
        ) : (
          <>
            <p data-testid="impact-line">
              {tf("gdImpactLine", {
                collections: impact.collections.length,
                builds: impact.saved_ninja_builds.length,
                equipment: impact.saved_equipment_loadouts.length,
                accessories: impact.saved_accessory_loadouts.length,
                formations: impact.formations.length,
                definitions: impact.definitions.length,
              })}
            </p>
            {impact.user_data_message && (
              <p className="gdm-bad">
                {tf("gdImpactUnavailable", {
                  message: impact.user_data_message,
                })}
              </p>
            )}
            {referenced > 0 && (
              <ul className="gdd-impact">
                {[
                  ...impact.collections,
                  ...impact.saved_ninja_builds,
                  ...impact.saved_equipment_loadouts,
                  ...impact.saved_accessory_loadouts,
                  ...impact.formations,
                  ...impact.definitions,
                ].map((r, i) => (
                  <li key={`${i}-${r.id}`}>{r.name}</li>
                ))}
              </ul>
            )}
            <p className="muted">{t("gdImpactNote")}</p>
          </>
        )}
      </section>
      <section aria-label={t("gdMedia")}>
        <h3>{t("gdMedia")}</h3>
        {evaluation.media.length === 0 ? (
          <p className="muted">{t("gdMediaNone")}</p>
        ) : (
          <ul className="gdd-media">
            {evaluation.media.map((m, i) => (
              <li key={`${m.entity_id}-${m.role}-${i}`}>
                <code>{m.entity_id}</code> · {m.role} ·{" "}
                <span
                  className={m.state === "PRESENT" ? "gdm-ok" : "gdm-warning"}
                >
                  {t(`gdMedia${m.state}` as MessageKey)}
                </span>
                {m.relative_path && <small> · {m.relative_path}</small>}
              </li>
            ))}
          </ul>
        )}
      </section>
      <section aria-label={t("gdPanelPREVIEW")} className="gdd-visual">
        {evaluation.preview ? (
          <EntityDetailView
            category={categoryOfKind(session.draft.kind)}
            detail={evaluation.preview}
            eyebrow={tf("gdPreviewEyebrow", { kind: kind.toUpperCase() })}
            note={t("gdPreviewNote")}
          />
        ) : (
          <p className="notice">{t("gdPreviewUnavailable")}</p>
        )}
      </section>
      <details className="section">
        <summary>{t("gdStoredDocument")}</summary>
        <pre className="gdd-document">{change.stored_document}</pre>
      </details>
    </div>
  );
}

export function DraftEditor({
  session,
  setSession,
  vocabulary,
  onClose,
}: {
  session: DraftSession;
  setSession: Dispatch<SetStateAction<DraftSession | null>>;
  vocabulary: DraftVocabulary | undefined;
  onClose: () => void;
}) {
  const [busy, setBusy] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const { draft } = session;
  const parsedJson = parseDocument(session.jsonText);
  const current = parseDocument(draft.document).value ?? {};
  const update = (fn: (s: DraftSession) => DraftSession) =>
    setSession((s) => (s ? fn(s) : s));
  const outdated =
    !session.evaluation || session.evaluated !== evaluationKey(draft);
  const dirty = draft.document !== session.initial;

  const validate = async (target: Draft = draft) => {
    setBusy(true);
    try {
      const evaluation = await gameDataApi.evaluateDraft(target);
      update((s) => ({
        ...s,
        evaluation,
        evaluated: evaluationKey(target),
        evaluationError: undefined,
      }));
    } catch (e) {
      update((s) => ({ ...s, evaluationError: errorMessage(e) }));
    } finally {
      setBusy(false);
    }
  };
  // A Draft is validated when it opens, and again when Validation/Preview is shown after changes.
  useEffect(() => {
    if (!session.evaluation && !busy) void validate();
  }, []);
  useEffect(() => {
    if (
      (session.panel === "VALIDATION" || session.panel === "PREVIEW") &&
      outdated &&
      !busy
    )
      void validate();
  }, [session.panel]);

  const ctx: FormContext = {
    document: current,
    original: session.original,
    mode: draft.mode,
    kind: draft.kind,
    vocabulary,
    // The form writes one path of the LATEST document (several writes in one event compose).
    set: (path: Path, value: Json | undefined) =>
      update((s) => {
        const latest = parseDocument(s.draft.document).value ?? {};
        const document = formatDocument(setAt(latest, path, value));
        return { ...s, draft: { ...s.draft, document }, jsonText: document };
      }),
  };
  const editJson = (text: string) =>
    update((s) => {
      const parsed = parseDocument(text);
      // Broken JSON never replaces the last valid Draft.
      return parsed.value
        ? { ...s, jsonText: text, draft: { ...s.draft, document: text } }
        : { ...s, jsonText: text };
    });
  const rebase = async () => {
    setBusy(true);
    try {
      const next = await gameDataApi.rebaseDraft(draft);
      update((s) => ({ ...s, draft: next }));
      setBusy(false);
      await validate(next);
    } catch (e) {
      update((s) => ({ ...s, evaluationError: errorMessage(e) }));
      setBusy(false);
    }
  };
  const reload = async () => {
    if (!draft.target_id) return;
    setBusy(true);
    try {
      const next = openSession(await gameDataApi.editDraft(draft.target_id));
      setSession(next);
      setBusy(false);
      await validate(next.draft);
    } catch (e) {
      update((s) => ({ ...s, evaluationError: errorMessage(e) }));
      setBusy(false);
    }
  };
  const importAsEdit = async () => {
    setBusy(true);
    try {
      const outcome = await gameDataApi.importDraft(
        draft.document,
        draft.origin_label ?? null,
        true,
      );
      if (outcome.draft) {
        const next = openSession(outcome.draft);
        setSession({ ...next, initial: session.initial });
        setBusy(false);
        await validate(outcome.draft);
      } else setBusy(false);
    } catch (e) {
      update((s) => ({ ...s, evaluationError: errorMessage(e) }));
      setBusy(false);
    }
  };
  const evaluation = session.evaluation;
  const status = outdated ? "NOT_VALIDATED" : evaluation!.status;
  const stale = evaluation?.stale && !outdated;
  const canImportAsEdit = (draft.import_issues ?? []).some(
    (i) => i.code === "IMPORT_ID_EXISTS",
  );
  const kind = t(`gdKind${draft.kind}` as MessageKey);

  return (
    <section className="gdd" aria-label={t("gdDraft")}>
      <header className="gdd-header">
        <div>
          <span className="eyebrow">
            {t("gdDraft")} · {t(`gdMode${draft.mode}` as MessageKey)} · {kind}
          </span>
          <h2>{evaluation?.name ?? String(current.name ?? "")}</h2>
          <p className="muted gdd-meta">
            <code>{String(current.id ?? "")}</code>
            <span>{tf("gdDraftBase", { revision: draft.base_revision })}</span>
            {draft.mode === "EDIT" && draft.target_id && (
              <span>{tf("gdDraftTarget", { id: draft.target_id })}</span>
            )}
            {draft.mode === "DUPLICATE" && draft.target_id && (
              <span>{tf("gdDraftSource", { id: draft.target_id })}</span>
            )}
            {draft.origin !== "MANUAL" && (
              <span>
                {draft.origin_label
                  ? tf("gdDraftOrigin", { label: draft.origin_label })
                  : t("gdDraftOriginPasted")}
              </span>
            )}
          </p>
        </div>
        <div className="gdd-actions">
          <span
            className={`gdd-status gdd-status-${status.toLowerCase()}`}
            role="status"
            aria-label={t("gdStatus")}
            data-testid="draft-status"
          >
            {t(`gdStatus${status}` as MessageKey)}
          </span>
          <button
            className="primary"
            disabled={busy}
            onClick={() => void validate()}
          >
            {busy ? t("gdValidating") : t("gdValidate")}
          </button>
          <button
            onClick={() => (dirty ? setConfirming(true) : onClose())}
            disabled={busy}
          >
            {t("gdClose")}
          </button>
        </div>
      </header>
      <p className="notice">{t("gdDraftNotApplied")}</p>
      {confirming && (
        <div
          className="gdd-confirm"
          role="alertdialog"
          aria-label={t("gdDiscardTitle")}
        >
          <strong>{t("gdDiscardTitle")}</strong>
          <p>{t("gdDiscardText")}</p>
          <button className="primary" onClick={onClose}>
            {t("gdDiscard")}
          </button>
          <button onClick={() => setConfirming(false)}>
            {t("gdKeepEditing")}
          </button>
        </div>
      )}
      {session.evaluationError && (
        <div className="error" role="alert">
          {tf("gdEvaluationFailed", { message: session.evaluationError })}
        </div>
      )}
      {outdated && evaluation && (
        <p className="muted" data-testid="draft-outdated">
          {t("gdOutdated")}
        </p>
      )}
      {stale && (
        <div className="notice gdd-stale" data-testid="draft-stale">
          <p>
            {tf("gdStale", {
              base: evaluation!.base_revision,
              current: evaluation!.current_revision,
            })}
          </p>
          <button disabled={busy} onClick={() => void rebase()}>
            {t("gdRebase")}
          </button>
          {draft.mode === "EDIT" && (
            <button disabled={busy} onClick={() => void reload()}>
              {t("gdReload")}
            </button>
          )}
        </div>
      )}
      {canImportAsEdit && draft.mode === "CREATE" && (
        <div className="notice">
          <button disabled={busy} onClick={() => void importAsEdit()}>
            {t("gdImportAsEdit")}
          </button>
        </div>
      )}
      <div className="detail-tabs" role="tablist" aria-label={t("gdDraft")}>
        {panels.map((panel) => (
          <button
            key={panel}
            role="tab"
            aria-selected={session.panel === panel}
            onClick={() => update((s) => ({ ...s, panel }))}
          >
            {t(`gdPanel${panel}` as MessageKey)}
            {panel === "VALIDATION" && evaluation && !outdated
              ? ` (${evaluation.summary.errors}/${evaluation.summary.warnings})`
              : ""}
          </button>
        ))}
      </div>
      {session.panel === "FORM" && <DraftForm ctx={ctx} />}
      {session.panel === "JSON" && (
        <div className="gdd-json">
          <p className="muted">{t("gdJsonHelp")}</p>
          <label className="gdf-field">
            {t("gdJsonLabel")}
            <textarea
              className="gdd-json-text"
              spellCheck={false}
              value={session.jsonText}
              aria-invalid={parsedJson.error ? true : undefined}
              onChange={(e) => editJson(e.target.value)}
            />
          </label>
          {parsedJson.error ? (
            <p className="gdm-bad" role="alert" data-testid="json-error">
              {tf("gdJsonBroken", { error: parsedJson.error })}
            </p>
          ) : (
            <p className="gdm-ok">{t("gdJsonValid")}</p>
          )}
          <button
            disabled={!!parsedJson.error}
            onClick={() =>
              parsedJson.value && editJson(formatDocument(parsedJson.value))
            }
          >
            {t("gdJsonFormat")}
          </button>
        </div>
      )}
      {session.panel === "VALIDATION" &&
        (evaluation && !outdated ? (
          <IssueList issues={evaluation.issues} />
        ) : (
          <p role="status" className="muted">
            {busy ? t("gdValidating") : t("gdValidateFirst")}
          </p>
        ))}
      {session.panel === "PREVIEW" &&
        (evaluation && !outdated ? (
          <PreviewPanel session={session} />
        ) : (
          <p role="status" className="muted">
            {busy ? t("gdValidating") : t("gdValidateFirst")}
          </p>
        ))}
    </section>
  );
}
