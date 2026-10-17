import { CompareButton } from "./Comparison";
import {
  engineText,
  sourceLabel,
  contributionLabel,
} from "./i18n/engine-presentation";
import { displayLabel } from "./i18n/presentation";
import {
  useEffect,
  useRef,
  useState,
  type Dispatch,
  type MouseEvent,
  type SetStateAction,
} from "react";
import {
  equipmentGeneratorApi,
  errorMessage,
  savedEquipmentApi,
  type EquipmentLoadout,
  type GeneratedCombination,
  type GeneratedLoadout,
  type GeneratorOptions,
  type GeneratorPage,
  type GeneratorQuery,
  type MatchMode,
  type SemanticOptions,
  type SortKey,
  type StageProfile,
  type VariantsPage,
} from "./api";
import {
  CandidateSourceSelect,
  sourceReady,
  type ResolvedSource,
} from "./CandidateSourceSelect";
import { CollapsibleSection } from "./CollapsibleSection";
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
  SearchPoolContext,
  SearchSortContext,
  SearchSummary,
  busy,
  count,
  firstNumber,
  profilesText,
  upper,
  useSearchPool,
  useSearchSort,
  variantsText,
  type GeneratorSearch,
  type GeneratorSearchController,
} from "./generatorSearch";
import { t, tf, useUiTextState, resolveUiText, type UiText } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { LoadoutPreview } from "./PiecePreview";
import { PopoverProvider } from "./PopoverProvider";
import { ConfirmDialog, NameDialog } from "./SavedDialogs";
import { occupiedCount, sameSelections } from "./SavedLoadouts";
import {
  CriteriaEditor,
  SYMBOL,
  blankCriterion,
  chipText,
  statOf,
  validNumber,
  type DraftCriterion,
} from "./SemanticFilters";
import { useBuilderOptions } from "./useBuilderOptions";
import {
  SortOrder,
  SortValues,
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
  ui: GeneratorUi;
}
/**
 * Which combinations and stage profiles are open, and the page of concrete variants each profile
 * shows. It belongs to one search: a new search starts from an empty one (page 1 everywhere).
 */
export interface GeneratorUi {
  combinations: Record<string, { open: boolean; profile: number }>;
  profiles: Record<string, { open: boolean; page: number }>;
}
export const emptyGeneratorUi = (): GeneratorUi => ({
  combinations: {},
  profiles: {},
});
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
  const setUi = (change: (ui: GeneratorUi) => GeneratorUi) =>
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
        className="equipment-generator"
        aria-label={t("EquipmentGenerator")}
      >
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("egEyebrow")}</span>
            <h1>{t("EquipmentGenerator")}</h1>
            <p className="muted">{t("egIntro")}</p>
          </div>
        </header>
        <p className="notice">{t("egNotice")}</p>
        <CandidateSourceSelect
          domain="EQUIPMENT"
          noun={t("coNounEquipment")}
          value={session.source}
          onChange={(source) => update((s) => ({ ...s, source }))}
          onResolved={setResolved}
        />
        {options.error && (
          <div role="alert" className="error">
            {engineText(options.error)}{" "}
            <button onClick={options.retry}>{t("retry")}</button>
          </div>
        )}
        {!data && !options.error && <p role="status">{t("egLoading")}</p>}
        {data && (
          <>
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
            <CollapsibleSection
              label={t("egCriteria")}
              className="generator-criteria"
              summary={tf(
                session.criteria.length === 1
                  ? "egCriterionCount"
                  : "egCriteriaCount",
                { count: session.criteria.length },
              )}
            >
              <p className="muted">{t("egCriteriaHint")}</p>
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
                  const stat = data.stats.find((s) => s.stat_id === c.stat_id);
                  const kind =
                    stat?.kinds.find((k) => k.id === c.kind) ?? stat?.kinds[0];
                  if (!stat || !kind) return null;
                  const objective = { stat_id: c.stat_id, kind_id: kind.id };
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
              <CompositionFilter
                offered={data.compositions}
                selected={session.compositions}
                onChange={(compositions) =>
                  update((s) => ({ ...s, compositions }))
                }
              />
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
                  onClick={() =>
                    controller.start(
                      toQuery(session),
                      data.page_size,
                      freshUi,
                      session.source,
                      toSortKeys(session.sort),
                    )
                  }
                >
                  {t("egGenerate")}
                </button>
              </div>
            </CollapsibleSection>
            <SortOrder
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
            <Results
              options={data}
              search={session.search}
              controller={controller}
              builderDraft={builderDraft}
              onOpenInBuilder={onOpenInBuilder}
              ui={session.ui}
              setUi={setUi}
            />
          </>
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
} & UiProps) {
  if (!search) return null;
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
  ].join(search.query.match_mode === "ALL" ? " AND " : " OR ");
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
      <h2>{t("egResults")}</h2>
      <p className="muted">
        {tf("egShowingFor", { query: headline })}
        {compositions}
      </p>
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
      <SearchProgress search={search} controller={controller} />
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
      {pager}
      <SearchPoolContext.Provider value={search.pool?.frozen}>
        <SearchSortContext.Provider value={search.sort}>
          <ol className="generated-list" start={first}>
            {visible.map((combination, index) => (
              <CombinationCard
                key={combination.id}
                combination={combination}
                query={search.query}
                number={first + index}
                pageSize={VARIANTS_PAGE_SIZE}
                options={semantic}
                builderDraft={builderDraft}
                onOpenInBuilder={onOpenInBuilder}
                ordered={search.sort.length > 0}
                ui={ui}
                setUi={setUi}
              />
            ))}
          </ol>
        </SearchSortContext.Provider>
      </SearchPoolContext.Provider>
      {pager}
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

