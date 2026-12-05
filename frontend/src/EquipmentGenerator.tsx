import { GeneratorFilters } from "./GeneratorFilters";
import {
  GeneratorBrowser,
  emptyBrowserState,
  type BrowserState,
  type BrowserControls,
} from "./GeneratorBrowser";
import { useLocale } from "./i18n";
import { engineText, sourceLabel } from "./i18n/engine-presentation";
import { displayLabel } from "./i18n/presentation";
import { useEffect, useState, type Dispatch, type SetStateAction } from "react";
import {
  equipmentGeneratorApi,
  type EquipmentLoadout,
  type GeneratedLoadout,
  type GeneratorOptions,
  type GeneratorPage,
  type GeneratorQuery,
  type MatchMode,
  type SemanticOptions,
  type SortKey,
} from "./api";
import {
  CandidateSourceSelect,
  sourceReady,
  type ResolvedSource,
} from "./CandidateSourceSelect";
import {
  ALL_SOURCE,
  maximumPoolOf,
  type CandidateSource,
  type ResolvedPool,
} from "./collectionsApi";
import { CompositionFilter, STANDARD_COMPOSITIONS } from "./CompositionFilter";
import {
  CombinationPager,
  SearchNotices,
  SearchProgress,
  SearchSummary,
  busy,
  count,
  firstNumber,
  type GeneratorSearch,
  type GeneratorSearchController,
} from "./generatorSearch";
import { t, tf } from "./i18n";
import { PopoverProvider } from "./PopoverProvider";
import { occupiedCount, sameSelections } from "./SavedLoadouts";
import {
  CriteriaEditor,
  blankCriterion,
  chipText,
  statOf,
  validNumber,
  type DraftCriterion,
} from "./SemanticFilters";
import { useBuilderOptions } from "./useBuilderOptions";
import {
  SortOrder,
  describeSort,
  sortTargets,
  toSortKeys,
  type DraftSort,
} from "./SortOrder";
import { StatMaximum } from "./StatMaximum";
import { statMaximumApi } from "./api";

/**
 * The Equipment Generator (M8): finds six-piece loadouts whose TOTAL satisfies the criteria and
 * presents them at three levels. A structural combination is only which sets take part and how
 * many pieces each gives; its stage profiles are the mechanically different results that stages
 * produce inside it (the bonuses really active at their effective stage and what the criteria add
 * up to); every profile stands for its concrete variants, the exact piece and stage per slot, all
 * of which are kept. Rust decides which results qualify, the grouping into the three levels, their
 * order, every total and count, the order of the concrete variants and where the search resumes;
 * this file only edits the criteria and the composition filter, asks for pages (of combinations,
 * and of ONE page of concrete variants at a time), follows the cursors and renders what Rust
 * answered, including the contextual preview of each piece of a variant, which is the Equipment
 * Builder's own component fed with Rust's resolution of that exact loadout.
 * It never groups, compares or classifies a contribution (the only arithmetic is adding the
 * counts of successive pages, which Rust reported). Nothing here is persisted: a loadout is kept
 * only by copying it to the Equipment Builder or to Saved Loadouts.
 */

/**
 * One search: its frozen query, the pages of Structural Combinations Rust expanded from its ranking
 * and which one is shown (see `generatorSearch.tsx`).
 */
export type SearchState = GeneratorSearch<GeneratorQuery, GeneratorPage>;
export type EquipmentSearchController = GeneratorSearchController<
  GeneratorQuery,
  GeneratorPage,
  GeneratorSession
>;
/** The generator's session draft: it survives navigation, not an application restart. */
export interface GeneratorSession {
  /** Last known options also present an existing search when its Collection is deleted. */
  options?: GeneratorOptions;
  match_mode: MatchMode;
  criteria: DraftCriterion[];
  /**
   * Selected compositions as `2+2+2`. The standard ones (6, 4 + 2, 2 + 2 + 2) start selected; the
   * query always carries the concrete selection and an empty one cannot be searched.
   */
  compositions: string[];
  /** Where the next search takes its candidates from: All (default) or a Collection. */
  source: CandidateSource;
  /** The first criterion row is offered once, when the options first arrive. */
  seeded: boolean;
  /** The order being composed (Order results); empty is the default order. */
  sort: DraftSort[];
  search?: SearchState;
  /** What is open and which page of variants each profile shows; kept while navigating. */
  ui: BrowserState;
}
/**
 * Which combinations and stage profiles are open, and the page of concrete variants each profile
 * shows. It belongs to one search: a new search starts from an empty one (page 1 everywhere).
 */
