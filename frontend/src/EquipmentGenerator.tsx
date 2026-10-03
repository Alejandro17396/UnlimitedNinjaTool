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
  type GeneratorQuery,
  type MatchMode,
  type PageCounts,
  type SemanticOptions,
  type StageProfile,
  type VariantsPage,
} from "./api";
import { CollapsibleSection } from "./CollapsibleSection";
import { CompositionFilter, STANDARD_COMPOSITIONS } from "./CompositionFilter";
import { t, tf } from "./i18n";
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

/** What one search has found so far. The query is frozen when the search starts. */
export interface SearchState {
  query: GeneratorQuery;
  results: GeneratedCombination[];
  /** Received cursor pages, retained for Previous without another request. */
  pages: GeneratedCombination[][];
  /** Combinations, profiles and variants of every page received so far (Rust's counts added). */
  counts: PageCounts;
  /** Where to continue; `null` once the whole pool has been examined. */
  cursor: EquipmentLoadout | null;
  status: "running" | "idle" | "failed";
  /** The search reached the end of the pool: nothing else exists. */
  done: boolean;
  /** Rust ordered every combination of the query (false: its search limit was reached). */
  orderComplete: boolean;
  /** Aggregate states processed so far (every page adds its own). */
  states: number;
  emptySlots: string[];
  error?: string;
}
/** The generator's session draft: it survives navigation, not an application restart. */
export interface GeneratorSession {
  match_mode: MatchMode;
  criteria: DraftCriterion[];
  /**
   * Selected compositions as `2+2+2`. The standard ones (6, 4 + 2, 2 + 2 + 2) start selected; the
   * query always carries the concrete selection and an empty one cannot be searched.
   */
  compositions: string[];
  /** The first criterion row is offered once, when the options first arrive. */
  seeded: boolean;
  search?: SearchState;
  /** What is open and which page of variants each profile shows; kept while navigating. */
  ui: GeneratorUi;
}
/**
 * Which combinations and stage profiles are open, and the page of concrete variants each profile
 * shows. It belongs to one search: a new search starts from an empty one (page 1 everywhere).
 */