/**
 * One page of the concrete variants of a stage profile, asked to Rust for exactly that page (the
 * profile's key, the page number and the page size); nothing accumulates. While another page is
 * on its way the previous one stays on screen.
 */
function useVariantsPage(
  profile: StageProfile,
  query: GeneratorQuery,
  size: number,
  page: number,
  enabled: boolean,
) {
  const [state, setState] = useState<{
    data?: VariantsPage;
    status: "idle" | "loading" | "failed";
    error?: UiText;
  }>({ status: "idle" });
  const [attempt, setAttempt] = useState(0);
  // The pool the search froze and the order it was ranked by: variants never leave either.
  const pool = useSearchPool();
  const sort = useSearchSort();
  useEffect(() => {
    if (!enabled || !pool) return;
    let current = true;
    setState((s) => ({ ...s, status: "loading", error: undefined }));
    equipmentGeneratorApi
      .variants({ query, sort, pool, profile: profile.key, page, limit: size })
      .then((data) => {
        if (current) setState({ data, status: "idle" });
      })
      .catch((error) => {
        if (current)
          setState((s) => ({
            ...s,
            status: "failed",
            error: () => errorMessage(error),
          }));
      });
    return () => {
      current = false;
    };
  }, [profile.key, query, sort, pool, page, size, enabled, attempt]);
  return {
    ...state,
    error: state.error === undefined ? undefined : resolveUiText(state.error),
    retry: () => setAttempt((n) => n + 1),
  };
}

/** Presentation size only; Rust's VariantIndex and API defaults are unchanged. */
export const VARIANTS_PAGE_SIZE = 4;

/** What the view remembers about what is open, so that leaving it and coming back keeps it. */
interface UiProps {
  ui: GeneratorUi;
  setUi: (change: (ui: GeneratorUi) => GeneratorUi) => void;
}

/**
 * A structural combination: which sets and how many pieces each, with how many stage profiles and
 * concrete variants it holds. The stage profiles open on request.
 */
