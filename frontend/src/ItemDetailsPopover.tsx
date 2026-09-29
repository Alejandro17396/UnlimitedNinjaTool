import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import type { Bonus, Piece } from "./api";
import { t } from "./i18n";
import { usePopoverController } from "./PopoverProvider";

export function DetailsPopover({
  label,
  className,
  panelClassName,
  panelSize = { width: 392, height: 380 },
  children,
  content,
}: {
  label: string;
  className?: string;
  /** Extra class for the floating panel (the shared `item-popover` class always applies). */
  panelClassName?: string;
  /** Approximate panel size used to keep it inside the viewport. */
  panelSize?: { width: number; height: number };
  children: ReactNode;
  content: ReactNode;
}) {
  const controller = usePopoverController();
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const dismissed = useRef(false);
  const open = controller.active?.id === id;
  const pinned = open && controller.active?.pinned === true;
  const [position, setPosition] = useState({ left: 0, top: 0 });
  function cancelClose() {
    clearTimeout(timer.current);
  }
  function show(force = false) {
    if (dismissed.current && !force) return;
    dismissed.current = false;
    cancelClose();
    const rect = trigger.current?.getBoundingClientRect();
    if (rect)
      setPosition({
        left: Math.max(
          12,
          Math.min(rect.left, window.innerWidth - panelSize.width),
        ),
        top: Math.max(
          12,
          Math.min(rect.bottom + 6, window.innerHeight - panelSize.height),
        ),
      });
    controller.show(id);
  }
  function close() {
    dismissed.current = true;
    cancelClose();
    controller.close(id);
  }
  function leave() {
    cancelClose();
    timer.current = setTimeout(() => {
      if (
        !pinned &&
        document.activeElement !== trigger.current &&
        !panel.current?.contains(document.activeElement)
      )
        controller.closeTemporary(id);
    }, 150);
  }
  useEffect(
    () => () => {
      clearTimeout(timer.current);
      controller.close(id);
    },
    [id, controller.close],
  );
  useEffect(() => {
    if (!open) return;
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    const outside = (e: PointerEvent) => {
      if (
        !trigger.current?.contains(e.target as Node) &&
        !panel.current?.contains(e.target as Node)
      )
        close();
    };
    const resize = () => close();
    const scroll = (e: Event) => {
      if (!panel.current?.contains(e.target as Node)) close();
    };
    document.addEventListener("keydown", key);
    document.addEventListener("pointerdown", outside);
    window.addEventListener("resize", resize);
    document.addEventListener("scroll", scroll, true);
    return () => {
      document.removeEventListener("keydown", key);
      document.removeEventListener("pointerdown", outside);
      window.removeEventListener("resize", resize);
      document.removeEventListener("scroll", scroll, true);
    };
  }, [open]);
  return (
    <>
      <button
        ref={trigger}
        type="button"
        className={className}
        aria-label={label}
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        onMouseEnter={() => show()}
        onMouseLeave={() => {
          dismissed.current = false;
          leave();
        }}
        onFocus={() => show()}
        onBlur={() => {
          dismissed.current = false;
          timer.current = setTimeout(() => {
            if (!panel.current?.contains(document.activeElement))
              controller.closeTemporary(id);
          }, 150);
        }}
        onClick={() => {
          if (pinned) close();
          else {
            show(true);
            controller.pin(id);
          }
        }}
      >
        {children}
      </button>
      {open &&
        createPortal(
          <div
            ref={panel}
            id={id}
            role="region"
            aria-label={label}
            className={`item-popover ${panelClassName ?? ""}`.trim()}
            style={position}
            tabIndex={0}
            onMouseEnter={cancelClose}
            onMouseLeave={leave}
            onFocus={cancelClose}
            onBlur={(e) => {
              if (!e.currentTarget.contains(e.relatedTarget)) close();
            }}
          >
            {content}
          </div>,
          document.body,
        )}
    </>
  );
}

export function BonusDescriptions({ bonuses }: { bonuses: Bonus[] }) {
  return (
    <>
      {bonuses.map((b, i) => (
        <section key={i}>
          <h4>{b.heading}</h4>
          <BonusText bonus={b} />
        </section>
      ))}
    </>
  );
}
export function ItemDetailsPopover({
  piece,
  bonuses,
  stage,
  children,
}: {
  piece: Piece;
  bonuses: Bonus[];
  stage?: string;
  children: ReactNode;
}) {
  return (
    <DetailsPopover
      label={`${piece.name} — ${t("itemDetails")}`}
      className="piece-card piece-trigger"
      content={
        <>
          <strong>{piece.name}</strong>
          <span className="tag">
            {stage ||
              bonuses.find((b) => b.stage)?.stage ||
              t("stageNotRecorded")}
          </span>
          {piece.stats.map((s) => (
            <p key={s.label}>
              {s.label}: {s.value}
            </p>
          ))}
          <BonusDescriptions bonuses={bonuses} />
        </>
      }
    >
      {children}
    </DetailsPopover>
  );
}
export function SetDetailsPopover({
  name,
  bonuses,
  stage,
}: {
  name: string;
  bonuses: Bonus[];
  stage?: string;
}) {
  return (
    <DetailsPopover
      label={t("setDetails")}
      content={
        <>
          <strong>{name}</strong>
          <span className="tag">
            {stage ||
              bonuses.find((b) => b.stage)?.stage ||
              t("stageNotRecorded")}
          </span>
          <BonusDescriptions bonuses={bonuses} />
        </>
      }
    >
      {t("setDetails")}
    </DetailsPopover>
  );
}

export function BonusText({ bonus }: { bonus: Bonus }) {
  return (
    <>
      <p className="original-text">
        {bonus.display_text ?? bonus.source_text ?? t("sourceMissing")}
      </p>
      {(Boolean(bonus.display_text) ||
        (bonus.editorial_notes?.length ?? 0) > 0) && (
        <details>
          <summary>Original source</summary>
          <p className="original-text">
            {bonus.source_text ?? t("sourceMissing")}
          </p>
          {bonus.editorial_notes?.map((note, index) => (
            <p key={index}>
              {note.note}{" "}
              <small>
                {note.source} - {note.validation}
              </small>
            </p>
          ))}
        </details>
      )}
    </>
  );
}