export const emptyGeneratorUi = emptyBrowserState;

export const emptyGeneratorSession = (): GeneratorSession => ({
  match_mode: "ALL",
  criteria: [],
  compositions: [...STANDARD_COMPOSITIONS],
  source: ALL_SOURCE,
  seeded: false,
  sort: [],
  ui: emptyGeneratorUi(),
});

const semanticOptionsOf = (options: GeneratorOptions): SemanticOptions => ({
  scopes: [],
  stages: [],
  stats: options.stats,
});
const partsOf = (key: string) => key.split("+").map(Number);
const toQuery = (session: GeneratorSession): GeneratorQuery => ({
  match_mode: session.match_mode,
  criteria: session.criteria.map((c) => ({
    stat_id: c.stat_id,
    kind: c.kind,
    comparator: c.comparator,
    value: Number(c.value),
  })),
  compositions: session.compositions.map(partsOf),
});
const copyLoadout = (loadout: EquipmentLoadout): EquipmentLoadout =>
  JSON.parse(JSON.stringify(loadout));
export function EquipmentGenerator({
  session,
  update,
  controller,
  builderDraft,
  onOpenInBuilder,
}: {
  session: GeneratorSession;
  update: Dispatch<SetStateAction<GeneratorSession>>;
  /** Starts searches and moves between pages; it lives in the application, above this view. */
  controller: EquipmentSearchController;
  /** The Equipment Builder's current draft, to avoid replacing it silently. */
  builderDraft: EquipmentLoadout;
  /** Receives a COPY of a loadout; the builder then owns it (no live link). */
  onOpenInBuilder: (loadout: EquipmentLoadout) => void;
}) {
  // The options describe the Candidate Source of the form: another source asks for them again.
  const options = useBuilderOptions(
    () => equipmentGeneratorApi.options(session.source),
    JSON.stringify(session.source),
  );
  const data = options.data ?? session.options;
  useEffect(() => {
    if (options.data) update((s) => ({ ...s, options: options.data }));
  }, [options.data, update]);
  const es = useLocale() === "es";
  const [editing, setEditing] = useState(!session.search);
  const [resolved, setResolved] = useState<ResolvedSource>();
  // Options that belong to the source on screen (not the previous one still being replaced).
  const current = !options.loading && !options.error;
  const sourceOk = current && sourceReady(resolved, session.source);
  // What a source cannot produce is never searched: compositions follow the pool's own number
  // of sets, so a smaller pool drops the ones it cannot form.
  useEffect(() => {
    if (!data || !current) return;
    const offered = data.compositions.map((c) => c.parts.join("+"));
    update((s) => {
      const kept = s.compositions.filter((key) => offered.includes(key));
      if (kept.length === s.compositions.length) return s;
      const standard = STANDARD_COMPOSITIONS.filter((key) =>
        offered.includes(key),
      );
      return {
        ...s,
        compositions: kept.length
          ? kept
          : standard.length
            ? standard
            : offered.slice(0, 1),
      };
    });
  }, [data, current, update]);
  useEffect(() => {
    if (data && !session.seeded)
      update((s) =>
        s.seeded
          ? s
          : {
              ...s,
              seeded: true,
              // Only compositions this pool can produce are ever sent.
              compositions: s.compositions.filter((key) =>
                data.compositions.some((c) => c.parts.join("+") === key),
              ),
              criteria: s.criteria.length
                ? s.criteria
                : data.stats.length
                  ? [blankCriterion(semanticOptionsOf(data))]
                  : [],
            },
      );
  }, [data, session.seeded, update]);

  const valid =
    session.criteria.length > 0 &&
    session.criteria.every((c) => validNumber(c.value));
  const tooMany = !!data && session.criteria.length > data.max_criteria;
  // Everything opened for the previous search belongs to it.
  const freshUi = (s: GeneratorSession): GeneratorSession => ({
    ...s,
    ui: emptyGeneratorUi(),
  });
  const setUi = (change: (ui: BrowserState) => BrowserState) =>
    update((s) => ({ ...s, ui: change(s.ui) }));
  // The same query over the same frozen pool, ranked in another order. It never reads the form:
  // the criteria edited since Generate are not applied by changing the order.
  const search = session.search;
  const resort = (keys: SortKey[]) => {
    if (!search?.pool) return;
    void controller.start(
      search.query,
      search.pageSize,
      freshUi,
      search.source,
      keys,
      search.pool.frozen,
    );
  };

  return (
    <PopoverProvider scope="equipment-generator">
      <section
        className="gen-workbench equipment-generator"
        aria-label={t("EquipmentGenerator")}
      >
        <header className="gx-heading">
          <div>
            <h1>{t("EquipmentGenerator")}</h1>
          </div>
        </header>
        {data && (
          <div className="gx-querybar">
            <div className="gx-query-summary">
              <div className="gx-chips">
                <strong>
                  {t(
                    session.match_mode === "ALL" ? "sfMatchAll" : "sfMatchAny",
                  )}
                </strong>
                {session.criteria.map((c) => (
                  <span key={c.key}>
                    {c.value !== ""
                      ? chipText(semanticOptionsOf(data), {
                          ...c,
                          value: Number(c.value),
                        })
                      : displayLabel(
                          statOf(semanticOptionsOf(data), c.stat_id)?.label ??
                            c.stat_id,
                        )}
                  </span>
                ))}
              </div>
              <small>
                {session.source.type === "ALL"
                  ? t("coWholeCatalogue")
                  : sourceLabel(data.source?.label ?? "")}{" "}
                · {session.compositions.join(" / ")}
                {session.sort.length > 0 && " · " + t("soTitle")}
              </small>
            </div>
            <button
              aria-expanded={editing}
              onClick={() => setEditing(!editing)}
            >
              {editing
                ? es
                  ? "Cerrar filtros"
                  : "Close filters"
                : es
                  ? "Editar filtros"
                  : "Edit filters"}
            </button>
            <div className="generator-actions">
              <button
                type="button"
                className="primary"
                disabled={
                  !valid ||
                  tooMany ||
                  session.compositions.length === 0 ||
                  !sourceOk
                }
                onClick={() => {
                  setEditing(false);
                  void controller.start(
                    toQuery(session),
                    data.page_size,
                    freshUi,
                    session.source,
                    toSortKeys(session.sort),
                  );
                }}
              >
                {t("egGenerate")}
              </button>
            </div>
          </div>
        )}
        <div className="gx-filterbody" hidden={!editing && !!data}>
          {options.error && (
            <div role="alert" className="error">
              {engineText(options.error)}{" "}
              <button onClick={options.retry}>{t("retry")}</button>
            </div>
          )}
          {!data && !options.error && <p role="status">{t("egLoading")}</p>}

          <GeneratorFilters
            accessory={false}
            count={session.criteria.length}
            sortCount={session.sort.length}
            criteria={
              data && (
                <>
                  <div className="drawer-fields">
                    <label htmlFor="generator-match">{t("sfMatchMode")}</label>
                    <select
                      id="generator-match"
                      value={session.match_mode}
                      onChange={(e) =>
                        update((s) => ({
                          ...s,
                          match_mode: e.target.value as MatchMode,
                        }))
                      }
                    >
                      <option value="ALL">{t("sfMatchAll")}</option>
                      <option value="ANY">{t("sfMatchAny")}</option>
                    </select>
                  </div>
                  <CriteriaEditor
                    options={semanticOptionsOf(data)}
                    criteria={session.criteria}
                    onChange={(criteria) => update((s) => ({ ...s, criteria }))}
                    maximumAction={(c) => {
                      const stat = data.stats.find(
                        (s) => s.stat_id === c.stat_id,
                      );
                      const kind =
                        stat?.kinds.find((k) => k.id === c.kind) ??
                        stat?.kinds[0];
                      if (!stat || !kind) return null;
                      const objective = {
                        stat_id: c.stat_id,
                        kind_id: kind.id,
                      };
                      const scope = {
                        compositions: session.compositions.map(partsOf),
                      };
                      return (
                        <StatMaximum
                          key={JSON.stringify([
                            objective,
                            scope,
                            data.pool_identity ?? data.pool_scope,
                            session.source,
                          ])}
                          objective={objective}
                          label={stat.label}
                          kindLabel={kind.label}
                          scopeLabel={`${data.source?.label ?? "All Equipment"} · ${session.compositions.every((s) => STANDARD_COMPOSITIONS.includes(s)) && session.compositions.length === 3 ? "Standard compositions" : `Selected compositions: ${session.compositions.join(" / ")}`}`}
                          disabled={!sourceOk || !scope.compositions.length}
                          calculate={() =>
                            // The pool of the form at this moment, resolved by Rust.
                            statMaximumApi.equipment(
                              objective,
                              scope,
                              maximumPoolOf(session.source),
                            )
                          }
                          builderDraft={builderDraft}
                          onOpenInBuilder={onOpenInBuilder}
                        />
                      );
                    }}
                  />
                  {!valid && session.criteria.length > 0 && (
                    <p className="muted" role="status">
                      {t("sfInvalid")}
                    </p>
                  )}
                  {tooMany && (
                    <p className="muted" role="status">
                      {tf("egTooMany", { max: data.max_criteria })}
                    </p>
                  )}

                  <details className="gx-filterhelp">
                    <summary>
                      {es
                        ? "Cómo se evalúan los criterios"
                        : "How criteria work"}
                    </summary>
                    <p>{t("egCriteriaHint")}</p>
                  </details>
                </>
              )
            }
            scope={
              <>
                <CandidateSourceSelect
                  domain="EQUIPMENT"
                  noun={t("coNounEquipment")}
                  value={session.source}
                  onChange={(source) => update((s) => ({ ...s, source }))}
                  onResolved={setResolved}
                />
                {data && (
                  <>
                    <CompositionFilter
                      offered={data.compositions}
                      selected={session.compositions}
                      onChange={(compositions) =>
                        update((s) => ({ ...s, compositions }))
                      }
                    />

                    {current && (
                      <p className="muted" data-testid="pool-scope">
                        {tf("egPool", {
                          source:
                            session.source.type === "ALL"
                              ? t("coWholeCatalogue")
                              : sourceLabel(data.source.label),
                          count: count(data.pool_size),
                          space: count(data.search_space),
                        })}
                      </p>
                    )}
                  </>
                )}
              </>
            }
            order={
              data && (
                <SortOrder
                  inline
                  stats={data.stats}
                  options={data.sort}
                  rows={session.sort}
                  onChange={(sort) => update((s) => ({ ...s, sort }))}
                  applied={search?.sort ?? []}
                  hasResults={!!search?.pool}
                  busy={!!search && busy(search)}
                  onApply={() => resort(toSortKeys(session.sort))}
                  onReset={() => {
                    update((s) => ({ ...s, sort: [] }));
                    if (search?.pool && search.sort.length) resort([]);
                  }}
                />
              )
            }
          />
        </div>
        {data && (
          <Results
            options={data}
            search={session.search}
            controller={controller}
            builderDraft={builderDraft}
            onOpenInBuilder={onOpenInBuilder}
            ui={session.ui}
            setUi={setUi}
          />
        )}
      </section>
    </PopoverProvider>
  );
}

