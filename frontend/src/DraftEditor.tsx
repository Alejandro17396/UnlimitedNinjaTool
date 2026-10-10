/** The Draft screen of the Game Data Manager: one Draft (in memory), its Form, its Images, its
 * JSON, its Validation and its Preview, where a valid Draft is applied after a confirmation.
 * Apply is the only way from a Draft to the catalogue: nothing is saved while editing. */
import {
  useEffect,
  useRef,
  useState,
  type Dispatch,
  type SetStateAction,
} from "react";
import type { Category } from "./api";
import { assetUrl, errorMessage } from "./api";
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
  stagedSource,
  type AssetRole,
  type Draft,
  type DraftEvaluation,
  type DraftKind,
  type DraftMediaChange,
  type DraftVocabulary,
  type Finding,
  type MediaSource,
  type WriteOutcome,
  type WriteRefusal,
} from "./gameDataApi";
import { t, tf, type MessageKey, useUiTextState } from "./i18n";
import { Media } from "./Media";
import { issueHelp, issueLabel } from "./issueLabels";
import { RecordedEntries } from "./RecordedEntries";
import { RefusalBox } from "./RefusalBox";

export type DraftPanel = "FORM" | "IMAGES" | "JSON" | "VALIDATION" | "PREVIEW";
const panels: DraftPanel[] = [
  "FORM",
  "IMAGES",
  "JSON",
  "VALIDATION",
  "PREVIEW",
];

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
  /** JSON pointer of the entry the JSON panel shows selected (from a finding's Open in JSON). */
  jsonFocus?: string;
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
/** Where the entry at `pointer` is in the JSON text: the span of its `note` (or first string
 * field) as written in the text, located by its exact JSON encoding. Null when not found. */
export function locateEntry(
  text: string,
  document: JsonObject,
  pointer: string,
): [number, number] | null {
  let value: Json | undefined = document;
  for (const part of pointer.split("/").slice(1)) {
    const key = part.replace(/~1/g, "/").replace(/~0/g, "~");
    if (Array.isArray(value)) value = value[Number(key)];
    else if (value && typeof value === "object") value = value[key];
    else return null;
  }
  if (!value || typeof value !== "object" || Array.isArray(value)) return null;
  const entry = value as JsonObject;
  const field =
    typeof entry.note === "string"
      ? entry.note
      : Object.values(entry).find((v) => typeof v === "string");
  if (typeof field !== "string" || !field) return null;
  const needle = JSON.stringify(field);
  const start = text.indexOf(needle);
  return start < 0 ? null : [start, start + needle.length];
}

/** What an evaluation is about: the revision, the document AND the image changes. */
const evaluationKey = (draft: Draft) =>
  `${draft.base_revision}\u0000${draft.document}\u0000${JSON.stringify(draft.media ?? [])}`;

export const categoryOfKind = (kind: DraftKind): Category =>
  kind === "ninja_definition"
    ? "Ninjas"
    : kind === "equipment_set_definition"
      ? "Equipment"
      : "Accessories";

