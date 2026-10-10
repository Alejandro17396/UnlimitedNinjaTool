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
import { Modal, NameDialog } from "./SavedDialogs";

/**
 * Saves ONE Ninja as an individual Saved Ninja Build and says what happened, without knowing why:
 * it never replaces or removes anything and never saves the Formation. The host that opened it
 * decides what a success, a cancellation or a late answer means. Closing it (Escape, Cancel, the
 * scrim) cancels, even while a save is in flight; a save that finishes after that is only reported
 * through `onLate`, because the copy may exist and nothing may then be done on its account.
 */
export function SaveNinjaDialog({
  build,
  intro,
  restore,
  api = savedNinjaApi,
  onSaved,
  onCancel,
  onLate,
}: {
  /** The build captured when the user chose to save: what is stored, whatever happens after. */
  build: NinjaBuildDraft;
  intro?: string;
  restore: RefObject<HTMLElement | null>;
  api?: Pick<SavedNinjaApi, "create">;
  onSaved: (saved: SavedNinjaBuild) => void;
  onCancel: () => void;
  onLate?: (saved: SavedNinjaBuild) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useUiTextState();
  const live = useRef(true);
  const sending = useRef(false);
  useEffect(
    () => () => {
      live.current = false;
    },
    [],
  );
  const cancel = () => {
    live.current = false;
    onCancel();
  };
  function submit(name: string) {
    // One save at a time: a double submit never creates two copies.
    if (sending.current) return;
    sending.current = true;
    setBusy(true);
    setError("");
    api
      .create(name, build)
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
    <NameDialog
      title={t("fbSaveNinjaTitle")}
      intro={intro}
      initial=""
      confirm={t("svSave")}
      busy={busy}
      error={error}
      restore={restore}
      onCancel={cancel}
      onSubmit={submit}
    />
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
