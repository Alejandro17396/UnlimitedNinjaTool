import { displayLabel } from "./i18n/presentation";
import { useEffect, useRef, useState, type RefObject } from "react";
import {
  errorMessage,
  savedNinjaApi,
  type NinjaBuildDraft,
  type ReplaceCandidate,
  type SavedNinjaApi,
  type SavedNinjaBuild,
  type FormationIssue,
} from "./api";
import { t, tf, useUiTextState } from "./i18n";
import { Media } from "./Media";
import { Modal, when } from "./SavedDialogs";
import { useEvaluation } from "./useEvaluation";

/**
 * Saves ONE Ninja as an individual Saved Ninja Build and says what happened, without knowing why:
 * it never replaces or removes anything and never saves the Formation. The host that opened it
 * decides what a success, a cancellation or a late answer means. Closing it (Escape, Cancel, the
 * scrim) cancels, even while a save is in flight; a save that finishes after that is only reported
 * through `onLate`, because the copy may exist and nothing may then be done on its account.
 */
export function SaveNinjaDialog({
  build,
  title = t("fbSaveNinjaTitle"),
  preferredId,
  intro,
  restore,
  api = savedNinjaApi,
  onSaved,
  onCancel,
  onLate,
}: {
  /** The build captured when the user chose to save: what is stored, whatever happens after. */
  build: NinjaBuildDraft;
  title?: string;
  preferredId?: number;
  intro?: string;
  restore: RefObject<HTMLElement | null>;
  api?: Pick<SavedNinjaApi, "create" | "list" | "update">;
  onSaved: (saved: SavedNinjaBuild) => void;
  onCancel: () => void;
  onLate?: (saved: SavedNinjaBuild) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [target, setTarget] = useState(preferredId);
  const [name, setName] = useState("");
  const listing = useEvaluation(true, () => api.list());
  const options =
    listing.result?.filter(
      (item) => item.ninja.character_id === build.profile.character_id,
    ) ?? [];
  const selected = options.find((item) => item.id === target);
  const [error, setError] = useUiTextState();
  const live = useRef(true);
  const sending = useRef(false);
  useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);
  const cancel = () => {
    live.current = false;
    onCancel();
  };
  function submit() {
    // One save at a time: a double submit never creates two copies.
    if (sending.current || (target === undefined ? !name.trim() : !selected))
      return;
    sending.current = true;
    setBusy(true);
    setError("");
    const request =
      target === undefined
        ? api.create(name.trim(), build)
        : api.update(target, build);
    request
      .then((saved) => {
        sending.current = false;
        if (!live.current) {
          onLate?.(saved);
          return;
        }
        setBusy(false);
        onSaved(saved);
      })
      .catch((e) => {
        sending.current = false;
        if (!live.current) return;
        setBusy(false);
        setError(() => errorMessage(e));
      });
  }
  return (
    <Modal title={title} role="dialog" restore={restore} onCancel={cancel}>
      <form
        className="ninja-save-form"
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        {intro && <p className="muted">{intro}</p>}
        <label>
          {t("ninjaSaveTarget")}{" "}
          <select
            value={target ?? ""}
            disabled={busy}
            onChange={(event) =>
              setTarget(
                event.target.value ? Number(event.target.value) : undefined,
              )
            }
          >
            <option value="">{t("ninjaSaveAs")}</option>
            {target !== undefined && !selected && (
              <option value={target} disabled>
                #{target}
              </option>
            )}
            {options.map((item) => (
              <option key={item.id} value={item.id}>
                {item.name} · #{item.id} · {when(item.updated_at)}
              </option>
            ))}
          </select>
        </label>
        {listing.error && (
          <p role="alert">
            {listing.error}{" "}
            <button type="button" onClick={listing.retry}>
              {t("retry")}
            </button>
          </p>
        )}
        {target === undefined && (
          <label>
            {t("svName")}{" "}
            <input
              value={name}
              maxLength={80}
              disabled={busy}
              onChange={(event) => setName(event.target.value)}
            />
          </label>
        )}
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" onClick={cancel}>
            {t("svCancel")}
          </button>
          <button
            type="submit"
            className="primary"
            disabled={busy || (target === undefined ? !name.trim() : !selected)}
          >
            {t(target === undefined ? "svSave" : "svUpdateConfirm")}
          </button>
        </div>
      </form>
    </Modal>
  );
}

/**
 * The three ways out of destroying a member's whole configuration. Nothing here changes the
 * Formation: the host does, and only for the option the user picks.
 */
export function ProtectDialog({
  kind,
  name,
  busy,
  error,
  restore,
  onCancel,
  onContinue,
  onSaveAndContinue,
}: {
  kind: "replace" | "remove";
  name: string;
  busy: boolean;
  error: string;
  restore: RefObject<HTMLElement | null>;
  onCancel: () => void;
  onContinue: () => void;
  onSaveAndContinue: () => void;
}) {
  const replace = kind === "replace";
  return (
    <Modal
      title={tf(replace ? "fbReplaceTitle" : "fbRemoveTitle", { name })}
      role="alertdialog"
      restore={restore}
      onCancel={onCancel}
    >
      <p>{t(replace ? "fbReplaceBody" : "fbRemoveBody")}</p>
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      <div className="modal-actions protect-actions">
        <button type="button" onClick={onCancel}>
          {t("svCancel")}
        </button>
        <button
          type="button"
          className="danger"
          disabled={busy}
          onClick={onContinue}
        >
          {t(replace ? "fbReplaceWithout" : "fbRemoveWithout")}
        </button>
        <button
          type="button"
          className="primary"
          disabled={busy}
          onClick={onSaveAndContinue}
        >
          {t(replace ? "fbReplaceSave" : "fbRemoveSave")}
        </button>
      </div>
    </Modal>
  );
}

/**
 * Why a Ninja cannot be added, as Rust said it, and who could leave. It only informs and lets the
 * user choose: nothing is removed or replaced by opening it or by looking at it.
 */
export function CapacityDialog({
  name,
  issues,
  candidates,
  restore,
  onCancel,
  onReplace,
}: {
  name: string;
  issues: FormationIssue[];
  candidates: ReplaceCandidate[];
  restore: RefObject<HTMLElement | null>;
  onCancel: () => void;
  onReplace: (candidate: ReplaceCandidate) => void;
}) {
  return (
    <Modal
      title={tf("fbCannotAddTitle", { name })}
      role="alertdialog"
      restore={restore}
      onCancel={onCancel}
    >
      <ul className="formation-reasons">
        {issues.map((issue, i) => (
          <li key={`${issue.code}-${i}`}>{issue.message}</li>
        ))}
      </ul>
      {candidates.length > 0 ? (
        <>
          <p>{t("fbReplaceCandidates")}</p>
          <ul className="replace-candidates">
            {candidates.map((c) => (
              <li key={c.member_id}>
                <Media
                  id={c.portrait_id}
                  name={c.name}
                  className="candidate-portrait"
                />
                <span>
                  <b>{c.name}</b>{" "}
                  <small className="muted">
                    {c.role ? displayLabel(c.role.label) : undefined} ·{" "}
                    {tf("fbMemberN", { n: c.position + 1 })}
                  </small>
                </span>
                <button type="button" onClick={() => onReplace(c)}>
                  {tf("fbReplaceNamed", { name: c.name })}
                </button>
              </li>
            ))}
          </ul>
        </>
      ) : (
        <p className="muted">{t("fbNoCandidates")}</p>
      )}
      <div className="modal-actions">
        <button type="button" onClick={onCancel}>
          {t("svCancel")}
        </button>
      </div>
    </Modal>
  );
}