function CombinationCard({
  combination,
  query,
  number,
  pageSize,
  options,
  builderDraft,
  onOpenInBuilder,
  ordered,
  ui,
  setUi,
}: {
  combination: GeneratedCombination;
  query: GeneratorQuery;
  number: number;
  pageSize: number;
  options: SemanticOptions;
  builderDraft: EquipmentLoadout;
  onOpenInBuilder: (loadout: EquipmentLoadout) => void;
  /** The results were ranked by an order of the user's, not the default one. */
  ordered: boolean;
} & UiProps) {
  const state = ui.combinations[combination.id] ?? {
    open: false,
    profile: 1,
  };
  const change = (next: Partial<typeof state>) =>
    setUi((u) => ({
      ...u,
      combinations: {
        ...u.combinations,
        [combination.id]: { ...state, ...next },
      },
    }));
  const profiles = combination.profiles;
  const selected = profiles[state.profile - 1];
  const profileNav = (
    <div
      className="variants-pages inspector-nav"
      role="navigation"
      aria-label={t("agProfileNavigation")}
    >
      <button
        type="button"
        disabled={state.profile <= 1}
        onClick={() => change({ profile: state.profile - 1 })}
      >
        {t("agPreviousProfile")}
      </button>
      <span className="page-indicator" aria-live="polite">
        {tf(combination.complete ? "agProfileOf" : "agProfileOfMin", {
          position: count(state.profile),
          total: count(profiles.length),
        })}
      </span>
      <button
        type="button"
        disabled={state.profile >= profiles.length}
        onClick={() => change({ profile: state.profile + 1 })}
      >
        {t("agNextProfile")}
      </button>
    </div>
  );
  return (
    <li
      className="generated-card combination-card"
      aria-label={tf("egLoadoutTitle", { n: number })}
    >
      <header>
        <h3>
          {tf("egLoadoutTitle", { n: number })}{" "}
          <span className="tag composition">
            {combination.composition_label}
          </span>
        </h3>
        <p
          className={
            state.open ? "compact-structure muted" : "combination-sets"
          }
          data-testid={state.open ? "compact-structure" : undefined}
        >
          {combination.sets
            .map((s) => `${s.set_name} ×${s.pieces}`)
            .join(" · ")}
        </p>
        {!state.open && profiles[0] && (
          <div
            className="combination-criteria"
            role="group"
            aria-label={t("agFirstProfileCriteria")}
            data-testid="first-profile-criteria"
          >
            <h4>{t("agFirstProfileCriteria")}</h4>
            <ul className="generated-criteria">
              {profiles[0].representative.criteria.map((c, i) => (
                <li key={i} className={c.matched ? "matched" : "unmatched"}>
                  <span>
                    {displayLabel(c.stat_label)}
                    {(statOf(options, c.stat_id)?.kinds.length ?? 0) > 1 &&
                      c.kind_label && (
                        <small className="muted"> · {c.kind_label}</small>
                      )}
                  </span>
                  <strong>{c.calculated_text ?? t("egNoContribution")}</strong>
                  <span className="muted">
                    {SYMBOL[c.comparator]} {c.required_text}
                  </span>
                </li>
              ))}
            </ul>
            <SortValues values={profiles[0].representative.sort_values} />
          </div>
        )}
        <p
          className="muted combination-counts"
          data-testid="combination-counts"
        >
          {upper(profilesText(combination.profile_count, combination.complete))}
          {" · "}
          {variantsText(combination.variant_count, combination.complete)}
        </p>
      </header>
      <button
        type="button"
        aria-expanded={state.open}
        onClick={() => change({ open: !state.open })}
      >
        {state.open ? t("egHideProfiles") : t("egShowProfiles")}
      </button>
      {state.open && (
        <section className="stage-profiles" aria-label={t("egProfilesTitle")}>
          <p className="muted">{t("egProfilesHint")}</p>
          <p className="muted" data-testid="profiles-order">
            {t(ordered ? "soProfilesOrder" : "egProfilesOrder")}
          </p>
          {selected && (
            <>
              {profileNav}
              <ol className="profile-list" start={state.profile}>
                <ProfileRow
                  key={selected.id}
                  profile={selected}
                  number={state.profile}
                  query={query}
                  pageSize={pageSize}
                  options={options}
                  builderDraft={builderDraft}
                  onOpenInBuilder={onOpenInBuilder}
                  ui={ui}
                  setUi={setUi}
                />
              </ol>
              {profileNav}
            </>
          )}
        </section>
      )}
    </li>
  );
}

