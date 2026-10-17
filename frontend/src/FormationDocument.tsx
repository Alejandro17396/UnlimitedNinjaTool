import { CompareButton } from "./ComparisonActions";
import { useEffect, useId, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  errorMessage,
  savedFormationApi,
  type ManualFormation,
  type SavedFormation,
  type SavedFormationApi,
} from "./api";
import {
  emptyFormationSession,
  isDirty,
  persistKey,
  type FormationSession,
  type FormationUpdate,
} from "./formationSession";
import { t, tf, useUiTextState, type UiText } from "./i18n";
import { Media } from "./Media";
import {
  ConfirmDialog,
  NameDialog,
  SavedCardActions,
  copyName,
  when,
  type CardAction,
} from "./SavedDialogs";
import { DrawerFrame } from "./SemanticFilters";
import { useEvaluation } from "./useEvaluation";

/**
 * The Formation as a DOCUMENT: New, Save, Save As and the drawer of Saved Formations. A new
 * Formation asks a name on Save and creates; a saved or loaded one updates THAT identity; Save As
 * creates another one and leaves the original. Nothing is saved without an explicit action, saving
 * a Formation never creates a Saved Ninja Build, and no operation here evaluates anything.
 *
 * Every answer is checked against the document epoch it was asked for and the latest operation, so
 * a late answer that belongs to another document, or to an older action, never touches the current
 * one. A save that succeeds records exactly what was SENT as the baseline: edits made while it was
 * in flight stay unsaved and are never overwritten by the answer.
 */
type Dialog =
  | { type: "save-new" }
  | { type: "save-as" }
  | { type: "new" }
  | {
      type: "load";
      item: SavedFormation;
      formation: ManualFormation;
      epoch: number;
    }
  | { type: "rename"; item: SavedFormation }
  | { type: "duplicate"; item: SavedFormation }
  | { type: "delete"; item: SavedFormation };

const membersOf = (item: SavedFormation) => item.members;

