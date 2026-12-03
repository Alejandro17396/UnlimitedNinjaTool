import { useEffect, useRef, useState, type ReactNode } from "react";
import { mainPortraitUrl } from "./mainPortraits";
import { assetUrl } from "./api";
import { t } from "./i18n";
export function Media({
  id,
  name,
  className = "",
}: {
  id?: string | null;
  name: string;
  className?: string;
}) {
  const [failed, setFailed] = useState(false);
  useEffect(() => setFailed(false), [id]);
  return id && !failed ? (
    <img
      className={className}
      src={mainPortraitUrl(id) ?? assetUrl(id)}
      alt={name}
      onError={() => setFailed(true)}
    />
  ) : (
    <span
      className={`${className} media-placeholder`}
      role="img"
      aria-label={`${name} · ${t("placeholder")}`}
    >
      {name.slice(0, 1)}
    </span>
  );
}
export function Modal({
  title,
  children,
  onClose,
}: {
  title: string;
  children: ReactNode;
  onClose: () => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const [returnFocus] = useState(
    () => document.activeElement as HTMLElement | null,
  );
  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => {
      dialog?.close();
      returnFocus?.focus();
    };
  }, []);
  return (
    <dialog
      ref={ref}
      aria-label={title}
      onCancel={(e) => {
        e.preventDefault();
        onClose();
      }}
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <header>
        <h2>{title}</h2>
        <button autoFocus onClick={onClose}>
          {t("close")}
        </button>
      </header>
      {children}
    </dialog>
  );
}