/**
 * One stage profile: what makes it different (the bonuses that are really active at their
 * effective stage and the totals of the criteria, both decided by Rust) and, on request, its
 * concrete variants, one page at a time in the order Rust lists them.
 */
function ProfileRow({
  profile,
  number,
  query,
  pageSize,
  options,
  builderDraft,
  onOpenInBuilder,
  ui,
  setUi,
}: {
  profile: StageProfile;
  number: number;
  query: GeneratorQuery;
  /** Concrete variants per page. */
  pageSize: number;
  options: SemanticOptions;
  builderDraft: EquipmentLoadout;
  onOpenInBuilder: (loadout: EquipmentLoadout) => void;
} & UiProps) {
  const representative = profile.representative;
  const summary = profile.variants;
  const single = summary.complete && summary.count === 1;
  const state = ui.profiles[profile.id] ?? { open: single, page: 1 };
  const change = (next: Partial<typeof state>) =>
    setUi((u) => ({
      ...u,
      profiles: { ...u.profiles, [profile.id]: { ...state, ...next } },
    }));
  const variants = useVariantsPage(
    profile,
    query,
    pageSize,
    state.page,
    state.open && !single,
  );
  const data = single
    ? {
        variants: [representative],
        total: 1,
        complete: true,
        page: 1,
        page_count: 1,
        from: 1,
        to: 1,
      }
    : variants.data;
  // A page that no longer exists (the total changed) falls back to the last one.
  useEffect(() => {
    if (
      data &&
      state.page > 1 &&
      data.variants.length === 0 &&
      data.page_count > 0 &&
      state.page > data.page_count
    )
      change({ page: data.page_count });
  });
  const [dialog, setDialog] = useState<{
    kind: "save" | "replace";
    variant: GeneratedLoadout;
    n: number;
  }>();
  const [busy, setBusy] = useState(false);
  const [dialogError, setDialogError] = useUiTextState();
  const [notice, setNotice] = useUiTextState();
  const restore = useRef<HTMLElement | null>(null);
  const close = () => {
    setDialog(undefined);
    setDialogError("");
  };
  const open = (variant: GeneratedLoadout) => {
    onOpenInBuilder(copyLoadout(variant.loadout));
    close();
  };
  async function save(name: string) {
    if (!dialog) return;
    setBusy(true);
    try {
      const saved = await savedEquipmentApi.create(
        name,
        dialog.variant.loadout,
      );
      setNotice(() => tf("egSavedNotice", { name: saved.name }));
      close();
    } catch (error) {
      setDialogError(() => errorMessage(error));
    } finally {
      setBusy(false);
    }
  }
  return (
    <li
      className="stage-profile"
      aria-label={tf("egProfileTitle", { n: number })}
    >
      <header>
        <h4>{tf("egProfileTitle", { n: number })}</h4>
        <span className="tag" data-testid="profile-variants">
          {variantsText(summary.count, summary.complete)}
        </span>
      </header>
      <div className="generated-details">
        <h5>{t("egProfileBonuses")}</h5>
        {representative.bonuses.length ? (
          <ul className="generated-bonuses">
            {representative.bonuses.map((b) => (
              <li key={`${b.set_id}/${b.threshold}`}>
                {tf("egBonusChip", {
                  set: b.set_name,
                  threshold: b.threshold,
                  stage: b.text.stage,
                })}
              </li>
            ))}
          </ul>
        ) : (
          <p className="muted">{t("egNoBonuses")}</p>
        )}
        <h5>{t("egTotals")}</h5>
        <ul className="generated-criteria">
          {representative.criteria.map((c, i) => (
            <li key={i} className={c.matched ? "matched" : "unmatched"}>
              <span>
                {displayLabel(c.stat_label)}
                {(statOf(options, c.stat_id)?.kinds.length ?? 0) > 1 &&
                  c.kind_label && (
                    <small className="muted"> · {c.kind_label}</small>
                  )}
              </span>
              <strong>{c.calculated_text ?? t("egNoContribution")}</strong>
              <span className="muted">
                {SYMBOL[c.comparator]} {c.required_text}
              </span>
              {c.contributions.length > 0 && (
                <details>
                  <summary>
                    {tf("egContributions", { count: c.contributions.length })}
                  </summary>
                  <ul>
                    {c.contributions.map((p, j) => (
                      <li key={j}>
                        {contributionLabel(p.label)}{" "}
                        <span className="tag">
                          {displayLabel(p.stage_label)}
                        </span>{" "}
                        {p.value}
                      </li>
                    ))}
                  </ul>
                </details>
              )}
            </li>
          ))}
        </ul>
        <SortValues values={representative.sort_values} />
        {summary.has_tradeoffs && <p className="muted">{t("egTradeoffs")}</p>}
      </div>
      <button
        type="button"
        aria-expanded={state.open}
        onClick={() => change({ open: !state.open })}
      >
        {state.open ? t("egHideVariants") : t("egShowVariants")}
      </button>
      {state.open && (
        <section
          className="generated-variants"
          aria-label={t("egVariantsTitle")}
          aria-busy={variants.status === "loading"}
        >
          <p className="muted">{t("egVariantsHint")}</p>
          <p className="muted">{t("egVariantsOrder")}</p>
          {variants.status === "loading" && !data && (
            <p role="status">{t("egVariantsLoading")}</p>
          )}
          {variants.error && (
            <div role="alert" className="error">
              {engineText(variants.error)}{" "}
              <button type="button" onClick={variants.retry}>
                {t("retry")}
              </button>
            </div>
          )}
          {data && data.total > 0 && data.variants.length > 0 && (
            <p className="variants-range" data-testid="variants-range">
              {tf(
                data.complete ? "egVariantsShowing" : "egVariantsShowingMin",
                {
                  from: count(data.from),
                  to: count(data.to),
                  total: count(data.total),
                },
              )}
            </p>
          )}
          {data && (
            <ol className="variant-list">
              {data.variants.map((variant, index) => (
                <VariantCard
                  key={variant.key}
                  variant={variant}
                  number={data.from + index}
                  onOpen={(e) => {
                    restore.current = e.currentTarget;
                    // A different loadout already in the builder is confirmed before it is replaced.
                    if (
                      occupiedCount(builderDraft) === 0 ||
                      sameSelections(builderDraft, variant.loadout)
                    )
                      open(variant);
                    else
                      setDialog({
                        kind: "replace",
                        variant,
                        n: data.from + index,
                      });
                  }}
                  onSave={(e) => {
                    restore.current = e.currentTarget;
                    setDialog({
                      kind: "save",
                      variant,
                      n: data.from + index,
                    });
                  }}
                />
              ))}
            </ol>
          )}
          {data && data.page_count > 1 && (
            <PageNav
              page={data.page}
              pages={data.page_count}
              exact={data.complete}
              onPage={(page) => change({ page })}
            />
          )}
          {notice && (
            <span role="status" className="generated-notice">
              {notice}
            </span>
          )}
        </section>
      )}
      {dialog?.kind === "save" && (
        <NameDialog
          title={t("svSaveTitle")}
          intro={tf("svSaveIntro", { count: 6 })}
          initial=""
          confirm={t("svSave")}
          busy={busy}
          error={dialogError}
          restore={restore}
          onCancel={close}
          onSubmit={save}
        />
      )}
      {dialog?.kind === "replace" && (
        <ConfirmDialog
          title={t("egReplaceTitle")}
          body={t("egReplaceBody")}
          confirm={t("egReplace")}
          busy={false}
          error=""
          restore={restore}
          onCancel={close}
          onConfirm={() => open(dialog.variant)}
        />
      )}
    </li>
  );
}

