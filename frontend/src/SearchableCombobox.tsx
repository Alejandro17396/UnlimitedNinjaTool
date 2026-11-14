import {
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { t } from "./i18n";
import "./searchableCombobox.css";

/** Catalogue artwork is served by the desktop backend. Only request icons inside the open list. */
function VisiblePreview({ children }: { children: ReactNode }) {
  const anchor = useRef<HTMLSpanElement>(null);
  const [visible, setVisible] = useState(
    typeof IntersectionObserver === "undefined",
  );
  useEffect(() => {
    if (visible || !anchor.current) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          setVisible(true);
          observer.disconnect();
        }
      },
      { root: anchor.current.closest(".searchable-combobox-popup") },
    );
    observer.observe(anchor.current);
    return () => observer.disconnect();
  }, [visible]);
  return (
    <span className="cmp-option-art" ref={anchor} aria-hidden="true">
      {visible && children}
    </span>
  );
}

/** Editable single selection. Names are searchable; identifiers only identify the chosen row. */
export function SearchableCombobox({
  label,
  options,
  value,
  onChange,
  placeholder,
  disabled = false,
  queryResetKey,
  renderPreview,
}: {
  label: string;
  options: { value: string; label: string }[];
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  disabled?: boolean;
  /** Optional external navigation identity; changing it discards an unfinished search. */
  queryResetKey?: string;
  /** An initially visible visual library using the same search and keyboard selection. */
  renderPreview?: (value: string) => ReactNode;
}) {
  const id = useId();
  const [query, setQuery] = useState<string>();
  useLayoutEffect(() => {
    if (queryResetKey !== undefined) setQuery(undefined);
  }, [queryResetKey]);
  const [open, setOpen] = useState(!!renderPreview);
  const [active, setActive] = useState(0);
  const composing = useRef(false);
  const selected = options.find((option) => option.value === value);
  const visible = options.filter((option) =>
    option.label
      .toLocaleLowerCase()
      .includes((query ?? "").trim().toLocaleLowerCase()),
  );
  const index = visible.length ? Math.min(active, visible.length - 1) : -1;
  const optionId = (i: number) => `${id}-option-${i}`;
  useLayoutEffect(() => {
    if (open && index >= 0)
      document
        .getElementById(optionId(index))
        ?.scrollIntoView?.({ block: "nearest" });
  }, [open, index, query]);
  const choose = (option: (typeof options)[number]) => {
    onChange(option.value);
    setQuery(undefined);
    setOpen(false);
    setActive(0);
  };
  return (
    <div
      className="searchable-combobox"
      onBlur={(e) => {
        if (!renderPreview && !e.currentTarget.contains(e.relatedTarget))
          setOpen(false);
      }}
    >
      <label htmlFor={id}>{label}</label>
      <input
        id={id}
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={open}
        aria-controls={open ? `${id}-list` : undefined}
        aria-activedescendant={open && index >= 0 ? optionId(index) : undefined}
        autoComplete="off"
        placeholder={placeholder}
        disabled={disabled}
        value={query ?? selected?.label ?? ""}
        onFocus={() => setOpen(true)}
        onClick={() => setOpen(true)}
        onChange={(e) => {
          setQuery(e.target.value);
          setOpen(true);
          setActive(0);
          if (value) onChange("");
        }}
        onCompositionStart={() => {
          composing.current = true;
        }}
        onCompositionEnd={() => {
          composing.current = false;
        }}
        onKeyDown={(e) => {
          if (composing.current || e.nativeEvent.isComposing) return;
          if (e.key === "ArrowDown" || e.key === "ArrowUp") {
            e.preventDefault();
            setOpen(true);
            setActive(
              !open
                ? e.key === "ArrowDown"
                  ? 0
                  : Math.max(0, visible.length - 1)
                : Math.max(
                    0,
                    Math.min(
                      visible.length - 1,
                      index + (e.key === "ArrowDown" ? 1 : -1),
                    ),
                  ),
            );
          } else if (open && (e.key === "Home" || e.key === "End")) {
            e.preventDefault();
            setActive(e.key === "Home" ? 0 : Math.max(0, visible.length - 1));
          } else if (open && e.key === "Enter") {
            e.preventDefault();
            if (index >= 0) choose(visible[index]);
          } else if (open && e.key === "Escape") {
            e.preventDefault();
            e.stopPropagation();
            setOpen(false);
          }
        }}
      />
      {open && (
        <div
          className={
            renderPreview
              ? "searchable-combobox-popup cmp-visual-options"
              : "searchable-combobox-popup"
          }
        >
          <ul id={`${id}-list`} role="listbox" aria-label={label}>
            {visible.map((option, i) => (
              <li
                key={option.value}
                id={optionId(i)}
                role="option"
                aria-label={option.label}
                aria-selected={option.value === value}
                data-active={index === i}
                onPointerDown={(e) => e.preventDefault()}
                onMouseMove={renderPreview ? undefined : () => setActive(i)}
                onClick={() => choose(option)}
              >
                {renderPreview && (
                  <VisiblePreview>{renderPreview(option.value)}</VisiblePreview>
                )}
                {option.label}
              </li>
            ))}
          </ul>
          {!disabled && !visible.length && (
            <p role="status">{t("cmpNoMatches")}</p>
          )}
        </div>
      )}
    </div>
  );
}
