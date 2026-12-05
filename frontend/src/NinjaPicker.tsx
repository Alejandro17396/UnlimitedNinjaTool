import { useEffect, useRef, useState } from "react";
import { useLocale } from "./i18n";
import { Media } from "./Media";
import type { NinjaOption } from "./ninjaGeneratorApi";

export function NinjaPicker({
  options,
  initial,
  apply,
  close,
}: {
  options: NinjaOption[];
  initial: string[];
  apply: (ids: string[]) => void;
  close: () => void;
}) {
  const language = useLocale(),
    es = language === "es";
  const dialog = useRef<HTMLDialogElement>(null);
  const [picked, setPicked] = useState(new Set(initial));
  const [query, setQuery] = useState("");
  useEffect(() => {
    const node = dialog.current!;
    node.showModal();
    return () => node.close();
  }, []);
  const ordered = [...options].sort((a, b) =>
    a.name.localeCompare(b.name, language, { sensitivity: "base" }),
  );
  const normalize = (text: string) =>
    text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const shown = ordered.filter((n) =>
    normalize(n.name).includes(normalize(query.trim())),
  );
  const toggle = (id: string) =>
    setPicked((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  return (
    <dialog
      className="nx-picker"
      ref={dialog}
      onCancel={close}
      aria-labelledby="nx-picker-title"
    >
      <header>
        <h2 id="nx-picker-title">{es ? "Elegir ninjas" : "Choose ninjas"}</h2>
        <button aria-label={es ? "Cerrar" : "Close"} onClick={close}>
          ×
        </button>
      </header>
      <input
        autoFocus
        type="search"
        aria-label={es ? "Buscar por nombre" : "Search by name"}
        placeholder={es ? "Buscar por nombre…" : "Search by name…"}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      <div className="nx-picker-tools">
        <span>
          {shown.length} {es ? "resultados" : "results"}
        </span>
        <button
          disabled={!shown.length}
          onClick={() =>
            setPicked(new Set([...picked, ...shown.map((n) => n.id)]))
          }
        >
          {es ? "Seleccionar visibles" : "Select visible"}
        </button>
        <button disabled={!picked.size} onClick={() => setPicked(new Set())}>
          {es ? "Limpiar selección" : "Clear selection"}
        </button>
      </div>
      <div className="nx-picker-list">
        {shown.map((n) => (
          <label key={n.id}>
            <input
              type="checkbox"
              checked={picked.has(n.id)}
              onChange={() => toggle(n.id)}
            />
            <Media id={n.portrait_id} name={n.name} />
            <span>{n.name}</span>
          </label>
        ))}
        {!shown.length && <p>{es ? "Sin coincidencias" : "No matches"}</p>}
      </div>
      <footer>
        <span aria-live="polite">
          {picked.size} {es ? "seleccionados" : "selected"}
        </span>
        <button onClick={close}>{es ? "Cancelar" : "Cancel"}</button>
        <button className="primary" onClick={() => apply([...picked])}>
          {es ? "Aplicar selección" : "Apply selection"}
        </button>
      </footer>
    </dialog>
  );
}