/** Previous / Next with the current page and the number of pages (never a button per page). */
export function PageNav({
  page,
  pages,
  exact,
  onPage,
}: {
  page: number;
  pages: number;
  exact: boolean;
  onPage: (page: number) => void;
}) {
  return (
    <div
      className="variants-pages"
      role="navigation"
      aria-label={t("egVariantPages")}
    >
      <button type="button" disabled={page <= 1} onClick={() => onPage(1)}>
        {t("egFirstPage")}
      </button>
      <button
        type="button"
        disabled={page <= 1}
        onClick={() => onPage(page - 1)}
      >
        {t("egPreviousPage")}
      </button>
      <span className="page-indicator" aria-current="page">
        {tf(exact ? "egPageOf" : "egPageOfAtLeast", {
          page: count(page),
          pages: count(pages),
        })}
      </span>
      <button
        type="button"
        disabled={page >= pages}
        onClick={() => onPage(page + 1)}
      >
        {t("egNextPage")}
      </button>
      <button
        type="button"
        disabled={!exact || page >= pages}
        onClick={() => onPage(pages)}
      >
        {t("egLastPage")}
      </button>
    </div>
  );
}

/**
 * One concrete variant: its six exact pieces, each with the Equipment Builder's contextual
 * preview for THIS loadout (hover or focus to look, click to pin), and the actions that hand it to
 * the Equipment Builder or to Saved Loadouts. The preview content is what Rust resolved for this
 * variant; nothing about thresholds, stages or activation is decided here.
 */
