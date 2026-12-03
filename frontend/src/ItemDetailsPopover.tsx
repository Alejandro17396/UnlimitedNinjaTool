import { uiText, displayLabel } from "./i18n/presentation";
import {
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import type { Bonus, Piece } from "./api";
import { t } from "./i18n";
import { usePopoverController } from "./PopoverProvider";
import { EmbeddedStatusHelp, StatusText } from "./StatusHelp";
import { sakuraPowerText } from "./sakuraPower";

export function DetailsPopover({
  label,
  className,
  panelClassName,
  panelSize = { width: 392, height: 380 },
  hoverDelayMs = 0,
  onSelect,
  children,
  content,
}: {
  label: string;
  className?: string;
  /** Extra class for the floating panel (the shared `item-popover` class always applies). */
  panelClassName?: string;
  /** Approximate panel size used to keep it inside the viewport. */
  panelSize?: { width: number; height: number };
  hoverDelayMs?: number;
  onSelect?: () => void;
  children: ReactNode;
  content: ReactNode;
}) {
  const controller = usePopoverController();
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const hoverTimer = useRef<ReturnType<typeof setTimeout> | undefined>(
    undefined,
  );
  const dismissed = useRef(false);
  const settling = useRef(false);
  const openingFrame = useRef(0);
  const placement = useRef<() => void>(() => {});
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
    settling.current = true;
    cancelAnimationFrame(openingFrame.current);
    openingFrame.current = requestAnimationFrame(() => {
      placement.current();
      openingFrame.current = requestAnimationFrame(() => {
        placement.current();
        settling.current = false;
      });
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
      clearTimeout(hoverTimer.current);
      cancelAnimationFrame(openingFrame.current);
      controller.close(id);
    },
    [id, controller.close],
  );
  useLayoutEffect(() => {
    if (!open || !panel.current) return;
    const update = () => {
      const anchor = (trigger.current?.closest("[data-popover-anchor]") ?? trigger.current)?.getBoundingClientRect();
      const size = panel.current?.getBoundingClientRect();
      if (!anchor || !size) return;
      const width = size.width || panelSize.width;
      const height = size.height || panelSize.height;
      const below = window.innerHeight - anchor.bottom - 12;
      const above = anchor.top - 12;
      // A tall card must not cover the trigger during the hover-to-click transition.
      const side = below < height && above < height;
      const sideLeft =
        side && anchor.right + width + 20 <= window.innerWidth
          ? anchor.right + 8
          : side && anchor.left - width - 20 >= 0
            ? anchor.left - width - 8
            : undefined;
      setPosition({
        left: Math.max(
          12,
          Math.min(sideLeft ?? anchor.left, window.innerWidth - width - 12),
        ),
        top: Math.max(
          12,
          Math.min(
            sideLeft !== undefined
              ? anchor.top
              : below >= height
                ? anchor.bottom + 6
                : anchor.top - height - 6,
            window.innerHeight - height - 12,
          ),
        ),
      });
    };
    placement.current = update;
    update();
    const observer =
      typeof ResizeObserver === "undefined"
        ? undefined
        : new ResizeObserver(update);
    observer?.observe(panel.current);
    return () => observer?.disconnect();
  }, [open, panelSize.width, panelSize.height]);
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
      if (!panel.current?.contains(e.target as Node)) {
        // Browser focus/scroll anchoring can settle after switching pinned cards.
        if (settling.current) placement.current();
        else close();
      }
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
        onMouseEnter={() => {
          clearTimeout(hoverTimer.current);
          if (hoverDelayMs)
            hoverTimer.current = setTimeout(() => show(), hoverDelayMs);
          else show();
        }}
        onMouseLeave={() => {
          clearTimeout(hoverTimer.current);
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
          if (onSelect) { onSelect(); close(); return; }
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
            <EmbeddedStatusHelp>{content}</EmbeddedStatusHelp>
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
  actions,
}: {
  piece: Piece;
  bonuses: Bonus[];
  stage?: string;
  children: ReactNode;
  actions?: ReactNode;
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
              {displayLabel(s.label)}: {s.value}
            </p>
          ))}
          <BonusDescriptions bonuses={bonuses} />
          {actions}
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
  const text = bonus.display_text ?? bonus.source_text ?? t("sourceMissing");
  const sakuraPair = bonus.rows.some((row) =>
    row.id.includes("/effect:intake:accessory_set_sakura:"),
  );
  return (
    <>
      <p className="original-text">
        <StatusText text={sakuraPair ? sakuraPowerText(text) : text} />
      </p>
      {(Boolean(bonus.display_text) ||
        (bonus.editorial_notes?.length ?? 0) > 0) && (
        <details>
          <summary>{uiText("Original source")}</summary>
          <p className="original-text">
            <StatusText text={bonus.source_text ?? t("sourceMissing")} />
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
