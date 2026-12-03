import {
  useEffect,
  useId,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import { t, tf } from "./i18n";

/**
 * The small pieces every saved-configuration drawer shares: modal dialogs (name, confirm), the
 * per-card actions (apply/load plus the More menu) and two text helpers. Saved Loadouts (M5E) and
 * Saved Ninja Builds (M6.1) are different kinds of configuration with the same interaction.
 */
export const when = (iso: string) => {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : date.toLocaleString();
};
export const copyName = (name: string) =>
  `${name.slice(0, 72).trimEnd()} (copy)`;

export type CardAction = "rename" | "update" | "duplicate" | "delete";

/** The primary button of a saved card and its More menu (Rename, Update, Duplicate, Delete). */
export function SavedCardActions({
  label,
  busy,
  canApply,
  canUpdate,
  hideUpdate,
  applyText,
  applyAria,
  blockedTitle,
  updateHint,
  onApply,
  onAction,
}: {
  /** The name, made unambiguous when several saved items share it. */
  label: string;
  busy: boolean;
  canApply: boolean;
  canUpdate: boolean;
  /** Omit Update (a document that is saved from its own toolbar has no "update from current"). */
  hideUpdate?: boolean;
  applyText: string;
  applyAria: string;
  /** Why the primary action is blocked. */
  blockedTitle: string;
  updateHint: string;
  onApply: () => void;
  onAction: (type: CardAction, opener: HTMLElement | null) => void;
}) {
  const [menu, setMenu] = useState(false);
  const more = useRef<HTMLButtonElement>(null);
  const choose = (type: CardAction) => {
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
    <div className="saved-actions" onKeyDown={keys}>
      <button
        type="button"
        className="apply"
        aria-label={applyAria}
        title={canApply ? undefined : blockedTitle}
        disabled={busy || !canApply}
        onClick={onApply}
      >
        {applyText}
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
            {!hideUpdate && (
              <MenuItem
                disabled={!canUpdate}
                title={canUpdate ? undefined : updateHint}
                onClick={() => choose("update")}
              >
                {t("svUpdate")}
              </MenuItem>
            )}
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

/** Shared frame of the small modal dialogs: scrim, Escape, Tab kept inside, focus restored. */
export function Modal({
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
  // A dialog can always be dismissed: when its focused button becomes disabled (a save in flight)
  // focus falls to the page and the keys no longer reach the panel, so Escape is also heard there.
  const cancelRef = useRef(onCancel);
  cancelRef.current = onCancel;
  useEffect(() => {
    const lost = (e: globalThis.KeyboardEvent) => {
      const focused = document.activeElement;
      const lostFocus =
        !focused ||
        focused === document.body ||
        (focused instanceof HTMLButtonElement && focused.disabled);
      if (e.key === "Escape" && lostFocus) {
        const dialogs = document.querySelectorAll(".modal");
        if (dialogs[dialogs.length - 1] === panel.current) cancelRef.current();
      }
    };
    document.addEventListener("keydown", lost);
    return () => document.removeEventListener("keydown", lost);
  }, []);
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    panel.current
      ?.querySelector<HTMLElement>(
        "input:not(:disabled), select:not(:disabled), textarea:not(:disabled), button:not(:disabled)",
      )
      ?.focus();
    return () => {
      const back = opener?.isConnected ? opener : restore?.current;
      back?.focus();
    };
    // Focus moves once, when the dialog opens.
  }, []);
  function keys(e: KeyboardEvent) {
    // A portal opened inside this dialog handles its own keyboard navigation.
    if (!panel.current?.contains(e.target as Node)) return;
    if (e.key === "Escape") {
      e.stopPropagation();
      onCancel();
      return;
    }
    if (e.key !== "Tab") return;
    const items = [
      ...(panel.current?.querySelectorAll<HTMLElement>(
        "input:not(:disabled), select:not(:disabled), textarea:not(:disabled), button:not(:disabled)",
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
export function NameDialog({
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
export function ConfirmDialog({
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
