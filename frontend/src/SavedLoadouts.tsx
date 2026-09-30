import {
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import {
  errorMessage,
  type SavedLoadout,
  type SavedLoadoutApi,
  type SavedSlot,
} from "./api";
import { t, tf } from "./i18n";
import { DrawerFrame } from "./SemanticFilters";
import { useEvaluation } from "./useEvaluation";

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
function sameSelections(a: Selections, b: Selections) {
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
const when = (iso: string) => {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : date.toLocaleString();
};
const copyName = (name: string) => `${name.slice(0, 72).trimEnd()} (copy)`;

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
  const [dialogError, setDialogError] = useState("");
  const [drawerError, setDrawerError] = useState("");
  const [notice, setNotice] = useState("");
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
    report: (message: string) => void,
  ) {
    setBusy(true);
    try {
      done(await work());
    } catch (error) {
      report(errorMessage(error));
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
  const changed = (message: string) => {
    setNotice(message);
    setRefresh((n) => n + 1);
    closeDialog();
  };
  function applyNow(item: SavedLoadout, next: Selections) {
    onApply(next as L);
    closeDialog();
    setOpen(false);
    setNotice(tf("svAppliedNotice", { name: item.name }));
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
    message: (name: string) => string,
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
              (n) => tf("svSavedNotice", { name: n }),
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
              (n) => tf("svRenamedNotice", { name: n }),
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
              (n) => tf("svDuplicatedNotice", { name: n }),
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
              (n) => tf("svUpdatedNotice", { name: n }),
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
            (n) => tf("svDeletedNotice", { name: n }),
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
  onAction: (
    type: "rename" | "update" | "duplicate" | "delete",
    opener: HTMLElement | null,
  ) => void;
}) {
  const [menu, setMenu] = useState(false);
  const more = useRef<HTMLButtonElement>(null);
  const nameId = useId();
  const needs = item.status === "NEEDS_ATTENTION";
  const choose = (type: "rename" | "update" | "duplicate" | "delete") => {
    setMenu(false);
    onAction(type, more.current);
  };
  function keys(e: KeyboardEvent) {
    if (menu && e.key === "Escape") {
      // Closes the menu only, not the drawer around it.
      e.stopPropagation();
      setMenu(false);
    }
  }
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
        <div className="saved-actions" onKeyDown={keys}>
          <button
            type="button"
            className="apply"
            aria-label={tf("svApplyLabel", { name: label })}
            title={item.can_apply ? undefined : t("svNeedsAttentionNote")}
            disabled={busy || !item.can_apply}
            onClick={onApply}
          >
            {t("svApply")}
          </button>
          <div
            className="row-menu"
            onBlur={(e) => {
              if (!e.currentTarget.contains(e.relatedTarget)) setMenu(false);
            }}
          >
            <button
              ref={more}
              type="button"
              aria-haspopup="menu"
              aria-expanded={menu}
              aria-label={tf("svMoreLabel", { name: label })}
              onClick={() => setMenu((open) => !open)}
            >
              ⋯
            </button>
            {menu && (
              <ul role="menu" aria-label={t("svMore")}>
                <MenuItem onClick={() => choose("rename")}>
                  {t("svRename")}
                </MenuItem>
                <MenuItem
                  disabled={!canUpdate}
                  title={canUpdate ? undefined : t("svUpdateHint")}
                  onClick={() => choose("update")}
                >
                  {t("svUpdate")}
                </MenuItem>
                <MenuItem onClick={() => choose("duplicate")}>
                  {t("svDuplicate")}
                </MenuItem>
                <MenuItem onClick={() => choose("delete")}>
                  {t("svDelete")}
                </MenuItem>
              </ul>
            )}
          </div>
        </div>
      </article>
    </li>
  );
}
function MenuItem({
  children,
  disabled,
  title,
  onClick,
}: {
  children: ReactNode;
  disabled?: boolean;
  title?: string;
  onClick: () => void;
}) {
  return (
    <li role="none">
      <button
        type="button"
        role="menuitem"
        disabled={disabled}
        title={title}
        onClick={onClick}
      >
        {children}
      </button>
    </li>
  );
}
function SlotRow({ slot }: { slot: SavedSlot }) {
  const s = slot.selection;
  return (
    <li className={slot.issue ? "slot-issue" : undefined}>
      <b>{slot.slot_label}</b>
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

/** Shared frame of the small modal dialogs: scrim, Escape, Tab kept inside, focus restored. */
function Modal({
  title,
  role,
  restore,
  onCancel,
  children,
}: {
  title: string;
  role: "dialog" | "alertdialog";
  /** Where focus goes back if the element that opened the dialog is gone (a closed menu). */
  restore?: RefObject<HTMLElement | null>;
  onCancel: () => void;
  children: ReactNode;
}) {
  const panel = useRef<HTMLDivElement>(null);
  const titleId = useId();
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    panel.current
      ?.querySelector<HTMLElement>("input, button:not(:disabled)")
      ?.focus();
    return () => {
      const back = opener?.isConnected ? opener : restore?.current;
      back?.focus();
    };
    // Focus moves once, when the dialog opens.
  }, []);
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      onCancel();
      return;
    }
    if (e.key !== "Tab") return;
    const items = [
      ...(panel.current?.querySelectorAll<HTMLElement>(
        "input, button:not(:disabled)",
      ) ?? []),
    ];
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
  return createPortal(
    <>
      <div className="modal-scrim" onClick={onCancel} aria-hidden="true" />
      <div
        ref={panel}
        className="modal"
        role={role}
        aria-modal="true"
        aria-labelledby={titleId}
        onKeyDown={keys}
      >
        <h2 id={titleId}>{title}</h2>
        {children}
      </div>
    </>,
    document.body,
  );
}
function NameDialog({
  title,
  intro,
  initial,
  confirm,
  busy,
  error,
  restore,
  onCancel,
  onSubmit,
}: {
  title: string;
  intro?: string;
  initial: string;
  confirm: string;
  busy: boolean;
  error: string;
  restore: RefObject<HTMLElement | null>;
  onCancel: () => void;
  onSubmit: (name: string) => void;
}) {
  const [name, setName] = useState(initial);
  const [touched, setTouched] = useState(false);
  const id = useId();
  const trimmed = name.trim();
  function submit(e: FormEvent) {
    e.preventDefault();
    setTouched(true);
    if (trimmed) onSubmit(trimmed);
  }
  return (
    <Modal title={title} role="dialog" restore={restore} onCancel={onCancel}>
      <form onSubmit={submit}>
        {intro && <p className="muted">{intro}</p>}
        <label htmlFor={id}>{t("svName")}</label>
        <input
          id={id}
          value={name}
          maxLength={80}
          aria-invalid={touched && !trimmed}
          onChange={(e) => {
            setName(e.target.value);
            setTouched(true);
          }}
        />
        {touched && !trimmed && <p role="alert">{t("svNameRequired")}</p>}
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" onClick={onCancel}>
            {t("svCancel")}
          </button>
          <button type="submit" className="primary" disabled={busy || !trimmed}>
            {confirm}
          </button>
        </div>
      </form>
    </Modal>
  );
}
function ConfirmDialog({
  title,
  body,
  confirm,
  danger,
  busy,
  error,
  restore,
  onCancel,
  onConfirm,
}: {
  title: string;
  body: string;
  confirm: string;
  danger?: boolean;
  busy: boolean;
  error: string;
  restore: RefObject<HTMLElement | null>;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  return (
    <Modal
      title={title}
      role="alertdialog"
      restore={restore}
      onCancel={onCancel}
    >
      <p>{body}</p>
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" onClick={onCancel}>
          {t("svCancel")}
        </button>
        <button
          type="button"
          className={danger ? "primary danger" : "primary"}
          disabled={busy}
          onClick={onConfirm}
        >
          {confirm}
        </button>
      </div>
    </Modal>
  );
}