function IssueList({
  issues,
  onOpenJson,
}: {
  issues: Finding[];
  onOpenJson: (path: string) => void;
}) {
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
              <strong>{issueLabel(issue.code)}</strong>
              <small>
                {[
                  issueLabel(issue.code) !== issue.code ? issue.code : null,
                  issue.entity_id,
                  issue.path,
                ]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
              <span className="gdd-message">{issue.message}</span>
              {issueHelp(issue.code) && (
                <span className="gdd-message muted" data-testid="issue-help">
                  {issueHelp(issue.code)}
                </span>
              )}
            </span>
          </div>
          {issue.records && issue.records.length > 0 && (
            <RecordedEntries records={issue.records} onOpenJson={onOpenJson} />
          )}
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

/** The image slots of a definition: the Ninja's three roles, or each piece's item image (the
 * image belongs to the piece and is shared by its stages; bonuses have no image). */
interface ImageSlot {
  entity: string;
  label: string;
  role: AssetRole;
}
function imageSlots(kind: DraftKind, document: JsonObject): ImageSlot[] {
  const id = typeof document.id === "string" ? document.id : "";
  if (kind === "ninja_definition")
    return (["PORTRAIT", "STATS_CARD", "SKILL_PREVIEW"] as AssetRole[]).map(
      (role) => ({ entity: id, label: String(document.name ?? id), role }),
    );
  const pieces = Array.isArray(document.pieces) ? document.pieces : [];
  return pieces.flatMap((piece) => {
    if (!piece || typeof piece !== "object" || Array.isArray(piece)) return [];
    const p = piece as JsonObject;
    if (typeof p.id !== "string") return [];
    const name = typeof p.name === "string" ? p.name : "";
    const slot = typeof p.slot === "string" ? p.slot : "";
    const kindLabel = typeof p.weapon_kind === "string" ? p.weapon_kind : "";
    return [
      {
        entity: p.id,
        label: [name, slot, kindLabel].filter(Boolean).join(" · ") || p.id,
        role: "ITEM_IMAGE" as AssetRole,
      },
    ];
  });
}
const stagedName = (source: MediaSource | null | undefined) =>
  source?.kind === "STAGED" ? `${source.sha256}.${source.extension}` : null;

function ImagesPanel({
  session,
  editing,
  setMedia,
}: {
  session: DraftSession;
  editing: boolean;
  /** Sets (or, with `undefined`, undoes) the change of one slot. */
  setMedia: (
    entity: string,
    role: AssetRole,
    source: MediaSource | null | undefined,
  ) => void;
}) {
  const [busy, setBusy] = useState("");
  const [error, setError] = useUiTextState();
  const document = parseDocument(session.draft.document).value ?? {};
  const slots = imageSlots(session.draft.kind, document);
  const changes = session.draft.media ?? [];
  // The links as stored / last evaluated (a slot without a change shows what is linked now).
  const linked = (entity: string, role: string) =>
    session.evaluation?.media.find(
      (m) => m.entity_id === entity && m.role === role && !m.staged_file,
    );
  const choose = async (slot: ImageSlot) => {
    const key = `${slot.entity}|${slot.role}`;
    setBusy(key);
    setError("");
    try {
      const image = await gameDataApi.pickImage();
      if (image) setMedia(slot.entity, slot.role, stagedSource(image));
    } catch (e) {
      setError(() => errorMessage(e));
    } finally {
      setBusy("");
    }
  };
  if (slots.length === 0) return <p className="muted">{t("gdImagesNone")}</p>;
  return (
    <div className="gdd-images">
      <p className="muted">{t("gdImagesHelp")}</p>
      {!editing && <p className="notice">{t("gdImagesReadOnly")}</p>}
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      <ul className="gdd-image-slots">
        {slots.map((slot) => {
          const key = `${slot.entity}|${slot.role}`;
          const change = changes.find(
            (c) => c.entity_id === slot.entity && c.role === slot.role,
          );
          const current = linked(slot.entity, slot.role);
          const staged = stagedName(change?.source);
          const state = change
            ? change.source === null
              ? "REMOVED"
              : staged
                ? "STAGED"
                : "RESTORED"
            : current
              ? current.state === "PRESENT"
                ? "PRESENT"
                : "MISSING"
              : session.evaluation
                ? "NONE"
                : "UNKNOWN";
          return (
            <li key={key} data-testid={`image-slot-${slot.role}`}>
              <div className="gdd-image-preview">
                {staged ? (
                  <img
                    src={assetUrl(`staged/${staged}`)}
                    alt={`${slot.label} · ${t(`gdRole${slot.role}` as MessageKey)}`}
                  />
                ) : change?.source?.kind === "REGISTERED" ? (
                  <Media id={change.source.asset.id} name={slot.label} />
                ) : change?.source === null ? (
                  <span className="media-placeholder">✕</span>
                ) : (
                  <Media id={current?.asset_id} name={slot.label} />
                )}
              </div>
              <div className="gdd-image-info">
                <strong>{t(`gdRole${slot.role}` as MessageKey)}</strong>
                <small>{slot.label}</small>
                <span
                  className={`gdm-badge ${state === "PRESENT" || state === "STAGED" || state === "RESTORED" ? "gdm-ok" : "gdm-warning"}`}
                >
                  {t(`gdImage${state}` as MessageKey)}
                </span>
                {change?.source?.kind === "STAGED" && (
                  <small className="muted">
                    {tf("gdImageStagedInfo", {
                      name: change.source.file_name ?? staged ?? "",
                      type: change.source.media_type,
                      size: (change.source.size / 1_048_576).toFixed(2),
                    })}
                  </small>
                )}
                {editing && (
                  <div className="gdm-actions">
                    <button
                      disabled={busy !== ""}
                      onClick={() => void choose(slot)}
                    >
                      {busy === key
                        ? t("gdImageChoosing")
                        : current || change?.source
                          ? t("gdImageReplace")
                          : t("gdImageChoose")}
                    </button>
                    {(current || change?.source) && (
                      <button
                        disabled={busy !== ""}
                        onClick={() => setMedia(slot.entity, slot.role, null)}
                      >
                        {t("gdImageRemove")}
                      </button>
                    )}
                    {change && (
                      <button
                        disabled={busy !== ""}
                        onClick={() =>
                          setMedia(slot.entity, slot.role, undefined)
                        }
                      >
                        {t("gdImageUndo")}
                      </button>
                    )}
                  </div>
                )}
              </div>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/** Apply: only for a Draft that is valid, not stale and changes something, with data editing on;
 * a confirmation shows what will be stored. Warnings must be acknowledged; errors block. */
function ApplySection({
  session,
  editing,
  onApplied,
}: {
  session: DraftSession;
  editing: boolean;
  onApplied: (outcome: WriteOutcome) => void;
}) {
  const evaluation = session.evaluation!;
  const [confirming, setConfirming] = useState(false);
  const [reviewed, setReviewed] = useState(false);
  const [applying, setApplying] = useState(false);
  const [refusal, setRefusal] = useState<WriteRefusal | null>(null);
  const [error, setError] = useUiTextState();
  const inFlight = useRef(false);
  const warnings = evaluation.issues.filter((i) => i.severity === "WARNING");
  const ready =
    evaluation.status === "READY" || evaluation.status === "HAS_WARNINGS";
  if (!editing)
    return (
      <section className="gdd-apply" aria-label={t("gdApply")}>
        <p className="notice">{t("gdApplyNeedsEditing")}</p>
      </section>
    );
  if (!ready)
    return (
      <section className="gdd-apply" aria-label={t("gdApply")}>
        <p className="muted" data-testid="apply-unavailable">
          {t(`gdApplyBlocked${evaluation.status}` as MessageKey)}
        </p>
      </section>
    );
  const apply = async () => {
    if (inFlight.current) return;
    inFlight.current = true;
    setApplying(true);
    setRefusal(null);
    setError("");
    try {
      const response = await gameDataApi.applyDraft(
        session.draft,
        warnings.length > 0,
      );
      if (response.outcome) onApplied(response.outcome);
      else if (response.refusal) {
        setRefusal(response.refusal);
        setConfirming(false);
      }
    } catch (e) {
      setError(() => errorMessage(e));
    } finally {
      inFlight.current = false;
      setApplying(false);
    }
  };
  const { change, impact } = evaluation;
  const media = change.media ?? [];
  const mode =
    session.draft.origin === "RESTORE_ORIGINAL"
      ? t("gdOperationRESTORE_ORIGINAL")
      : t(`gdOperation${session.draft.mode}` as MessageKey);
  return (
    <section className="gdd-apply" aria-label={t("gdApply")}>
      {refusal && <RefusalBox refusal={refusal} />}
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      {!confirming ? (
        <button
          className="primary"
          onClick={() => {
            setReviewed(false);
            setConfirming(true);
          }}
        >
          {t("gdApplyOpen")}
        </button>
      ) : (
        <div
          className="gdd-confirm gdd-apply-summary"
          role="alertdialog"
          aria-label={t("gdApplyTitle")}
        >
          <strong>{t("gdApplyTitle")}</strong>
          <dl className="fields">
            <dt>{t("gdApplyOperation")}</dt>
            <dd>{mode}</dd>
            <dt>{t("gdApplyEntity")}</dt>
            <dd>
              {evaluation.name} <code>{evaluation.content_id}</code>
            </dd>
            <dt>{t("gdApplyRevision")}</dt>
            <dd>
              {tf("gdApplyRevisionValue", {
                current: evaluation.current_revision,
                next: evaluation.current_revision + 1,
              })}
            </dd>
            <dt>{t("gdApplyChanges")}</dt>
            <dd>
              {change.mode === "EDIT"
                ? tf("gdChangeEntries", { count: change.entries.length })
                : t("gdApplyNewDefinition")}
              {change.mode === "EDIT" && change.entries.length > 0 && (
                <ul>
                  {change.entries.slice(0, 8).map((e) => (
                    <li key={e.path}>
                      <code>{e.path}</code>
                    </li>
                  ))}
                  {change.entries.length > 8 && <li>…</li>}
                </ul>
              )}
            </dd>
            <dt>{t("gdApplyImages")}</dt>
            <dd>
              {media.length === 0 ? (
                t("gdApplyNoImages")
              ) : (
                <ul data-testid="apply-images">
                  {media.map((m) => (
                    <li key={`${m.entity_id}|${m.role}`}>
                      {t(`gdImageChange${m.change}` as MessageKey)} ·{" "}
                      {t(`gdRole${m.role}` as MessageKey)} ·{" "}
                      <code>{m.entity_id}</code>
                      {m.staged && ` · ${t("gdImageSTAGED")}`}
                    </li>
                  ))}
                </ul>
              )}
            </dd>
            {change.mode === "EDIT" && (
              <>
                <dt>{t("gdImpact")}</dt>
                <dd>
                  {tf("gdImpactLine", {
                    collections: impact.collections.length,
                    builds: impact.saved_ninja_builds.length,
                    equipment: impact.saved_equipment_loadouts.length,
                    accessories: impact.saved_accessory_loadouts.length,
                    formations: impact.formations.length,
                    definitions: impact.definitions.length,
                  })}
                </dd>
              </>
            )}
          </dl>
          {warnings.length > 0 && (
            <div className="gdd-apply-warnings">
              <p>{tf("gdApplyWarnings", { count: warnings.length })}</p>
              <ul>
                {warnings.map((w, i) => (
                  <li key={i}>
                    <code>{w.code}</code> {w.message}
                  </li>
                ))}
              </ul>
              <label>
                <input
                  type="checkbox"
                  checked={reviewed}
                  onChange={(e) => setReviewed(e.target.checked)}
                />{" "}
                {t("gdApplyWarningsReviewed")}
              </label>
            </div>
          )}
          <p className="muted">{t("gdBackupFirst")}</p>
          <button
            className="primary"
            disabled={applying || (warnings.length > 0 && !reviewed)}
            onClick={() => void apply()}
          >
            {applying ? t("gdApplying") : t("gdApplyConfirm")}
          </button>
          <button disabled={applying} onClick={() => setConfirming(false)}>
            {t("gdCancel")}
          </button>
        </div>
      )}
    </section>
  );
}

function PreviewPanel({
  session,
  editing,
  onApplied,
}: {
  session: DraftSession;
  editing: boolean;
  onApplied: (outcome: WriteOutcome) => void;
}) {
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
                {m.staged_file ? (
                  <small> · {t("gdMediaStaged")}</small>
                ) : (
                  m.relative_path && <small> · {m.relative_path}</small>
                )}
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
      <ApplySection session={session} editing={editing} onApplied={onApplied} />
    </div>
  );
}

/** When the form renames the definition or a piece (only possible in a new definition), its image
 * changes follow the new ID. */
function remapMedia(
  media: DraftMediaChange[] | undefined,
  before: JsonObject,
  after: JsonObject,
): DraftMediaChange[] | undefined {
  if (!media || media.length === 0) return media;
  const renames = new Map<string, string>();
  if (typeof before.id === "string" && typeof after.id === "string")
    renames.set(before.id, after.id);
  const pieces = (doc: JsonObject) =>
    Array.isArray(doc.pieces) ? (doc.pieces as Json[]) : [];
  pieces(before).forEach((piece, i) => {
    const next = pieces(after)[i];
    const id = (p: Json | undefined) =>
      p && typeof p === "object" && !Array.isArray(p) ? p.id : undefined;
    const [old, now] = [id(piece), id(next)];
    if (typeof old === "string" && typeof now === "string")
      renames.set(old, now);
  });
  return media.map((change) => ({
    ...change,
    entity_id: renames.get(change.entity_id) ?? change.entity_id,
  }));
}

export function DraftEditor({
  session,
  setSession,
  vocabulary,
  editing = false,
  onClose,
  onApplied = () => undefined,
}: {
  session: DraftSession;
  setSession: Dispatch<SetStateAction<DraftSession | null>>;
  vocabulary: DraftVocabulary | undefined;
  /** Data editing is enabled: images can be chosen and the Draft applied. */
  editing?: boolean;
  onClose: () => void;
  /** The Draft was applied: the catalogue is at `outcome.revision`. */
  onApplied?: (outcome: WriteOutcome) => void;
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

  // Only the answer for the latest request is kept: an evaluation of an older version of the
  // Draft that arrives late never replaces a newer one.
  const requested = useRef("");
  const inFlight = useRef(0);
  const validate = async (target: Draft = draft) => {
    const key = evaluationKey(target);
    requested.current = key;
    inFlight.current += 1;
    setBusy(true);
    try {
      const evaluation = await gameDataApi.evaluateDraft(target);
      if (requested.current === key)
        update((s) => ({
          ...s,
          evaluation,
          evaluated: key,
          evaluationError: undefined,
        }));
    } catch (e) {
      if (requested.current === key)
        update((s) => ({ ...s, evaluationError: errorMessage(e) }));
    } finally {
      inFlight.current -= 1;
      if (inFlight.current === 0) setBusy(false);
    }
  };
  // A Draft is validated when it opens, and again whenever Validation, Preview or Images is shown
  // with changes not validated yet (also once a validation still running finishes). A version that
  // was already asked for is not asked again automatically (Validate does).
  const currentKey = evaluationKey(draft);
  useEffect(() => {
    if (!session.evaluation && !busy) void validate();
  }, []);
  useEffect(() => {
    if (
      (session.panel === "VALIDATION" ||
        session.panel === "PREVIEW" ||
        session.panel === "IMAGES") &&
      outdated &&
      !busy &&
      requested.current !== currentKey
    )
      void validate();
  }, [session.panel, currentKey, busy]);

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
        const next = setAt(latest, path, value);
        const document = formatDocument(next);
        const media =
          next && typeof next === "object" && !Array.isArray(next)
            ? remapMedia(s.draft.media, latest, next)
            : s.draft.media;
        return {
          ...s,
          draft: { ...s.draft, document, media },
          jsonText: document,
        };
      }),
  };
  // One change per image slot; `undefined` undoes the slot's change. A staged file no longer
  // named by the Draft is discarded from the staging area.
  const setMedia = (
    entity: string,
    role: AssetRole,
    source: MediaSource | null | undefined,
  ) => {
    const previous = (draft.media ?? []).find(
      (c) => c.entity_id === entity && c.role === role,
    );
    const others = (draft.media ?? []).filter(
      (c) => !(c.entity_id === entity && c.role === role),
    );
    const media =
      source === undefined
        ? others
        : [...others, { entity_id: entity, role, source }];
    update((s) => ({ ...s, draft: { ...s.draft, media } }));
    const dropped = stagedName(previous?.source);
    if (
      dropped &&
      dropped !== stagedName(source) &&
      !media.some((c) => stagedName(c.source) === dropped)
    )
      void gameDataApi.discardStaged([dropped]).catch(() => undefined);
  };
  // Open in JSON: the JSON panel at the entry, its text selected (when it can be located).
  const jsonArea = useRef<HTMLTextAreaElement>(null);
  const focusSpan =
    session.jsonFocus && parsedJson.value
      ? locateEntry(session.jsonText, parsedJson.value, session.jsonFocus)
      : null;
  useEffect(() => {
    const area = jsonArea.current;
    if (session.panel !== "JSON" || !area || !focusSpan) return;
    area.focus();
    area.setSelectionRange(focusSpan[0], focusSpan[1]);
    // Bring the selection into view: the lines before it, at the textarea's line height.
    const line = session.jsonText.slice(0, focusSpan[0]).split("\n").length;
    const height = parseFloat(getComputedStyle(area).lineHeight) || 16;
    area.scrollTop = Math.max(0, (line - 3) * height);
  }, [session.panel, session.jsonFocus]);
  const openJson = (path: string) =>
    update((s) => ({ ...s, panel: "JSON", jsonFocus: path }));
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
      {draft.origin === "RESTORE_ORIGINAL" && (
        <p className="notice" data-testid="restore-original-note">
          {tf("gdRestoreOriginalNote", { label: draft.origin_label ?? "" })}
        </p>
      )}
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
      {session.panel === "IMAGES" && (
        <ImagesPanel session={session} editing={editing} setMedia={setMedia} />
      )}
      {session.panel === "JSON" && (
        <div className="gdd-json">
          <p className="muted">{t("gdJsonHelp")}</p>
          {session.jsonFocus && (
            <div className="notice gdd-json-focus" data-testid="json-focus">
              <p>
                {tf(focusSpan ? "gdJsonFocus" : "gdJsonFocusNotFound", {
                  path: session.jsonFocus,
                })}
              </p>
              <button
                onClick={() => update((s) => ({ ...s, jsonFocus: undefined }))}
              >
                {t("gdJsonFocusClear")}
              </button>
            </div>
          )}
          <label className="gdf-field">
            {t("gdJsonLabel")}
            <textarea
              ref={jsonArea}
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
          <IssueList issues={evaluation.issues} onOpenJson={openJson} />
        ) : (
          <p role="status" className="muted">
            {busy ? t("gdValidating") : t("gdValidateFirst")}
          </p>
        ))}
      {session.panel === "PREVIEW" &&
        (evaluation && !outdated ? (
          <PreviewPanel
            session={session}
            editing={editing}
            onApplied={onApplied}
          />
        ) : (
          <p role="status" className="muted">
            {busy ? t("gdValidating") : t("gdValidateFirst")}
          </p>
        ))}
    </section>
  );
}
