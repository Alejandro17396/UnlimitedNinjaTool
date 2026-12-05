import { useState, type ReactNode } from "react";
import { useLocale } from "./i18n";

export function GeneratorFilters({
  criteria,
  scope,
  order,
  count,
  sortCount,
  accessory,
}: {
  criteria: ReactNode;
  scope: ReactNode;
  order: ReactNode;
  count: number;
  sortCount: number;
  accessory: boolean;
}) {
  const es = useLocale() === "es";
  const [selected, select] = useState("criteria");
  const pages = [
    {
      key: "criteria",
      name: es ? "Criterios" : "Criteria",
      count,
      body: criteria,
    },
    {
      key: "scope",
      name: accessory
        ? es
          ? "Pares y catálogo"
          : "Pairs and catalogue"
        : es
          ? "Composiciones y catálogo"
          : "Compositions and catalogue",
      body: scope,
    },
    {
      key: "order",
      name: es ? "Orden" : "Sort order",
      count: sortCount,
      body: order,
    },
  ];
  return (
    <>
      <div
        className="gx-filternav"
        role="group"
        aria-label={es ? "Editar filtros" : "Edit filters"}
      >
        {pages.map((p) => (
          <button
            type="button"
            key={p.key}
            aria-pressed={p.key === selected}
            onClick={() => select(p.key)}
          >
            {p.name}
            {!!p.count && <span>{p.count}</span>}
          </button>
        ))}
      </div>
      {pages.map((p) => (
        <section
          className={"gx-filterpage gx-" + p.key + "-page"}
          key={p.key}
          aria-label={p.name}
          hidden={p.key !== selected}
        >
          {p.body}
        </section>
      ))}
    </>
  );
}