export interface GeneratorUi {
  combinationPage: number;
  combinations: Record<string, { open: boolean; profile: number }>;
  profiles: Record<string, { open: boolean; page: number }>;
}
export const emptyGeneratorUi = (): GeneratorUi => ({
  combinationPage: 1,
  combinations: {},
  profiles: {},
});
export const emptyGeneratorSession = (): GeneratorSession => ({
  match_mode: "ALL",
  criteria: [],
  compositions: [...STANDARD_COMPOSITIONS],
  seeded: false,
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
export const count = (n: number) => n.toLocaleString("en-US");

/**
 * Runs the search one page of combinations at a time, from the cursor Rust returned. Rust lists the
 * combinations in a fixed order, so a page is the next part of that order and loading more never
 * reorders what is already shown. Starting another search, stopping or leaving the view makes every
 * older answer irrelevant.
 */
function useSearch(
  options: GeneratorOptions | undefined,
  update: Dispatch<SetStateAction<GeneratorSession>>,
) {
  const token = useRef(0);
  const publish = (search: SearchState, combinationPage?: number) =>
    update((session) => ({
      ...session,
      search,
      ui: combinationPage ? { ...session.ui, combinationPage } : session.ui,
    }));
  const stop = () => {
    token.current++;
    update((session) =>
      session.search?.status === "running"
        ? { ...session, search: { ...session.search, status: "idle" } }
        : session,
    );
  };
  // Leaving the view stops the search but keeps what it found and where it would resume.
  useEffect(() => stop, []);
  async function run(previous: SearchState | undefined, query: GeneratorQuery) {
    const mine = ++token.current;
    let state: SearchState = previous
      ? { ...previous, status: "running", error: undefined }
      : {
          query,
          results: [],
          pages: [],
          counts: { combinations: 0, profiles: 0, variants: 0, complete: true },
          cursor: null,
          status: "running",
          done: false,
          orderComplete: true,
          states: 0,
          emptySlots: [],
        };
    publish(state);
    const size = options?.page_size ?? 20;
    try {
      const page = await equipmentGeneratorApi.generate({
        query: state.query,
        cursor: previous?.cursor ?? null,
        limit: size,
      });
      if (mine !== token.current) return;
      publish(
        {
          ...state,
          results: [...state.results, ...page.combinations],
          pages: [...state.pages, page.combinations],
          counts: {
            combinations: state.counts.combinations + page.counts.combinations,
            profiles: state.counts.profiles + page.counts.profiles,
            variants: state.counts.variants + page.counts.variants,
            complete: state.counts.complete && page.counts.complete,
          },
          cursor: page.next_cursor,
          status: "idle",
          done: !page.has_more,
          orderComplete: state.orderComplete && page.order_complete,
          states: state.states + page.stats.states_processed,
          emptySlots: page.stats.empty_slots,
        },
        state.pages.length + 1,
      );
    } catch (error) {
      if (mine === token.current)
        publish({ ...state, status: "failed", error: errorMessage(error) });
    }
  }
  return {
    start: (session: GeneratorSession) => {
      // Everything opened for the previous search, and its pages, belongs to it.
      update((s) => ({ ...s, ui: emptyGeneratorUi() }));
      return run(undefined, toQuery(session));
    },
    more: (search: SearchState) => run(search, search.query),
    stop,
  };
}

export function EquipmentGenerator({
  session,
  update,
  builderDraft,
  onOpenInBuilder,
}: {
  session: GeneratorSession;
  update: Dispatch<SetStateAction<GeneratorSession>>;
  /** The Equipment Builder's current draft, to avoid replacing it silently. */
  builderDraft: EquipmentLoadout;
  /** Receives a COPY of a loadout; the builder then owns it (no live link). */
  onOpenInBuilder: (loadout: EquipmentLoadout) => void;
}) {
  const options = useBuilderOptions(equipmentGeneratorApi.options);
  const data = options.data;
  const search = useSearch(data, update);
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

  const running = session.search?.status === "running";
  const valid =
    session.criteria.length > 0 &&
    session.criteria.every((c) => validNumber(c.value));
  const tooMany = !!data && session.criteria.length > data.max_criteria;
  const setUi = (change: (ui: GeneratorUi) => GeneratorUi) =>
    update((s) => ({ ...s, ui: change(s.ui) }));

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
        {options.error && (
          <div role="alert" className="error">
            {options.error}{" "}
            <button onClick={options.retry}>{t("retry")}</button>
          </div>
        )}
        {!data && !options.error && <p role="status">{t("egLoading")}</p>}
        {data && (
          <>
            <p className="muted" data-testid="pool-scope">
              {tf("egPool", {
                count: count(data.pool_size),
                space: count(data.search_space),
              })}
            </p>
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
                    running ||
                    session.compositions.length === 0
                  }
                  onClick={() => search.start(session)}
                >
                  {t("egGenerate")}
                </button>
                {running && (
                  <button type="button" onClick={search.stop}>
                    {t("egStop")}
                  </button>
                )}
              </div>
            </CollapsibleSection>
            <Results
              options={data}
              search={session.search}
              builderDraft={builderDraft}
              onOpenInBuilder={onOpenInBuilder}
              onMore={search.more}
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
  builderDraft,
  onOpenInBuilder,
  onMore,
  ui,
  setUi,
}: {
  options: GeneratorOptions;
  search?: SearchState;
  builderDraft: EquipmentLoadout;
  onOpenInBuilder: (loadout: EquipmentLoadout) => void;
  onMore: (search: SearchState) => void;
} & UiProps) {
  if (!search) return null;
  const semantic = semanticOptionsOf(options);
  const running = search.status === "running";
  const found = search.results.length;
  const page = ui.combinationPage;
  const visible = search.pages[page - 1] ?? [];
  const from = search.pages
    .slice(0, page - 1)
    .reduce((n, p) => n + p.length, 0);
  const pagination = found > 0 && (
    <div
      className="variants-pages"
      role="navigation"
      aria-label={t("agCombinationPages")}
    >
      <button
        type="button"
        disabled={running || page <= 1}
        onClick={() => setUi((u) => ({ ...u, combinationPage: page - 1 }))}
      >
        {t("egPreviousPage")}
      </button>
      <span className="page-indicator" aria-live="polite">
        {tf(
          search.done && search.orderComplete ? "egPageOf" : "egPageOfAtLeast",
          {
            page,
            pages: search.pages.length + (search.done ? 0 : 1),
          },
        )}
      </span>
      <button
        type="button"
        disabled={running || (page === search.pages.length && search.done)}
        onClick={() =>
          page < search.pages.length
            ? setUi((u) => ({ ...u, combinationPage: page + 1 }))
            : onMore(search)
        }
      >
        {t("egNextPage")}
      </button>
    </div>
  );
  const headline = [
    ...search.query.criteria.map((c) => chipText(semantic, c)),
  ].join(search.query.match_mode === "ALL" ? " AND " : " OR ");
  const compositions = search.query.compositions.length
    ? ` · ${search.query.compositions.map((c) => c.join(" + ")).join(", ")}`
    : "";
  return (
    <section
      className="generator-results"
      role="region"
      aria-label={t("egResults")}
      aria-busy={running}
    >
      <h2>{t("egResults")}</h2>
      <p className="muted">
        {tf("egShowingFor", { query: headline })}
        {compositions}
      </p>
      <p className="muted generator-levels">{t("egLevels")}</p>
      <p className="muted generator-order" data-testid="combinations-order">
        {t("egOrderCombinations")}
      </p>
      {found > 0 && (
        <p className="generator-counts" data-testid="result-counts">
          <strong>{combinationsText(search.counts)}</strong>
          {" · "}
          {profilesText(search.counts.profiles, search.counts.complete)}
          {" · "}
          {variantsText(search.counts.variants, search.counts.complete)}
          {!search.counts.complete && (
            <small className="muted"> {t("egCountsAtLeast")}</small>
          )}
        </p>
      )}
      <p role="status" className="generator-status">
        {running
          ? tf("egSearching", { states: count(search.states) })
          : search.status === "failed"
            ? ""
            : search.done
              ? found
                ? t("egFoundAll")
                : search.emptySlots.length
                  ? tf("egNoCandidates", {
                      slots: search.emptySlots.join(", "),
                    })
                  : t("egNoResults")
              : t("egFoundMore")}
      </p>
      {!search.orderComplete && (
        <p role="note" className="notice" data-testid="order-partial">
          {t("egOrderPartial")}
        </p>
      )}
      {search.error && (
        <div role="alert" className="error">
          {search.error}
        </div>
      )}
      {pagination}
      <ol className="generated-list" start={from + 1}>
        {visible.map((combination, index) => (
          <CombinationCard
            key={combination.id}
            combination={combination}
            query={search.query}
            number={from + index + 1}
            pageSize={VARIANTS_PAGE_SIZE}
            options={semantic}
            builderDraft={builderDraft}
            onOpenInBuilder={onOpenInBuilder}
            ui={ui}
            setUi={setUi}
          />
        ))}
      </ol>
      {pagination}
      {!running && !search.done && (search.status === "failed" || !found) && (
        <button type="button" onClick={() => onMore(search)}>
          {search.status === "failed" ? t("retry") : t("egContinue")}
        </button>
      )}
    </section>
  );
}

/** Counts as Rust reports them: exact, or "at least" when its search reached its limit. */
export const upper = (text: string) =>
  text.charAt(0).toUpperCase() + text.slice(1);
export const combinationsText = (counts: PageCounts) =>
  counts.combinations === 1
    ? t("egCombinationsOne")
    : tf("egCombinationsMany", { count: count(counts.combinations) });
export const profilesText = (n: number, exact: boolean) =>
  exact
    ? n === 1
      ? t("egProfilesOne")
      : tf("egProfilesMany", { count: count(n) })
    : tf("egProfilesAtLeast", { count: count(n) });
export const variantsText = (n: number, exact: boolean) =>
  exact
    ? n === 1
      ? t("egVariantsOne")
      : tf("egVariantsCount", { count: count(n) })
    : tf("egVariantsAtLeast", { count: count(n) });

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
    error?: string;
  }>({ status: "idle" });
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!enabled) return;
    let current = true;
    setState((s) => ({ ...s, status: "loading", error: undefined }));
    equipmentGeneratorApi
      .variants({ query, profile: profile.key, page, limit: size })
      .then((data) => {
        if (current) setState({ data, status: "idle" });
      })
      .catch((error) => {
        if (current)
          setState((s) => ({
            ...s,
            status: "failed",
            error: errorMessage(error),
          }));
      });
    return () => {
      current = false;
    };
  }, [profile.key, query, page, size, enabled, attempt]);
  return { ...state, retry: () => setAttempt((n) => n + 1) };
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
                    {c.stat_label}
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
            {t("egProfilesOrder")}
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
  const [dialogError, setDialogError] = useState("");
  const [notice, setNotice] = useState("");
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
      setNotice(tf("egSavedNotice", { name: saved.name }));
      close();
    } catch (error) {
      setDialogError(errorMessage(error));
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
                {c.stat_label}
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
                        {p.label} <span className="tag">{p.stage_label}</span>{" "}
                        {p.value}
                      </li>
                    ))}
                  </ul>
                </details>
              )}
            </li>
          ))}
        </ul>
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
              {variants.error}{" "}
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
