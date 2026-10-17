import { displayLabel } from "./i18n/presentation";
import { useEffect, useId, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  errorMessage,
  type SavedLoadout,
  type SavedLoadoutApi,
  type SavedSlot,
} from "./api";
import { t, tf, useUiTextState, type UiText } from "./i18n";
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
import { CompareButton } from "./Comparison";

/**
 * Saved Loadouts of a builder (M5E): a temporary drawer to manage persisted presets, and the
 * Save current action. It is presentation only. Rust owns identity, timestamps, Complete/Partial,
 * whether a loadout still matches the catalogue, the summary lines and the reason Apply is
 * blocked; this file renders that and forwards the user's explicit actions. Applying copies the
 * stored selections into the draft (no live link) and nothing is saved without an explicit action.
 */

type Selections = Record<
  string,
  { set_id: string; piece_id: string; stage: string } | null
>;
export const occupiedCount = (loadout: Selections) =>
  Object.values(loadout).filter(Boolean).length;
/** Same selections slot by slot (a replacement would lose nothing). */
export function sameSelections(a: Selections, b: Selections) {
  return [...new Set([...Object.keys(a), ...Object.keys(b)])].every((slot) => {
    const x = a[slot] ?? null;
    const y = b[slot] ?? null;
    return (
      x === y ||
      (!!x &&
        !!y &&
        x.set_id === y.set_id &&
        x.piece_id === y.piece_id &&
        x.stage === y.stage)
    );
  });
}
type Kind = "equipment" | "accessory";
type Dialog =
  | { type: "save" }
  | { type: "rename"; item: SavedLoadout }
  | { type: "duplicate"; item: SavedLoadout }
  | { type: "update"; item: SavedLoadout }
  | { type: "delete"; item: SavedLoadout }
  | { type: "replace"; item: SavedLoadout; next: Selections };

