import { useMemo, useState, type ReactNode } from "react";
import type {
  AccessoryBuild,
  EquipmentBuild,
  EquipmentBuildRaw,
  GrantedBuildImmunity,
  ConditionalEffect,
} from "./api";
import type { NinjaBuildView } from "./ninjaView";
import { t, tf } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { BonusText } from "./ItemDetailsPopover";
import { metrics, metricChanges, type Category } from "./builderMetrics";
import { DataTable } from "./DataTable";
import { effectColumns } from "./PlayerDetail";

type Result = EquipmentBuild | AccessoryBuild | NinjaBuildView;
const filters = ["wbAll", "wbOff", "wbDef", "wbCC", "wbSpecial"] as const;
function bonusRows(
  bonuses: (
    | EquipmentBuild["active_bonuses"][number]
    | AccessoryBuild["active_bonuses"][number]
  )[],
) {
  return bonuses.map((b, i) => {
    const title =
      "threshold" in b
        ? tf("ebBonusTitle", { set: b.set_name, threshold: b.threshold })
        : b.kind === "PAIR"
          ? tf("abBonusPairTitle", {
              set: b.set_name,
              family: displayLabel(b.category ?? ""),
            })
          : tf("abBonusFullTitle", { set: b.set_name });
    return (
      <details key={i}>
        <summary>
          {title} <span className="tag">{displayLabel(b.text.stage)}</span>
        </summary>
        <BonusText bonus={b.text} />
      </details>
    );
  });
}
function origin(title: string, contents: ReactNode[]) {
  return (
    contents.length > 0 && (
      <details className="wb-source">
        <summary>
          {title} · {contents.length}
        </summary>
        {contents}
      </details>
    )
  );
}
export function BuilderReadout({
  result,
  children,
}: {
  result: Result;
  children: ReactNode;
}) {
  const [detailsOpen, openDetails] = useState(false);
  const [total, setTotal] = useState(true);
  const [filter, setFilter] = useState<"wbAll" | Category>("wbAll");
  const [include, setInclude] = useState(true);
  const ninja = "context" in result ? result : undefined;
  const rows = useMemo(() => {
    const raw =
      "raw" in result ? result.raw : (result.technical as EquipmentBuildRaw);
    return metrics(
      result.summary,
      result.ledger,
      raw ?? {},
      (r) => include || !("origin" in r) || r.origin !== "NINJA",
    );
  }, [result, include]);
  const [history, setHistory] = useState({ rows, previous: rows });
  if (history.rows !== rows) setHistory({ rows, previous: history.rows });
  const changes = metricChanges(history.previous, rows);
  const visible = rows.filter(
    (m) => (filter === "wbAll" || m.category === filter) && m.value !== 0,
  );
  const removed = changes.filter(
    (c) =>
      c.after === "—" &&
      history.previous.some(
        (m) => m.key === c.key && (filter === "wbAll" || m.category === filter),
      ),
  );
  const effects = result.conditional_effects.filter(
    (e) => include || !("origin" in e) || e.origin !== "NINJA",
  );
  const showSpecial = filter === "wbAll" || filter === "wbSpecial";
  const ninjaSources = new Map<string, NinjaBuildView["ledger"]>();
  for (const r of ninja?.ledger ?? [])
    if (include && r.origin === "NINJA") {
      const group = ninjaSources.get(r.source);
      if (group) group.push(r);
      else ninjaSources.set(r.source, [r]);
    }
  const gear =
    "active_bonuses" in result ? bonusRows(result.active_bonuses) : [];
  const raw = ninja?.technical as EquipmentBuildRaw | undefined;
  const gearImmunities: GrantedBuildImmunity[] = ninja
    ? [
        ...(raw?.equipment?.immunities ?? []),
        ...(raw?.accessories?.immunities ?? []),
      ]
    : "raw" in result && Array.isArray(result.raw.immunities)
      ? result.raw.immunities
      : [];
  const previews = ninja
    ? [...ninja.equipment.previews, ...ninja.accessories.previews]
    : "previews" in result
      ? result.previews
      : [];
  const immunities = [
    ...(include ? (ninja?.immunities ?? []) : []),
    ...gearImmunities.map(({ immunity, source }) => ({
      mechanic: displayLabel(
        immunity.mechanic_id.split(":").pop()!.replaceAll("_", " "),
      ),
      value: immunity.value,
      source: [
        previews.find((p) => p.set_id === source.set_id)?.set_name ??
          source.set_id,
        source.pair,
        source.threshold,
        source.stage,
      ]
        .filter(Boolean)
        .join(" · "),
    })),
  ];
  const showImmune =
    immunities.length > 0 && (showSpecial || filter === "wbCC");
  return (
    <section className="wb-readout">
      <header>
        <h2>{t("wbResult")}</h2>
        <div className="wb-tools">
          {ninja && (
            <label>
              <input
                type="checkbox"
                checked={include}
                onChange={(e) => setInclude(e.target.checked)}
              />
              {t("wbInclude")}
            </label>
          )}
          <button aria-pressed={!total} onClick={() => setTotal(false)}>
            {t("setByBonus")}
          </button>
          <button aria-pressed={total} onClick={() => setTotal(true)}>
            {t("wbTotal")}
          </button>
        </div>
      </header>
      {total ? (
        <>
          <div className="wb-tools wb-categories">
            {filters.map((f) => (
              <button
                key={f}
                aria-pressed={filter === f}
                onClick={() => setFilter(f)}
              >
                {t(f)}
              </button>
            ))}
          </div>
          <div className="wb-metrics">
            {visible.map((m) => (
              <details key={m.key}>
                <summary>
                  {displayLabel(m.stat)} <b>{m.text}</b>{" "}
                  <small>{changes.find((c) => c.key === m.key)?.delta}</small>
                </summary>
                {m.parts.map((p, i) => (
                  <p key={i}>
                    {p.source} <b>{p.value}</b>
                  </p>
                ))}
              </details>
            ))}
            {removed.map((m) => (
              <p key={m.key}>
                {displayLabel(m.stat)} · {m.before} → {m.after}{" "}
                <small>{m.delta}</small>
              </p>
            ))}
          </div>
          {showImmune && (
            <details>
              <summary>
                {t("wbImmunity")} · {immunities.length}
              </summary>
              {immunities.map((m, i) => (
                <p key={i}>
                  {displayLabel(m.mechanic)} · {m.source}
                </p>
              ))}
            </details>
          )}
          {showSpecial && effects.length > 0 && (
            <details>
              <summary>
                {t("ebTabConditional")} · {effects.length}
              </summary>
              {effects.map(
                (
                  e:
                    | ConditionalEffect
                    | NinjaBuildView["conditional_effects"][number],
                  i,
                ) => (
                  <details key={i}>
                    <summary>
                      {e.source} · {displayLabel(e.timing)}
                    </summary>
                    <DataTable
                      rows={e.rows}
                      columns={effectColumns}
                      rowId={(r) => r.id}
                    />
                  </details>
                ),
              )}
            </details>
          )}
          {!visible.length &&
            !removed.length &&
            !showImmune &&
            !(showSpecial && effects.length > 0) && (
              <p className="muted">{t("wbNoRows")}</p>
            )}
        </>
      ) : ninja ? (
        <>
          {origin(
            ninja.ninja.name,
            Array.from(ninjaSources, ([name, parts]) => (
              <details key={name}>
                <summary>{name}</summary>
                {parts.map((r) => (
                  <p key={r.id}>
                    {displayLabel(r.stat)} <b>{r.value}</b>
                  </p>
                ))}
              </details>
            )),
          )}
          {origin(t("Equipment"), bonusRows(ninja.equipment.active_bonuses))}
          {origin(
            t("Accessories"),
            bonusRows(ninja.accessories.active_bonuses),
          )}
          {!ninjaSources.size &&
            !ninja.equipment.active_bonuses.length &&
            !ninja.accessories.active_bonuses.length && (
              <p>{t("ebBonusEmpty")}</p>
            )}
        </>
      ) : gear.length ? (
        gear
      ) : (
        <p className="muted">{t("ebBonusEmpty")}</p>
      )}
      <details
        className="wb-detailed"
        onToggle={(e) => {
          if (e.currentTarget.open) openDetails(true);
        }}
      >
        <summary>{t("wbDetails")}</summary>
        {detailsOpen && children}
      </details>
    </section>
  );
}
