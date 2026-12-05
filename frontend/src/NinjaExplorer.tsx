import { RankInput } from "./RankInput";
import { metrics, metricChanges, type Metric } from "./builderMetrics";
import { t } from "./i18n";
import { ProfileCounter } from "./ProfileCounter";
import { useLayoutEffect, useRef, useState } from "react";
import { useLocale } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { engineText } from "./i18n/engine-presentation";
import { Media } from "./Media";
import { Nature } from "./Nature";
import { CompareButton } from "./Comparison";
import { NinjaConcretePieces } from "./NinjaConcretePieces";
import { useEvaluation } from "./useEvaluation";
import { SYMBOL } from "./SemanticFilters";
import {
  ninjaGeneratorApi as api,
  projectionText,
  type NinjaGeneratorOptions,
  type NinjaResult,
  type NinjaSearch,
  type ConcreteBuildPresentation,
  type DomainProfile,
} from "./ninjaGeneratorApi";
import type { NinjaBuild, NinjaBuildDraft } from "./api";

function Step({
  label,
  index,
  total,
  more,
  move,
}: {
  label: string;
  index: bigint;
  total?: string | null;
  more: boolean;
  move: (d: bigint) => void;
}) {
  const es = useLocale() === "es";
  return (
    <div className="nx-step">
      <b>{label}</b>
      <div>
        <button
          aria-label={(es ? "Anterior · " : "Previous · ") + label}
          disabled={!index}
          onClick={() => move(-1n)}
        >
          ‹
        </button>
        <RankInput
          key={String(index)}
          label={label}
          index={index}
          maximum={total ? BigInt(total) : index + 1n}
          exact={total != null}
          onMove={move}
        />
        <button
          aria-label={(es ? "Siguiente · " : "Next · ") + label}
          disabled={!more}
          onClick={() => move(1n)}
        >
          ›
        </button>
      </div>
    </div>
  );
}
export type ExplorerPosition = {
  session: string;
  ninja: string;
  family: number;
  profile: number;
  variant: string;
};
type Props = {
  saved?: ExplorerPosition;
  remember: (pos: ExplorerPosition) => void;
  options: NinjaGeneratorOptions;
  search: NinjaSearch;
  results: NinjaResult[];
  open: (build: NinjaBuildDraft) => void;
};
type Snapshot = {
  id: string;
  label: string;
  stats: Metric[];
  pieces: Map<string, string>;
};
function snapshot(
  id: string,
  label: string,
  build: NinjaBuild,
  pres: ConcreteBuildPresentation,
): Snapshot {
  const stats = metrics(build.summary, build.ledger, build.raw ?? {});
  const es = document.documentElement.lang === "es";
  const pieces = new Map<string, string>();
  for (const [domain, gear] of [
    ["Equipment", pres.equipment],
    ["Accessories", pres.accessories],
  ] as const)
    for (const slot of gear.slots)
      pieces.set(
        (domain === "Equipment"
          ? es
            ? "Equipo"
            : "Equipment"
          : es
            ? "Accesorios"
            : "Accessories") +
          " · " +
          displayLabel(slot.slot_label),
        [slot.selection?.set_name, slot.selection?.stage]
          .filter(Boolean)
          .join(" · "),
      );
  return { id, label, stats, pieces };
}
export function NinjaExplorer({
  options: o,
  search,
  results,
  open,
  saved,
  remember,
}: Props) {
  const es = useLocale() === "es";
  const pos = saved?.session === search.session_id ? saved : undefined;
  const choice = pos?.ninja ?? "",
    family = pos?.family ?? 0,
    profile = pos?.profile ?? 0,
    variant = BigInt(pos?.variant ?? "0");
  const [reference, setReference] = useState<Parameters<typeof snapshot>>(),
    [view, setView] = useState(0),
    [gear, setGear] = useState(0);
  const r = results.find((n) => n.ninja_id === choice) ?? results[0];
  const n = o.ninjas.find((n) => n.id === r?.ninja_id),
    sid = search.session_id;
  const fp = Math.floor(family / 10) * 10,
    pp = Math.floor(profile / 5) * 5,
    vp = (variant / 6n) * 6n;
  const families = useEvaluation(
    r
      ? JSON.stringify([
          sid,
          r.ninja_id,
          fp,
          r.found_families ?? r.families.value,
        ])
      : undefined,
    () => api.families(sid, r.ninja_id, fp),
  );
  const f = !families.pending ? families.result?.[family - fp] : undefined;
  const profiles = useEvaluation(
    f ? JSON.stringify([sid, n?.id, f.id, pp]) : undefined,
    () => api.profiles(sid, f!.id, pp),
  );
  const p =
    f && !profiles.pending ? profiles.result?.items[profile - pp] : undefined;
  const variants = useEvaluation(
    p ? JSON.stringify([sid, n?.id, f!.id, p.id, String(vp)]) : undefined,
    () => api.concrete(sid, f!.id, p!.id, String(vp)),
  );
  const idx = Number(variant - vp);
  const b = p && !variants.pending ? variants.result?.items[idx] : undefined;
  const pres = b ? variants.result?.presentation[idx] : undefined;
  const token = b
    ? JSON.stringify([sid, n?.id, f!.id, p!.id, String(variant)])
    : undefined;
  const evaluation = useEvaluation(token, () =>
    api.inspect(sid, f!.id, p!.id, String(variant)),
  );
  const build = b && !evaluation.pending ? evaluation.result : undefined;
  const curr =
    build && pres && token
      ? snapshot(
          token,
          [
            n?.name,
            "F" + (family + 1),
            "P" + (profile + 1),
            "#" + String(variant + 1n),
          ].join(" · "),
          build,
          pres,
        )
      : undefined;
  const pin = reference ? snapshot(...reference) : undefined;
  const detail = useRef<HTMLDivElement>(null);
  const reserveHeight = () => {
    const el = detail.current;
    if (el) el.style.minHeight = el.offsetHeight + "px";
  };
  useLayoutEffect(() => {
    const el = detail.current,
      pane = el?.closest<HTMLElement>(".ninja-generator");
    if (!build || !el || !pane || !el.style.minHeight) return;
    const visibleBottom =
      pane.getBoundingClientRect().bottom -
      parseFloat(getComputedStyle(pane).paddingBottom);
    el.style.minHeight =
      pane.scrollTop > 0
        ? Math.max(
            0,
            Math.ceil(visibleBottom - el.getBoundingClientRect().top),
          ) + "px"
        : "";
  }, [build]);
  const navigate = (
    ninja: string,
    family: number,
    profile: number,
    variant: bigint,
  ) => {
    reserveHeight();
    remember({
      session: sid,
      ninja,
      family,
      profile,
      variant: String(variant),
    });
  };
  const selectNinja = (id: string) => navigate(id, 0, 0, 0n);
  const moves = [
    (d: bigint) => navigate(r.ninja_id, family + Number(d), 0, 0n),
    (d: bigint) => navigate(r.ninja_id, family, profile + Number(d), 0n),
    (d: bigint) => navigate(r.ninja_id, family, profile, variant + d),
  ];
  const domain = (profile: DomainProfile, names: Record<string, string>) =>
    profile.signature.sets
      .map((set) => set.pieces + "× " + (names[set.set_id] ?? set.set_id))
      .join(" · ");
  const err = [families, profiles, variants, evaluation].find(
    (req) => req.error,
  );
  if (!r || !n)
    return (
      <p>
        {search.progress?.status === "RUNNING"
          ? es
            ? "Buscando la primera familia…"
            : "Finding the first family…"
          : es
            ? "No hay familias verificadas con estos filtros."
            : "No verified families for these filters."}
      </p>
    );
  const fname = es ? "Familia" : "Family",
    pname = es ? "Perfil de bonos" : "Bonus profile",
    vname = es ? "Variante" : "Variant";
  const familyCount = r.found_families ?? r.families.value;
  const statLabel = (row: Metric, rows: Metric[]) => {
    const unit = row.text.includes("%")
      ? "%"
      : row.text.includes("×")
        ? "×"
        : es
          ? "puntos"
          : "points";
    return (
      displayLabel(row.stat) +
      (rows.some(
        (other) => other.key !== row.key && other.statId === row.statId,
      )
        ? " (" + unit + ")"
        : "")
    );
  };
  const changes = (group: "stats" | "pieces") => {
    if (!pin || !curr) return [];
    if (group === "stats")
      return metricChanges(pin.stats, curr.stats).map((m) => {
        const rows = curr.stats.some((x) => x.key === m.key)
          ? curr.stats
          : pin.stats;
        return [
          m.key,
          statLabel(
            rows.find((row) => row.key === m.key)!,
            rows,
          ),
          m.before,
          m.after,
        ];
      });
    return [...new Set([...pin.pieces.keys(), ...curr.pieces.keys()])]
      .filter((key) => pin.pieces.get(key) !== curr.pieces.get(key))
      .map((key) => [
        key,
        key,
        pin.pieces.get(key) ?? "—",
        curr.pieces.get(key) ?? "—",
      ]);
  };
  return (
    <div className="nx-work">
      <aside className="nx-roster">
        <h3>
          Ninjas <small>{results.length}</small>
        </h3>
        <div>
          {results.map((item) => {
            const opt = o.ninjas.find((x) => x.id === item.ninja_id);
            return (
              <button
                key={item.ninja_id}
                aria-pressed={item.ninja_id === n.id}
                onClick={() => selectNinja(item.ninja_id)}
              >
                <Media
                  id={opt?.portrait_id}
                  name={opt?.name ?? item.ninja_id}
                />
                <span>
                  <b>{opt?.name ?? item.ninja_id}</b>
                  <small>
                    {item.found_families ?? item.families.value ?? "…"}{" "}
                    {es ? "familias" : "families"}
                  </small>
                </span>
              </button>
            );
          })}
        </div>
      </aside>
      <div className="nx-detail" ref={detail}>
        <header className="nx-identity">
          <Media id={n.portrait_id} name={n.name} />
          <div>
            <h2>{n.name}</h2>
            <span>
              {displayLabel(n.role)}{" "}
              {n.combat_type && " · " + displayLabel(n.combat_type)}
            </span>
          </div>
          {f && (
            <span className="nx-context">
              <Nature code={f.context.nature} label /> ·{" "}
              {displayLabel(f.context.awakening_stage)}
            </span>
          )}
        </header>
        <div className="nx-steps">
          <Step
            label={fname}
            index={BigInt(family)}
            total={familyCount}
            more={
              familyCount !== null && familyCount !== undefined
                ? BigInt(family + 1) < BigInt(familyCount)
                : !!families.result?.[family - fp + 1]
            }
            move={moves[0]}
          />
          {f ? (
            <ProfileCounter
              key={sid + ":" + f.id}
              session={sid}
              family={f.id}
              index={profile}
              page={profiles.pending ? undefined : profiles.result}
              next={
                !!p &&
                (!!profiles.result?.items[profile - pp + 1] ||
                  !!profiles.result?.has_more)
              }
              move={moves[1]}
            />
          ) : (
            <div className="nx-step" aria-busy="true">
              <b>{pname}</b>
              <span>…</span>
            </div>
          )}
          <Step
            label={vname}
            index={variant}
            total={
              p?.concrete_count ??
              (variants.pending ? null : variants.result?.count.value)
            }
            more={
              !!b &&
              (!!variants.result?.items[idx + 1] || !!variants.result?.has_more)
            }
            move={moves[2]}
          />
        </div>
        <details className="nx-jump">
          <summary>
            {es
              ? "Elegir familia o perfil por sus bonos"
              : "Choose a family or profile by its bonuses"}
          </summary>
          <label>
            {fname}
            <select
              value={family}
              onChange={(e) => moves[0](BigInt(+e.target.value - family))}
            >
              {!families.pending &&
                families.result?.map((row, i) => (
                  <option value={fp + i} key={row.id}>
                    {fp + i + 1}.{" "}
                    {displayLabel(
                      row.context.nature === "NONE"
                        ? "Unassigned"
                        : row.context.nature,
                    )}{" "}
                    · {displayLabel(row.context.awakening_stage)} ·{" "}
                    {engineText(row.equipment)} · {engineText(row.accessories)}
                  </option>
                ))}
            </select>
          </label>
          <label>
            {pname}
            <select
              value={profile}
              onChange={(e) => moves[1](BigInt(+e.target.value - profile))}
            >
              {p &&
                profiles.result?.items.map((row, i) => {
                  const desc = (
                    g: DomainProfile,
                    names: Record<string, string>,
                  ) =>
                    g.signature.sets
                      .map(
                        (set) =>
                          (names[set.set_id] ?? set.set_id) +
                          " " +
                          set.bonuses
                            .map(
                              (x) =>
                                (x.pair != null
                                  ? displayLabel(
                                      [
                                        "Force pair",
                                        "Chakra pair",
                                        "Agility pair",
                                        "Power pair",
                                      ][x.pair],
                                    )
                                  : x.threshold) +
                                " " +
                                x.stage,
                            )
                            .join("/"),
                      )
                      .join(" + ");
                  return (
                    <option value={pp + i} key={row.id}>
                      {pp + i + 1}. {desc(row.equipment, o.equipment_sets)} ·{" "}
                      {desc(row.accessories, o.accessory_sets)}
                    </option>
                  );
                })}
            </select>
          </label>
        </details>
        {err && (
          <p role="alert">
            {engineText(err.error)}{" "}
            <button onClick={err.retry}>{es ? "Reintentar" : "Retry"}</button>
          </p>
        )}
        {profiles.result?.issue && !profiles.pending && (
          <p>{engineText(profiles.result.issue)}</p>
        )}
        {!b && !err && (
          <p role="status">
            {[families, profiles, variants].some((x) => x.pending)
              ? es
                ? "Cargando combinación…"
                : "Loading combination…"
              : es
                ? "Sin variantes disponibles."
                : "No variants available."}
          </p>
        )}
        {p && b && pres && (
          <>
            <div className="nx-columns">
              <section className="nx-card nx-kit">
                <nav>
                  {[
                    es ? "Equipo" : "Equipment",
                    es ? "Accesorios" : "Accessories",
                  ].map((x, i) => (
                    <button
                      key={i}
                      aria-pressed={gear === i}
                      onClick={() => setGear(i)}
                    >
                      {x} <small>{i ? 8 : 6}</small>
                    </button>
                  ))}
                </nav>
                <p className="nx-composition">
                  {gear
                    ? domain(p.accessories, o.accessory_sets)
                    : domain(p.equipment, o.equipment_sets)}
                </p>
                <div className={gear ? "nx-ac" : "nx-eq"}>
                  <NinjaConcretePieces
                    presentation={pres}
                    number={String(variant + 1n)}
                  />
                </div>
                <details className="nx-bonuses">
                  <summary>
                    {es ? "Bonos activos del perfil" : "Active profile bonuses"}
                  </summary>
                  {(gear ? p.accessories : p.equipment).signature.sets.map(
                    (set) => (
                      <p key={set.set_id}>
                        <b>
                          {
                            (gear ? o.accessory_sets : o.equipment_sets)[
                              set.set_id
                            ]
                          }
                        </b>{" "}
                        ·{" "}
                        {set.bonuses
                          .map(
                            (x) =>
                              (x.pair != null
                                ? displayLabel(
                                    [
                                      "Force pair",
                                      "Chakra pair",
                                      "Agility pair",
                                      "Power pair",
                                    ][x.pair] ?? String(x.threshold),
                                  )
                                : x.threshold) +
                              " · " +
                              x.stage,
                          )
                          .join(" / ")}
                      </p>
                    ),
                  )}
                </details>
              </section>
              <section className="nx-card nx-stats">
                <nav>
                  {[
                    es ? "Criterios" : "Criteria",
                    es ? "Todas las stats" : "All stats",
                    es ? "Cambios" : "Changes",
                  ].map((name, i) => (
                    <button
                      key={i}
                      aria-pressed={view === i}
                      disabled={i === 2 && !pin}
                      onClick={() => setView(i)}
                    >
                      {name}
                    </button>
                  ))}
                </nav>
                <div className="nx-table-scroll">
                  {view === 0 && (
                    <table>
                      <thead>
                        <tr>
                          {[
                            es ? "Criterio" : "Criterion",
                            "Ninja",
                            es ? "Equipo" : "Gear",
                            es ? "Acc." : "Acc.",
                            "Total",
                          ].map((x) => (
                            <th key={x}>{x}</th>
                          ))}
                        </tr>
                      </thead>
                      <tbody>
                        {search.dimensions.map((dim, i) => {
                          const criterion = dim.criterion,
                            percent = dim.kind.operation
                              .toLowerCase()
                              .includes("percent");
                          return (
                            <tr key={i}>
                              <th>
                                {displayLabel(
                                  o.stats.find(
                                    (x) => x.stat_id === criterion.stat_id,
                                  )?.label ?? criterion.stat_id,
                                )}{" "}
                                <small>
                                  {SYMBOL[criterion.comparator]}{" "}
                                  {criterion.value}
                                  {percent ? "%" : ""}
                                </small>
                              </th>
                              {[
                                p.baseline,
                                p.equipment.contributions,
                                p.accessories.contributions,
                                p.total,
                              ].map((vec, j) => (
                                <td key={j}>
                                  {vec[i]?.present
                                    ? projectionText(vec[i]) +
                                      (percent ? "%" : "")
                                    : "—"}
                                </td>
                              ))}
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  )}
                  {view === 0 && !search.dimensions.length && (
                    <p>
                      {es
                        ? "Esta búsqueda admite cualquier build compatible."
                        : "This search accepts any compatible build."}
                    </p>
                  )}
                  {view > 0 && !curr && (
                    <p role="status">
                      {es
                        ? "Calculando las estadísticas…"
                        : "Evaluating stats…"}
                    </p>
                  )}
                  {view === 1 && curr && (
                    <div className="nx-breakdown">
                      {curr.stats.map((row) => (
                        <details key={row.key}>
                          <summary>
                            <span>{statLabel(row, curr.stats)}</span>
                            <b>{row.text}</b>
                          </summary>
                          {row.parts.length ? (
                            <ul>
                              {row.parts.map((part, i) => (
                                <li key={i}>
                                  <span>{part.source}</span>
                                  <b>{part.value}</b>
                                </li>
                              ))}
                            </ul>
                          ) : (
                            <p>{t("ebBreakdownMissing")}</p>
                          )}
                        </details>
                      ))}
                    </div>
                  )}
                  {view === 2 && pin && curr && (
                    <>
                      <small>{pin.label}</small>
                      {(["stats", "pieces"] as const).map((group) => (
                        <div key={group}>
                          <h4>
                            {group === "stats"
                              ? es
                                ? "Estadísticas"
                                : "Stats"
                              : es
                                ? "Piezas"
                                : "Pieces"}
                          </h4>
                          {changes(group).length ? (
                            <table>
                              <thead>
                                <tr>
                                  <th></th>
                                  <th>{es ? "Referencia" : "Reference"}</th>
                                  <th>{es ? "Actual" : "Current"}</th>
                                </tr>
                              </thead>
                              <tbody>
                                {changes(group).map(([key, k, a, b]) => (
                                  <tr key={key}>
                                    <th>{k}</th>
                                    <td>{a}</td>
                                    <td>{b}</td>
                                  </tr>
                                ))}
                              </tbody>
                            </table>
                          ) : (
                            <p>{es ? "Sin cambios" : "No changes"}</p>
                          )}
                        </div>
                      ))}
                    </>
                  )}
                </div>
              </section>
            </div>
            <footer>
              <button
                disabled={!curr || pin?.id === curr.id}
                onClick={() => {
                  if (curr && build && pres) {
                    setReference([curr.id, curr.label, build, pres]);
                    setView(2);
                  }
                }}
              >
                {es ? "Fijar como referencia" : "Pin as reference"}
              </button>
              {pin && (
                <button
                  title={pin.label}
                  onClick={() => {
                    setReference(undefined);
                    if (view === 2) setView(0);
                  }}
                >
                  {es ? "Quitar referencia" : "Clear reference"}
                </button>
              )}
              <CompareButton
                recipe={{ type: "NINJA_BUILD", build: b }}
                name={n.name + " · " + vname + " " + String(variant + 1n)}
                origin="GENERATOR"
              />
              <button onClick={() => open(b)}>
                {es ? "Abrir en Ninja Builder" : "Open in Ninja Builder"}
              </button>
            </footer>
          </>
        )}
      </div>
    </div>
  );
}