export function SavedLoadoutsControls<L extends Selections>({
  kind,
  api,
  loadout,
  onApply,
}: {
  kind: Kind;
  api: SavedLoadoutApi<L>;
  /** The draft the builder holds now. */
  loadout: L;
  /** Receives a copy of the stored selections; it replaces the whole draft. */
  onApply: (next: L) => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [refresh, setRefresh] = useState(0);
  const [dialog, setDialog] = useState<Dialog>();
  const [dialogError, setDialogError] = useUiTextState();
  const [drawerError, setDrawerError] = useUiTextState();
  const [notice, setNotice] = useUiTextState();
  const [busy, setBusy] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  // Where focus goes back when a dialog opened from a card's menu closes.
  const returnTo = useRef<HTMLElement | null>(null);
  const equipped = occupiedCount(loadout);
  const kindName = t(
    kind === "equipment" ? "svKindEquipment" : "svKindAccessory",
  );
  // Only the newest list request publishes; a write bumps `refresh` to read again.
  const listing = useEvaluation(
    useMemo(
      () => (open ? { query, refresh } : undefined),
      [open, query, refresh],
    ),
    (input) => api.list(input.query.trim() || undefined),
  );

  /** Runs one explicit user action; an error stays visible where the user acted. */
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
  const items = listing.result;
  // A closed dialog or a removed card must not leave focus nowhere: Escape has to keep working.
  useEffect(() => {
    if (open && !dialog && document.activeElement === document.body)
      search.current?.focus();
  }, [open, dialog, items]);
  const closeDialog = () => {
    setDialog(undefined);
    setDialogError("");
  };
  const changed = (message: UiText) => {
    setNotice(message);
    setRefresh((n) => n + 1);
    closeDialog();
  };
  function applyNow(item: SavedLoadout, next: Selections) {
    onApply(next as L);
    closeDialog();
    setOpen(false);
    setNotice(() => tf("svAppliedNotice", { name: item.name }));
  }
  async function apply(item: SavedLoadout) {
    setDrawerError("");
    await act(
      () => api.apply(item.id),
      (next) =>
        occupiedCount(loadout) === 0 || sameSelections(loadout, next)
          ? applyNow(item, next)
          : setDialog({ type: "replace", item, next }),
      setDrawerError,
    );
  }
  const dialogAction = (
    work: () => Promise<SavedLoadout | void>,
    message: (name: string) => UiText,
    name?: string,
  ) =>
    act(
      work,
      (result) => changed(message(result ? result.name : (name ?? ""))),
      setDialogError,
    );

  function renderDialog() {
    if (!dialog) return null;
    if (dialog.type === "save")
      return (
        <NameDialog
          title={t("svSaveTitle")}
          intro={tf("svSaveIntro", { count: equipped })}
          initial=""
          confirm={t("svSave")}
          busy={busy}
          error={dialogError}
          restore={returnTo}
          onCancel={closeDialog}
          onSubmit={(name) =>
            dialogAction(
              () => api.create(name, loadout),
              (n) => () => tf("svSavedNotice", { name: n }),
            )
          }
        />
      );
    if (dialog.type === "rename")
      return (
        <NameDialog
          title={t("svRenameTitle")}
          initial={dialog.item.name}
          confirm={t("svRenameConfirm")}
          busy={busy}
          error={dialogError}
          restore={returnTo}
          onCancel={closeDialog}
          onSubmit={(name) =>
            dialogAction(
              () => api.rename(dialog.item.id, name),
              (n) => () => tf("svRenamedNotice", { name: n }),
            )
          }
        />
      );
    if (dialog.type === "duplicate")
      return (
        <NameDialog
          title={t("svDuplicateTitle")}
          initial={copyName(dialog.item.name)}
          confirm={t("svDuplicateConfirm")}
          busy={busy}
          error={dialogError}
          restore={returnTo}
          onCancel={closeDialog}
          onSubmit={(name) =>
            dialogAction(
              () => api.duplicate(dialog.item.id, name),
              (n) => () => tf("svDuplicatedNotice", { name: n }),
            )
          }
        />
      );
    if (dialog.type === "replace")
      return (
        <ConfirmDialog
          title={t("svReplaceTitle")}
          body={tf("svReplaceBody", {
            name: dialog.item.name,
            kind: kindName,
          })}
          confirm={t("svReplace")}
          busy={busy}
          error={dialogError}
          restore={returnTo}
          onCancel={closeDialog}
          onConfirm={() => applyNow(dialog.item, dialog.next)}
        />
      );
    if (dialog.type === "update")
      return (
        <ConfirmDialog
          title={tf("svUpdateTitle", { name: dialog.item.name })}
          body={tf("svUpdateBody", { count: equipped })}
          confirm={t("svUpdateConfirm")}
          busy={busy}
          error={dialogError}
          restore={returnTo}
          onCancel={closeDialog}
          onConfirm={() =>
            dialogAction(
              () => api.update(dialog.item.id, loadout),
              (n) => () => tf("svUpdatedNotice", { name: n }),
            )
          }
        />
      );
    return (
      <ConfirmDialog
        title={tf("svDeleteTitle", { name: dialog.item.name })}
        body={t("svDeleteBody")}
        confirm={t("svDeleteConfirm")}
        danger
        busy={busy}
        error={dialogError}
        restore={returnTo}
        onCancel={closeDialog}
        onConfirm={() =>
          dialogAction(
            () => api.remove(dialog.item.id),
            (n) => () => tf("svDeletedNotice", { name: n }),
            dialog.item.name,
          )
        }
      />
    );
  }

  return (
    <>
      <div className="saved-controls">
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
          {t("svOpen")}
        </button>
        <button
          type="button"
          disabled={equipped === 0}
          title={equipped === 0 ? t("svSaveDisabledHint") : undefined}
          onClick={() => {
            setDialogError("");
            setDialog({ type: "save" });
          }}
        >
          {t("svSaveCurrent")}
        </button>
      </div>
      {open && (
        <DrawerFrame
          onClose={() => setOpen(false)}
          trigger={trigger}
          title={t(
            kind === "equipment" ? "svTitleEquipment" : "svTitleAccessory",
          )}
          closeLabel={t("svClose")}
          initialFocus="input"
        >
          <input
            ref={search}
            type="search"
            className="saved-search"
            aria-label={t("svSearch")}
            placeholder={t("svSearchPlaceholder")}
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
          {!items && !listing.error && <p role="status">{t("svLoading")}</p>}
          {items && !items.length && (
            <p className="muted">
              {query.trim()
                ? t("svNoMatches")
                : t(
                    kind === "equipment"
                      ? "svEmptyEquipment"
                      : "svEmptyAccessory",
                  )}
            </p>
          )}
          {items && items.length > 0 && (
            <ul
              className="saved-list"
              aria-busy={listing.pending}
              aria-label={t(
                kind === "equipment" ? "svTitleEquipment" : "svTitleAccessory",
              )}
            >
              {items.map((item) => (
                <SavedCard
                  key={item.id}
                  item={item}
                  label={
                    items.filter((other) => other.name === item.name).length > 1
                      ? `${item.name}, ${tf("svUpdatedAt", { when: when(item.updated_at) })}`
                      : item.name
                  }
                  busy={busy}
                  canUpdate={equipped > 0}
                  onApply={() => void apply(item)}
                  onAction={(type, opener) => {
                    returnTo.current = opener;
                    setDialogError("");
                    setDialog({ type, item });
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

function SavedCard({
  item,
  label,
  busy,
  canUpdate,
  onApply,
  onAction,
}: {
  item: SavedLoadout;
  /** The name, made unambiguous with its update time when several loadouts share it. */
  label: string;
  busy: boolean;
  canUpdate: boolean;
  onApply: () => void;
  onAction: (type: CardAction, opener: HTMLElement | null) => void;
}) {
  const nameId = useId();
  const needs = item.status === "NEEDS_ATTENTION";
  return (
    <li>
      <article
        className={needs ? "saved-card needs-attention" : "saved-card"}
        aria-labelledby={nameId}
      >
        <header>
          <strong id={nameId}>{item.name}</strong>
          <span className="tag">
            {tf("svCountLine", {
              equipped: item.equipped,
              total: item.total,
              state: t(item.complete ? "svComplete" : "svPartial"),
            })}
          </span>
          {needs && <span className="tag warn">{t("svNeedsAttention")}</span>}
        </header>
        <small className="muted" title={when(item.created_at)}>
          {tf("svUpdatedAt", { when: when(item.updated_at) })}
        </small>
        {item.summary.length > 0 && (
          <ul className="saved-summary">
            {item.summary.map((line, i) => (
              <li key={i} className={`state-${line.state.toLowerCase()}`}>
                {line.label && <b>{line.label}</b>}
                <span>{line.text}</span>
                {line.detail && <small className="muted">{line.detail}</small>}
              </li>
            ))}
          </ul>
        )}
        {needs && (
          <div role="note" className="saved-attention">
            <p>{t("svNeedsAttentionNote")}</p>
            <ul>
              {item.slots
                .filter((s) => s.issue)
                .map((s) => (
                  <li key={s.slot}>{s.issue!.message}</li>
                ))}
            </ul>
          </div>
        )}
        <details open={needs}>
          <summary>{t("svPieces")}</summary>
          <ul className="saved-slots">
            {item.slots.map((s) => (
              <SlotRow key={s.slot} slot={s} />
            ))}
          </ul>
        </details>
        <SavedCardActions
          label={label}
          busy={busy}
          canApply={item.can_apply}
          canUpdate={canUpdate}
          applyText={t("svApply")}
          applyAria={tf("svApplyLabel", { name: label })}
          blockedTitle={t("svNeedsAttentionNote")}
          updateHint={t("svUpdateHint")}
          onApply={onApply}
          onAction={onAction}
        />
        <CompareButton
          saved={{
            domain: item.kind === "equipment" ? "EQUIPMENT" : "ACCESSORY",
            id: item.id,
          }}
        />
      </article>
    </li>
  );
}
export function SlotRow({ slot }: { slot: SavedSlot }) {
  const s = slot.selection;
  return (
    <li className={slot.issue ? "slot-issue" : undefined}>
      <b>{displayLabel(slot.slot_label)}</b>
      {s ? (
        <span>
          {[s.set_name ?? s.set_id, s.piece_name ?? s.piece_id].join(" ")} ·{" "}
          {s.stage_label}
        </span>
      ) : (
        <span className="muted">{t("svSlotEmpty")}</span>
      )}
      {slot.issue && (
        <small title={slot.issue.message}>⚠ {t("svUnavailable")}</small>
      )}
    </li>
  );
}