function VariantCard({
  variant,
  number,
  onOpen,
  onSave,
}: {
  variant: GeneratedLoadout;
  /** Position in the whole listing, from 1. */
  number: number;
  onOpen: (e: MouseEvent<HTMLButtonElement>) => void;
  onSave: (e: MouseEvent<HTMLButtonElement>) => void;
}) {
  return (
    <li className="variant" aria-label={tf("egVariantNumber", { n: number })}>
      <header>
        <h5>{tf("egVariantNumber", { n: number })}</h5>
        <div className="generated-actions">
          <CompareButton
            recipe={{ type: "EQUIPMENT_BUILD", loadout: variant.loadout }}
            name={tf("egVariantNumber", { n: number })}
            origin="GENERATOR"
          />
          <button
            type="button"
            aria-label={tf("egOpenVariant", { n: number })}
            onClick={onOpen}
          >
            {t("egOpen")}
          </button>
          <button
            type="button"
            aria-label={tf("egSaveVariant", { n: number })}
            onClick={onSave}
          >
            {t("egSaveAs")}
          </button>
        </div>
      </header>
      <ul className="generated-slots">
        {variant.slots.map((piece) => {
          const title = `${piece.set_name} ${piece.name}`;
          const image = (
            <Media id={piece.asset_id} name={title} className="piece-image" />
          );
          return (
            <li key={`${piece.set_id}|${piece.piece_id}`}>
              <DetailsPopover
                label={tf("egPieceLabel", { n: number, title })}
                className="preview-trigger"
                panelClassName="builder-preview"
                panelSize={{ width: 440, height: 480 }}
                content={
                  <LoadoutPreview
                    preview={variant.previews.find(
                      (p) => p.slot === piece.slot,
                    )}
                    current={{
                      piece_id: piece.piece_id,
                      stage: piece.stage,
                      title,
                    }}
                  />
                }
              >
                {image}
              </DetailsPopover>
              <span className="generated-slot-text">
                <b>{piece.name}</b>
                <small>
                  {piece.set_name} · <span className="tag">{piece.stage}</span>
                </small>
              </span>
            </li>
          );
        })}
      </ul>
    </li>
  );
}
