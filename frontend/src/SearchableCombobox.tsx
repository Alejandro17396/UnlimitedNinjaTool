import { useId, useLayoutEffect, useRef, useState } from "react";
import { t } from "./i18n";
import "./searchableCombobox.css";

/** Editable single selection. Names are searchable; identifiers only identify the chosen row. */
export function SearchableCombobox({
  label,
  options,
  value,
  onChange,
  placeholder,
  disabled = false,
  queryResetKey,
}: {
  label: string;
  options: { value: string; label: string }[];
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  disabled?: boolean;
  /** Optional external navigation identity; changing it discards an unfinished search. */
  queryResetKey?: string;
}) {
  const id = useId();
  const [query, setQuery] = useState<string>();
  useLayoutEffect(() => {
    if (queryResetKey !== undefined) setQuery(undefined);
  }, [queryResetKey]);
  const [open, setOpen] = useState(false);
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
        if (!e.currentTarget.contains(e.relatedTarget)) setOpen(false);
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
        <div className="searchable-combobox-popup">
          <ul id={`${id}-list`} role="listbox" aria-label={label}>
            {visible.map((option, i) => (
              <li
                key={option.value}
                id={optionId(i)}
                role="option"
                aria-selected={option.value === value}
                data-active={index === i}
                onPointerDown={(e) => e.preventDefault()}
                onMouseMove={() => setActive(i)}
                onClick={() => choose(option)}
              >
                {option.label}
              </li>
            ))}
          </ul>
          {!visible.length && <p role="status">{t("cmpNoMatches")}</p>}
        </div>
      )}
    </div>
  );
}
