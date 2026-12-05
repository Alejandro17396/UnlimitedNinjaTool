import { useState } from "react";
import { useLocale } from "./i18n";

interface Props {
  label: string;
  index: bigint;
  maximum: bigint;
  exact: boolean;
  onMove: (difference: bigint) => void;
}

/** Navigation uses one-based ranks on screen. Variant ranks can exceed Number.MAX_SAFE_INTEGER. */
export function RankInput({ label, index, maximum, exact, onMove }: Props) {
  const language = useLocale(),
    es = language === "es";
  const [draft, setDraft] = useState<string | null>(null);
  const position = index + 1n;
  const text = draft ?? position.toString();
  const target = /^\d+$/.test(text) ? BigInt(text) : 0n;
  const valid = target >= 1n && target <= maximum;
  const dirty = draft !== null && target !== position;
  const hint = es
    ? "Escribe el número y pulsa Intro"
    : "Enter a number and press Enter";
  return (
    <form
      className="nx-rank"
      aria-label={label}
      onSubmit={(event) => {
        event.preventDefault();
        if (valid) {
          setDraft(null);
          onMove(target - position);
        }
      }}
    >
      <input
        type="text"
        inputMode="numeric"
        autoComplete="off"
        spellCheck={false}
        aria-label={(es ? "Ir a · " : "Go to · ") + label}
        aria-invalid={dirty && !valid}
        title={hint}
        value={text}
        style={{ width: Math.min(14, Math.max(3, text.length + 1)) + "ch" }}
        onFocus={(event) => event.target.select()}
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") setDraft(null);
        }}
      />
      {dirty ? (
        <button type="submit" disabled={!valid}>
          {es ? "Ir" : "Go"}
        </button>
      ) : (
        <span>
          {" "}
          /{" "}
          {exact && maximum > 1n ? (
            <button
              className="nx-last"
              type="button"
              title={es ? "Ir al último" : "Go to last"}
              aria-label={(es ? "Ir al último · " : "Go to last · ") + label}
              onClick={() => {
                setDraft(null);
                onMove(maximum - position);
              }}
            >
              {maximum.toLocaleString(language)}
            </button>
          ) : maximum > 0n ? (
            maximum.toLocaleString(language) + (exact ? "" : "+")
          ) : (
            "…"
          )}
        </span>
      )}
      {dirty && !valid && (
        <small role="status">
          {es ? "Intervalo" : "Range"} 1–{maximum.toLocaleString(language)}
          {!exact && (es ? " · Recuento parcial" : " · Partial count")}
        </small>
      )}
    </form>
  );
}