function Results({
  options,
  search,
  controller,
  builderDraft,
  onOpenInBuilder,
  ui,
  setUi,
}: {
  options: GeneratorOptions;
  search?: SearchState;
  controller: EquipmentSearchController;
  builderDraft: EquipmentLoadout;
  onOpenInBuilder: (loadout: EquipmentLoadout) => void;
} & BrowserControls) {
  const es = useLocale() === "es";
  if (!search)
    return (
      <p className="gx-empty">
        {es
          ? "Elige los criterios y pulsa Generar combinaciones."
          : "Choose your criteria and generate combinations."}
      </p>
    );
  const semantic = semanticOptionsOf(options);
  const visible = search.pages[search.page]?.combinations ?? [];
  const first = firstNumber(search);
  const pager = (
    <CombinationPager
      search={search}
      onPage={(page) => controller.go(search, page)}
    />
  );
  const headline = [
    ...search.query.criteria.map((c) => chipText(semantic, c)),
  ].join(
    search.query.match_mode === "ALL"
      ? es
        ? " y "
        : " and "
      : es
        ? " o "
        : " or ",
  );
  const compositions = search.query.compositions.length
    ? ` · ${search.query.compositions.map((c) => c.join(" + ")).join(", ")}`
    : "";
  const emptySlots = search.stats?.empty_slots ?? [];
  return (
    <section
      className="generator-results"
      role="region"
      aria-label={t("egResults")}
      aria-busy={busy(search)}
    >
      <div className="gx-applied">
        <strong>
          {count(search.total)} {es ? "combinaciones" : "combinations"}
          {search.progress && search.progress.status !== "COMPLETE"
            ? " · " + (es ? "parcial" : "partial")
            : ""}
        </strong>
        <span>
          {tf("egShowingFor", { query: headline })}
          {compositions}
        </span>
      </div>
      <details className="gx-method">
        <summary>{es ? "Detalles de la búsqueda" : "Search details"}</summary>
        <FrozenPoolNote pool={search.pool} />
        <p className="muted generator-levels">{t("egLevels")}</p>
        <p className="muted generator-order" data-testid="combinations-order">
          {search.sort.length
            ? tf("soOrderCombinations", {
                order: describeSort(
                  search.sort,
                  sortTargets(options.stats, options.sort.groups),
                ),
              })
            : t("egOrderCombinations")}
        </p>
        <SearchSummary search={search} />
      </details>
      <SearchProgress search={search} controller={controller} />
      <details
        className="gx-notices"
        open={
          !!search.error ||
          search.progress?.status === "INCOMPLETE" ||
          search.progress?.status === "CANCELLED" ||
          !visible.length
        }
      >
        <summary>{es ? "Estado y avisos" : "Status and notices"}</summary>
        <SearchNotices
          search={search}
          emptyNotice={
            emptySlots.length
              ? tf("egNoCandidates", { slots: emptySlots.join(", ") })
              : null
          }
          onRetry={() =>
            search.pages[1] && !search.progress
              ? controller.go(search, search.requested)
              : controller.start(
                  search.query,
                  search.pageSize,
                  (s) => ({
                    ...s,
                    ui: emptyGeneratorUi(),
                  }),
                  search.source,
                  search.sort,
                  search.pool?.frozen ?? search.intendedPool,
                )
          }
        />
      </details>
      {search.pool && (
        <GeneratorBrowser
          key={search.generation + "-" + search.page}
          items={visible}
          first={first}
          pager={pager}
          ui={ui}
          setUi={setUi}
          load={(i, p, page, limit) =>
            equipmentGeneratorApi.variants({
              query: search.query,
              sort: search.sort,
              pool: search.pool!.frozen,
              profile: visible[i].profiles[p].key,
              page,
              limit,
            })
          }
          onUse={(v) =>
            onOpenInBuilder(copyLoadout((v as GeneratedLoadout).loadout))
          }
          needsConfirm={(v) =>
            occupiedCount(builderDraft) > 0 &&
            !sameSelections(builderDraft, (v as GeneratedLoadout).loadout)
          }
        />
      )}
    </section>
  );
}

/** Where the candidates of the search came from, as Rust froze them when it started. */
function FrozenPoolNote({ pool }: { pool?: ResolvedPool }) {
  if (!pool) return null;
  const info = pool.info;
  return (
    <p className="muted frozen-pool" data-testid="frozen-pool">
      {tf("coFrozenPool", { label: sourceLabel(info.label) })}
      {info.kind === "COLLECTION" &&
        ` · ${tf("coFrozenPoolUsable", {
          usable: info.members_usable,
          total: info.members_total,
        })}`}
      {info.kind === "COLLECTION" && ` · ${t("coFrozenNote")}`}
    </p>
  );
}