export function FormationDocumentControls({
  api = savedFormationApi,
  session,
  update,
}: {
  api?: SavedFormationApi;
  session: FormationSession;
  update: FormationUpdate;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [refresh, setRefresh] = useState(0);
  const [dialog, setDialog] = useState<Dialog>();
  const [dialogError, setDialogError] = useUiTextState();
  const [drawerError, setDrawerError] = useUiTextState();
  const [saveError, setSaveError] = useUiTextState();
  const [notice, setNotice] = useUiTextState();
  const [busy, setBusy] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const saveButton = useRef<HTMLButtonElement>(null);
  const returnTo = useRef<HTMLElement | null>(null);
  const search = useRef<HTMLInputElement>(null);
  // The latest session, for the checks an answer makes when it arrives.
  const latest = useRef(session);
  latest.current = session;
  const operation = useRef(0);
  const dirty = isDirty(session);
  const bound = session.document.id !== null;

  const listing = useEvaluation(
    useMemo(
      () => (open ? { query, refresh } : undefined),
      [open, query, refresh],
    ),
    (input) => api.list(input.query.trim() || undefined),
  );
  const items = listing.result;
  useEffect(() => {
    if (open && !dialog && document.activeElement === document.body)
      search.current?.focus();
  }, [open, dialog, items]);

  const closeDialog = () => {
    setDialog(undefined);
    setDialogError("");
  };
  /** Runs one explicit action; an error stays visible where the user acted. */
  async function act<T>(
    work: () => Promise<T>,
    done: (result: T) => void,
    report: (message: UiText) => void,
  ) {
    setBusy(true);
    try {
      done(await work());
    } catch (error) {
      report(() => errorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  /** Records a successful save, but only for the document it was sent from. */
  function associate(
    saved: SavedFormation,
    sent: ManualFormation,
    epoch: number,
    verb: "saved" | "created",
  ) {
    const stillHere = latest.current.epoch === epoch;
    if (stillHere)
      update((s) =>
        s.epoch === epoch
          ? {
              ...s,
              document: {
                id: saved.id,
                name: saved.name,
                baseline: persistKey(sent),
              },
            }
          : s,
      );
    setSaveError("");
    setRefresh((n) => n + 1);
    setNotice(() =>
      stillHere
        ? tf(verb === "saved" ? "fbSavedNotice" : "fbCreatedNotice", {
            name: saved.name,
          })
        : tf("fbSavedElsewhereNotice", { name: saved.name }),
    );
  }

  /** "Save": updates the loaded document, or asks a name for a new one. */
  function save() {
    setSaveError("");
    const { document: doc } = latest.current;
    if (doc.id === null) {
      setDialogError("");
      returnTo.current = saveButton.current;
      setDialog({ type: "save-new" });
      return;
    }
    const sent = latest.current.formation;
    const epoch = latest.current.epoch;
    const id = doc.id;
    void (async () => {
      setBusy(true);
      try {
        associate(await api.update(id, sent), sent, epoch, "saved");
      } catch (error) {
        // A saved Formation that no longer exists is never created again behind the user's back:
        // Save As is the explicit way to create.
        const gone =
          typeof error === "object" &&
          error !== null &&
          "code" in error &&
          error.code === "NOT_FOUND";
        if (latest.current.epoch === epoch)
          setSaveError(() =>
            gone
              ? `${errorMessage(error)} ${t("fbUseSaveAs")}`
              : errorMessage(error),
          );
      } finally {
        setBusy(false);
      }
    })();
  }
  /** "Save" of a new document and "Save As": always creates, and binds only the document it was sent from. */
  function submitName(name: string) {
    const sent = latest.current.formation;
    const epoch = latest.current.epoch;
    void act(
      () => api.create(name, sent),
      (saved) => {
        closeDialog();
        associate(saved, sent, epoch, "created");
      },
      setDialogError,
    );
  }

  /** Reads a stored Formation and, only if the workspace has unsaved work, asks before replacing it. */
  async function load(item: SavedFormation) {
    setDrawerError("");
    const epoch = latest.current.epoch;
    const mine = ++operation.current;
    await act(
      () => api.load(item.id),
      (formation) => {
        if (mine !== operation.current || latest.current.epoch !== epoch)
          return;
        if (isDirty(latest.current)) {
          setDialogError("");
          setDialog({ type: "load", item, formation, epoch });
        } else apply(item, formation);
      },
      setDrawerError,
    );
  }
  /** Opens another document: a new epoch, so nothing of the previous one can answer into it. */
  function apply(item: SavedFormation, formation: ManualFormation) {
    operation.current += 1;
    update((s) => ({
      ...emptyFormationSession(),
      epoch: s.epoch + 1,
      formation,
      selected: formation.members.find((m) => m !== null)?.member_id ?? null,
      document: {
        id: item.id,
        name: item.name,
        baseline: persistKey(formation),
      },
    }));
    setSaveError("");
    closeDialog();
    setOpen(false);
    setNotice(() => tf("fbLoadedNotice", { name: item.name }));
  }
  function startNew() {
    operation.current += 1;
    update((s) => ({ ...emptyFormationSession(), epoch: s.epoch + 1 }));
    setSaveError("");
    closeDialog();
  }

  function changed(message: UiText) {
    setNotice(message);
    setRefresh((n) => n + 1);
    closeDialog();
  }
  const dialogAction = (
    work: () => Promise<SavedFormation | void>,
    message: (name: string) => UiText,
    after?: (saved: SavedFormation | void) => void,
    name?: string,
  ) =>
    act(
      work,
      (result) => {
        after?.(result);
        changed(message(result ? result.name : (name ?? "")));
      },
      setDialogError,
    );

  function renderDialog() {
    if (!dialog) return null;
    const common = {
      busy,
      error: dialogError,
      restore: returnTo,
      onCancel: closeDialog,
    };
    switch (dialog.type) {
      case "save-new":
        return (
          <NameDialog
            {...common}
            title={t("fbSaveTitle")}
            intro={t("fbSaveIntro")}
            initial=""
            confirm={t("svSave")}
            onSubmit={submitName}
          />
        );
      case "save-as":
        return (
          <NameDialog
            {...common}
            title={t("fbSaveAsTitle")}
            intro={t("fbSaveAsIntro")}
            initial={
              session.document.name ? copyName(session.document.name) : ""
            }
            confirm={t("svSave")}
            onSubmit={submitName}
          />
        );
      case "new":
        return (
          <ConfirmDialog
            {...common}
            title={t("fbNewTitle")}
            body={t("fbNewBody")}
            confirm={t("fbNewConfirm")}
            onConfirm={startNew}
          />
        );
      case "load":
        return (
          <ConfirmDialog
            {...common}
            title={t("fbLoadTitle")}
            body={tf("fbLoadBody", { name: dialog.item.name })}
            confirm={t("fbLoadConfirm")}
            onConfirm={() => {
              if (latest.current.epoch !== dialog.epoch) {
                setDialogError(() => t("fbLoadStale"));
                return;
              }
              apply(dialog.item, dialog.formation);
            }}
          />
        );
      case "rename":
        return (
          <NameDialog
            {...common}
            title={t("fbRenameTitle")}
            initial={dialog.item.name}
            confirm={t("svRenameConfirm")}
            onSubmit={(name) =>
              dialogAction(
                () => api.rename(dialog.item.id, name),
                (n) => () => tf("svRenamedNotice", { name: n }),
                (saved) => {
                  // The name of the bound document follows its saved Formation.
                  if (saved && saved.id === latest.current.document.id)
                    update((s) =>
                      s.document.id === saved.id
                        ? {
                            ...s,
                            document: { ...s.document, name: saved.name },
                          }
                        : s,
                    );
                },
              )
            }
          />
        );
      case "duplicate":
        return (
          <NameDialog
            {...common}
            title={t("fbDuplicateTitle")}
            initial={copyName(dialog.item.name)}
            confirm={t("svDuplicateConfirm")}
            onSubmit={(name) =>
              dialogAction(
                () => api.duplicate(dialog.item.id, name),
                (n) => () => tf("svDuplicatedNotice", { name: n }),
              )
            }
          />
        );
      case "delete":
        return (
          <ConfirmDialog
            {...common}
            title={tf("svDeleteTitle", { name: dialog.item.name })}
            body={t("fbDeleteBody")}
            confirm={t("svDeleteConfirm")}
            danger
            onConfirm={() =>
              dialogAction(
                () => api.remove(dialog.item.id),
                (n) => () => tf("svDeletedNotice", { name: n }),
                () => {
                  // The workspace keeps its work; the document is simply no longer saved there.
                  if (dialog.item.id === latest.current.document.id)
                    setSaveError(() => t("fbBoundDeleted"));
                },
                dialog.item.name,
              )
            }
          />
        );
    }
  }

  return (
    <>
      <div className="saved-controls formation-document">
        <CompareButton
          recipe={{ type: "FORMATION_BUILD", formation: session.formation }}
          name={session.document.name ?? t("FormationBuilder")}
        />
        <span className="formation-document-name">
          <b>{session.document.name ?? t("fbUntitled")}</b>
          {dirty && <span className="tag warn">{t("fbUnsaved")}</span>}
        </span>
        <button
          type="button"
          onClick={() => {
            setDialogError("");
            if (dirty) setDialog({ type: "new" });
            else startNew();
          }}
        >
          {t("fbNew")}
        </button>
        <button
          ref={trigger}
          type="button"
          aria-haspopup="dialog"
          aria-expanded={open}
          onClick={() => {
            setDrawerError("");
            setOpen(true);
          }}
        >
          {t("fbOpen")}
        </button>
        <button
          ref={saveButton}
          type="button"
          className="primary"
          disabled={busy}
          title={bound ? undefined : t("fbSaveNewHint")}
          onClick={save}
        >
          {t("fbSave")}
        </button>
        <button
          type="button"
          onClick={() => {
            setDialogError("");
            returnTo.current = null;
            setDialog({ type: "save-as" });
          }}
        >
          {t("fbSaveAs")}
        </button>
      </div>
      {saveError && (
        <p role="alert" className="error">
          {saveError}
        </p>
      )}
      {open && (
        <DrawerFrame
          onClose={() => setOpen(false)}
          trigger={trigger}
          title={t("fbDrawerTitle")}
          closeLabel={t("fbDrawerClose")}
          initialFocus="input"
        >
          <input
            ref={search}
            type="search"
            className="saved-search"
            aria-label={t("fbSearch")}
            placeholder={t("fbSearchPlaceholder")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          {drawerError && (
            <p role="alert" className="error">
              {drawerError}
            </p>
          )}
          {listing.error && (
            <div role="alert" className="error">
              {listing.error}{" "}
              <button type="button" onClick={listing.retry}>
                {t("retry")}
              </button>
            </div>
          )}
          {!items && !listing.error && <p role="status">{t("fbLoading")}</p>}
          {items && !items.length && (
            <p className="muted">
              {query.trim() ? t("fbNoMatches") : t("fbSavedEmpty")}
            </p>
          )}
          {items && items.length > 0 && (
            <ul
              className="saved-list"
              aria-busy={listing.pending}
              aria-label={t("fbDrawerTitle")}
            >
              {items.map((item) => (
                <SavedFormationCard
                  key={item.id}
                  item={item}
                  current={item.id === session.document.id}
                  label={
                    items.filter((other) => other.name === item.name).length > 1
                      ? `${item.name}, ${tf("svUpdatedAt", { when: when(item.updated_at) })}`
                      : item.name
                  }
                  busy={busy}
                  onLoad={() => void load(item)}
                  onAction={(type, opener) => {
                    returnTo.current = opener;
                    setDialogError("");
                    setDialog({ type, item } as Dialog);
                  }}
                />
              ))}
            </ul>
          )}
        </DrawerFrame>
      )}
      {renderDialog()}
      {notice &&
        createPortal(
          <div className="saved-toast" role="status">
            <span>{notice}</span>
            <button type="button" onClick={() => setNotice("")}>
              {t("svDismiss")}
            </button>
          </div>,
          document.body,
        )}
    </>
  );
}

function SavedFormationCard({
  item,
  current,
  label,
  busy,
  onLoad,
  onAction,
}: {
  item: SavedFormation;
  /** The workspace is bound to this document. */
  current: boolean;
  label: string;
  busy: boolean;
  onLoad: () => void;
  onAction: (type: CardAction, opener: HTMLElement | null) => void;
}) {
  const nameId = useId();
  const needs = item.status === "NEEDS_ATTENTION";
  return (
    <li>
      <article
        className={
          needs
            ? "saved-card saved-formation needs-attention"
            : "saved-card saved-formation"
        }
        aria-labelledby={nameId}
      >
        <header>
          <strong id={nameId}>{item.name}</strong>
          {current && <span className="tag">{t("fbCurrent")}</span>}
          {needs && <span className="tag warn">{t("svNeedsAttention")}</span>}
        </header>
        <small className="muted" title={when(item.created_at)}>
          {tf("svUpdatedAt", { when: when(item.updated_at) })}
        </small>
        <small>
          {tf(item.member_count === 1 ? "fbMembersOne" : "fbMembersMany", {
            count: item.member_count,
          })}
        </small>
        <ul className="formation-saved-members">
          {membersOf(item).map((m) => {
            const name =
              m.ninja.name ??
              tf("snbUnknownNinja", { id: m.ninja.character_id });
            return (
              <li key={m.member_id}>
                <Media
                  id={m.ninja.portrait_id}
                  name={name}
                  className="saved-ninja-portrait"
                />
                <span>
                  <b>{name}</b>
                  <small className="muted">
                    {[
                      m.ninja.role?.label,
                      m.ninja.nature.label,
                      m.ninja.awakening_label,
                    ]
                      .filter(Boolean)
                      .join(" · ")}
                  </small>
                  <small>
                    {tf("snbEquipmentLine", {
                      equipped: m.equipment.equipped,
                      total: m.equipment.total,
                    })}
                    {" · "}
                    {tf("snbAccessoriesLine", {
                      equipped: m.accessories.equipped,
                      total: m.accessories.total,
                    })}
                  </small>
                </span>
              </li>
            );
          })}
        </ul>
        {needs && (
          <div role="note" className="saved-attention">
            <p>
              {t(item.can_apply ? "fbAttentionLoadable" : "fbAttentionNote")}
            </p>
            <ul>
              {item.issues.map((issue, i) => (
                <li key={`${issue.code}-${issue.member_id ?? ""}-${i}`}>
                  {issue.message}
                </li>
              ))}
            </ul>
          </div>
        )}
        <CompareButton saved={{ domain: "FORMATION", id: item.id }} />
        <SavedCardActions
          label={label}
          busy={busy}
          canApply={item.can_apply}
          canUpdate={false}
          hideUpdate
          applyText={t("fbLoad")}
          applyAria={tf("fbLoadLabel", { name: label })}
          blockedTitle={t("fbAttentionNote")}
          updateHint=""
          onApply={onLoad}
          onAction={onAction}
        />
      </article>
    </li>
  );
}
