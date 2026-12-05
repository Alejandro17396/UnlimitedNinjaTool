import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import { t, useLocale } from "./i18n";
import { assetUrl } from "./api";
import {
  explainStatus,
  statusLabel,
  recognizeStatuses,
  useStatusHelpVersion,
  type StatusMention,
  type StatusReference,
} from "./status-help/recognition";

const icons = import.meta.glob<string>("./status-help/icons/*.{png,jpg}", {
  eager: true,
  query: "?url",
  import: "default",
});
type Selection = { key: string; mention: StatusMention };
interface EmbeddedHelp {
  id: string;
  selection?: Selection;
  select: (selection?: Selection) => void;
  register: (key: string, present: boolean) => () => void;
}
const EmbeddedContext = createContext<EmbeddedHelp | null>(null);

export function HelpContent({
  mention,
  iconSource,
  localize = false,
}: {
  mention: StatusMention;
  iconSource?: string;
  localize?: boolean;
}) {
  const { definition } = mention;
  const spanish = useLocale() === "es" && localize;
  const explanation = explainStatus(mention, spanish);
  const [failed, setFailed] = useState(false);
  useEffect(
    () => setFailed(false),
    [definition.icon, definition.iconAssetId, iconSource],
  );
  const src =
    iconSource ??
    (definition.iconAssetId
      ? assetUrl(definition.iconAssetId)
      : definition.icon && icons[`./status-help/icons/${definition.icon}`]);
  return (
    <>
      <div className="status-help-heading">
        {src && !failed && (
          <img
            src={src}
            alt=""
            className="status-help-icon"
            onError={() => setFailed(true)}
          />
        )}
        <div>
          <strong>{definition.name}</strong>
          <small>{statusLabel(definition.category, spanish)}</small>
        </div>
      </div>
      <p>{explanation.description}</p>
      {explanation.magnitudeNote && (
        <p className="status-help-note">{explanation.magnitudeNote}</p>
      )}
      {explanation.qualification && (
        <p className="status-help-qualification">{explanation.qualification}</p>
      )}
      <p className="status-help-removal">{explanation.removal}</p>
    </>
  );
}

/** The parent card owns this explanation area, independently of its popover controller. */
export function EmbeddedStatusHelp({ children }: { children: ReactNode }) {
  const id = useId();
  const [selection, select] = useState<Selection>();
  const registrations = useRef(new Set<string>());
  const [present, setPresent] = useState(false);
  const register = useCallback((key: string, hasHelp: boolean) => {
    if (hasHelp) registrations.current.add(key);
    else registrations.current.delete(key);
    setPresent(registrations.current.size > 0);
    return () => {
      registrations.current.delete(key);
      setPresent(registrations.current.size > 0);
      select((current) =>
        current?.key.startsWith(`${key}/`) ? undefined : current,
      );
    };
  }, []);
  const value = useMemo(
    () => ({ id, selection, select, register }),
    [id, selection, register],
  );
  return (
    <EmbeddedContext.Provider value={value}>
      <div className="item-popover-content">{children}</div>
      {present && (
        <div
          id={id}
          role="region"
          aria-label={t("statusHelp")}
          className="status-help-footer"
          aria-live="polite"
        >
          {selection ? (
            <HelpContent mention={selection.mention} />
          ) : (
            <p className="status-help-prompt">{t("statusHelpPrompt")}</p>
          )}
        </div>
      )}
    </EmbeddedContext.Provider>
  );
}

/** Presentation-only span annotations: original characters, whitespace and numbers are retained. */
export function StatusText({
  text,
  heading,
  reference,
  effectRowId,
  sourceMentions,
}: {
  text: string;
  heading?: string;
  reference?: StatusReference;
  effectRowId?: string;
  sourceMentions?: StatusMention[];
}) {
  const embedded = useContext(EmbeddedContext);
  const registryVersion = useStatusHelpVersion();
  const instance = useId();
  const tooltipId = `${instance}-tooltip`;
  const mentions = useMemo(
    () =>
      sourceMentions ??
      recognizeStatuses(text, { heading, reference, effectRowId }),
    [text, heading, reference, effectRowId, registryVersion, sourceMentions],
  );
  const [selection, setSelection] = useState<{
    mention: StatusMention;
    index: number;
    anchor: HTMLElement;
    pinned: boolean;
  }>();
  const tooltip = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const [position, setPosition] = useState({ left: 12, top: 12, zIndex: "" });
  const register = embedded?.register;
  useLayoutEffect(
    () => register?.(instance, mentions.length > 0),
    [instance, register, mentions],
  );
  const cancel = () => clearTimeout(timer.current);
  useEffect(() => () => clearTimeout(timer.current), []);
  useEffect(() => {
    const replace = (event: Event) => {
      if ((event as CustomEvent<string>).detail !== instance) {
        clearTimeout(timer.current);
        setSelection(undefined);
      }
    };
    document.addEventListener("status-help-open", replace);
    return () => document.removeEventListener("status-help-open", replace);
  }, [instance]);
  useEffect(() => {
    setSelection(undefined);
  }, [text, heading, reference, effectRowId, registryVersion]);

  useLayoutEffect(() => {
    if (!selection || !tooltip.current) return;
    const anchor = selection.anchor.getBoundingClientRect();
    const panel = tooltip.current.getBoundingClientRect();
    const width = panel.width || 340;
    const height = panel.height || 190;
    const roomBelow = window.innerHeight - anchor.bottom - 12;
    // Custom dialogs and their tooltips are ordered siblings in the body portal.
    const modal = selection.anchor.closest(".modal");
    setPosition({
      zIndex: modal ? getComputedStyle(modal).zIndex : "",
      left: Math.max(12, Math.min(anchor.left, window.innerWidth - width - 12)),
      top: Math.max(
        12,
        Math.min(
          roomBelow >= height ? anchor.bottom + 7 : anchor.top - height - 7,
          window.innerHeight - height - 12,
        ),
      ),
    });
  }, [selection]);
  useEffect(() => {
    if (!selection) return;
    const close = () => {
      cancel();
      setSelection(undefined);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        close();
      }
    };
    const outside = (e: PointerEvent) => {
      if (
        !selection.anchor.contains(e.target as Node) &&
        !tooltip.current?.contains(e.target as Node)
      )
        close();
    };
    const scroll = (e: Event) => {
      if (!tooltip.current?.contains(e.target as Node)) close();
    };
    document.addEventListener("keydown", key);
    document.addEventListener("pointerdown", outside);
    document.addEventListener("scroll", scroll, true);
    window.addEventListener("resize", close);
    return () => {
      document.removeEventListener("keydown", key);
      document.removeEventListener("pointerdown", outside);
      document.removeEventListener("scroll", scroll, true);
      window.removeEventListener("resize", close);
    };
  }, [selection]);

  function show(
    mention: StatusMention,
    index: number,
    anchor: HTMLElement,
    pinned = false,
  ) {
    cancel();
    if (embedded) embedded.select({ key: `${instance}/${index}`, mention });
    else {
      document.dispatchEvent(
        new CustomEvent("status-help-open", { detail: instance }),
      );
      setSelection((current) =>
        current?.pinned && !pinned
          ? current
          : { mention, index, anchor, pinned },
      );
    }
  }
  function leave() {
    cancel();
    if (embedded) return; // Keep the explanation while reading the same card.
    timer.current = setTimeout(
      () =>
        setSelection((current) =>
          current?.pinned || document.activeElement === current?.anchor
            ? current
            : undefined,
        ),
      150,
    );
  }

  if (!mentions.length) return <>{text}</>;
  const parts: ReactNode[] = [];
  let cursor = 0;
  mentions.forEach((mention, index) => {
    const key = `${instance}/${index}`;
    parts.push(text.slice(cursor, mention.start));
    const describedBy = embedded
      ? embedded.selection?.key === key
        ? embedded.id
        : undefined
      : selection?.index === index
        ? tooltipId
        : undefined;
    parts.push(
      <button
        key={key}
        type="button"
        className="status-help-trigger"
        aria-describedby={describedBy}
        onMouseEnter={(e) => show(mention, index, e.currentTarget)}
        onMouseLeave={leave}
        onFocus={(e) => show(mention, index, e.currentTarget)}
        onBlur={leave}
        onClick={(e) => {
          if (!embedded && selection?.index === index && selection.pinned) {
            cancel();
            setSelection(undefined);
          } else show(mention, index, e.currentTarget, true);
        }}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            e.stopPropagation();
            cancel();
            if (embedded) embedded.select(undefined);
            else setSelection(undefined);
          }
        }}
      >
        {text.slice(mention.start, mention.end)}
      </button>,
    );
    cursor = mention.end;
  });
  parts.push(text.slice(cursor));
  return (
    <>
      {parts}
      {!embedded &&
        selection &&
        createPortal(
          <div
            ref={tooltip}
            id={tooltipId}
            role="tooltip"
            className="status-help-tooltip"
            style={position}
            onMouseEnter={cancel}
            onMouseLeave={leave}
          >
            <HelpContent
              mention={selection.mention}
              localize={sourceMentions !== undefined}
            />
          </div>,
          selection.anchor.closest("dialog") ?? document.body,
        )}
    </>
  );
}
