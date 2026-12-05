import { NinjaPicker } from "./NinjaPicker";
import { NinjaExplorer, type ExplorerPosition } from "./NinjaExplorer";
import "./ninjaGenerator.css";
import { CompareButton } from "./Comparison";
import { engineText, sourceLabel } from "./i18n/engine-presentation";
import { uiText, uiFormat, displayLabel } from "./i18n/presentation";
import { useLocale } from "./i18n";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type Dispatch,
  type SetStateAction,
} from "react";
import {
  errorMessage,
  type NatureCode,
  type MatchMode,
  type ContributionSource,
  type Relevance,
  type NinjaBuildDraft,
  type NinjaBuild,
  type SortKey,
} from "./api";
import {
  ninjaGeneratorApi,
  ninjaMaximumApi,
  countText,
  projectionText,
  type NinjaGeneratorOptions,
  type NinjaSearch,
  type NinjaQuery,
  type BuildFamily,
  type ProfilePage,
  type ConcretePage,
  type DomainProfile,
  type NinjaMaximumScope,
  type NinjaRank,
} from "./ninjaGeneratorApi";
import {
  SortOrder,
  draftFromKeys,
  toSortKeys,
  type DraftSort,
} from "./SortOrder";
import { t, tf, resolveUiText, type UiText } from "./i18n";
import {
  CriteriaEditor,
  validNumber,
  SYMBOL,
  type DraftCriterion,
} from "./SemanticFilters";
import {
  CandidateSourceSelect,
  sourceReady,
  type ResolvedSource,
} from "./CandidateSourceSelect";
import { ALL_SOURCE, sameSource, type CandidateSource } from "./collectionsApi";
import { CompositionFilter, STANDARD_COMPOSITIONS } from "./CompositionFilter";
import { NinjaResults } from "./NinjaResults";
import { PopoverProvider } from "./PopoverProvider";
import { Media } from "./Media";
import { ConfirmDialog } from "./SavedDialogs";
import { NinjaConcretePieces } from "./NinjaConcretePieces";
import { OpponentContext } from "./OpponentContext";
import { NinjaMaximum } from "./NinjaMaximum";
import type { OpponentScope } from "./api";

type Level = "ninjas" | "families" | "profiles" | "concrete";
export interface NinjaGeneratorSession {
  detailedView?: boolean;
  explorerPosition?: ExplorerPosition;
  opponent?: OpponentScope | null;
  options?: NinjaGeneratorOptions;
  /** Where the Ninjas come from: All or a Collection. Role and Manual narrow it (intersection). */
  ninjaSource: CandidateSource;
  /** Empty: any role. */
  role: string;
  /** Off restricts nothing; on restricts to `manual` (nobody selected cannot be searched). */
  manualOn: boolean;
  manual: string[];
  equipmentSource: CandidateSource;
  accessorySource: CandidateSource;
  awakenings: string[];
  natures: NatureCode[];
  compositions: string[];
  scope: "ACTIVE_PAIRS" | "ALL_COMPLETE";
  source: ContributionSource;
  relevance: Relevance;
  mode: MatchMode;
  criteria: DraftCriterion[];
  /** The order being composed (Order Results). Nothing searches until it is applied. */
  sort: DraftSort[];
  applied?: NinjaQuery;
  result?: NinjaSearch;
  pending: boolean;
  searching?: boolean;
  error: UiText;
  level: Level;
  ninjaPage: number;
  ninja?: string;
  family?: BuildFamily;
  /** The position of `family` in the listing when the Families are ranked (counted from 1). */
  familyPosition?: number;
  profile?: number;
  familyOffset: number;
  families: BuildFamily[];
  profiles?: ProfilePage;
  concrete?: ConcretePage;
  inspected?: { rank: string; build: NinjaBuildDraft; result: NinjaBuild };
  concreteScrollTop?: number;
}
export const emptyNinjaGeneratorSession = (): NinjaGeneratorSession => ({
  ninjaSource: ALL_SOURCE,
  role: "",
  manualOn: false,
  manual: [],
  equipmentSource: ALL_SOURCE,
  accessorySource: ALL_SOURCE,
  awakenings: ["BASE"],
  natures: ["NONE"],
  compositions: [...STANDARD_COMPOSITIONS],
  scope: "ACTIVE_PAIRS",
  source: "TOTAL_ACCESSORY",
  relevance: "ANY_VALID",
  mode: "ALL",
  criteria: [],
  sort: [],
  pending: false,
  error: "",
  level: "ninjas",
  ninjaPage: 0,
  familyOffset: 0,
  families: [],
});
type Update = Dispatch<SetStateAction<NinjaGeneratorSession>>;
/** Mounted in App: navigation never disposes the session or loses an outstanding response. */
export function useNinjaGenerator(update: Update) {
  const serial = useRef(0);
  const searchSerial = useRef(0);
  const activeSearch = useRef<string | undefined>(undefined);
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      searchSerial.current++;
      if (activeSearch.current)
        void ninjaGeneratorApi.cancel(activeSearch.current).catch(() => {});
    };
  }, []);
  async function searchRun(job: () => Promise<NinjaSearch>) {
    const generation = ++searchSerial.current;
    let sessionId: string | undefined;
    serial.current++;
    update((s) => ({ ...s, pending: true, searching: true, error: "" }));
    try {
      let result = await job();
      if (generation !== searchSerial.current || !mounted.current) return;
      activeSearch.current = result.session_id;
      sessionId = result.session_id;
      update((s) => ({
        ...s,
        result,
        pending: false,
        searching: result.progress?.status === "RUNNING",
        error: "",
      }));
      while (
        result.progress?.status === "RUNNING" &&
        generation === searchSerial.current &&
        mounted.current
      ) {
        const next = await ninjaGeneratorApi.advance(result.session_id);
        if (generation !== searchSerial.current || !mounted.current) return;
        result = next;
        update((s) =>
          s.result?.session_id === result.session_id
            ? { ...s, result, searching: result.progress?.status === "RUNNING" }
            : s,
        );
        // Let navigation and cancellation handlers run between IPC batches.
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
      }
    } catch (e) {
      if (generation !== searchSerial.current || !mounted.current) return;
      let stopped: NinjaSearch | undefined;
      if (sessionId) {
        try {
          stopped = await ninjaGeneratorApi.cancel(sessionId);
        } catch {
          /* The session may have expired. */
        }
      }
      if (generation === searchSerial.current && mounted.current)
        update((s) => ({
          ...s,
          result:
            stopped ??
            (s.result?.progress
              ? {
                  ...s.result,
                  progress: { ...s.result.progress, status: "INCOMPLETE" },
                  reason: errorMessage(e),
                }
              : s.result),
          pending: false,
          searching: false,
          error: () => errorMessage(e),
        }));
    }
  }
  async function run<T>(
    job: () => Promise<T>,
    apply: (s: NinjaGeneratorSession, r: T) => NinjaGeneratorSession,
  ) {
    const id = ++serial.current;
    update((s) => ({ ...s, pending: true, error: "" }));
    try {
      const r = await job();
      if (id === serial.current)
        update((s) => ({ ...apply(s, r), pending: false, error: "" }));
    } catch (e) {
      if (id === serial.current)
        update((s) => ({ ...s, pending: false, error: () => errorMessage(e) }));
    }
  }
  return {
    options: () =>
      run(ninjaGeneratorApi.options, (s, options) => ({ ...s, options })),
    start: (query: NinjaQuery, sort: SortKey[] = []) => {
      update((s) => ({
        ...s,
        applied: query,
        result: undefined,
        explorerPosition: undefined,
        level: "ninjas",
        ninjaPage: 0,
        ninja: undefined,
        family: undefined,
        familyPosition: undefined,
        profile: undefined,
        families: [],
        profiles: undefined,
        concrete: undefined,
        inspected: undefined,
        concreteScrollTop: undefined,
      }));
      return searchRun(
        // Without keys the request is exactly the one a search always had.
        () =>
          sort.length
            ? ninjaGeneratorApi.start(query, sort)
            : ninjaGeneratorApi.start(query),
      );
    },
    /**
     * The results of the current search in another order. Rust searches again over the query and the
     * pools the search froze, so nothing the form says now is used; the listing starts again from
     * the first page of Ninja Results.
     */
    applyOrder: (id: string, sort: SortKey[]) => {
      update((s) => ({
        ...s,
        result: undefined,
        explorerPosition: undefined,
        level: "ninjas",
        ninjaPage: 0,
        ninja: undefined,
        family: undefined,
        familyPosition: undefined,
        profile: undefined,
        families: [],
        profiles: undefined,
        concrete: undefined,
        inspected: undefined,
        concreteScrollTop: undefined,
      }));
      return searchRun(() => ninjaGeneratorApi.applyOrder(id, sort));
    },
    cancel: async (id: string) => {
      const generation = ++searchSerial.current;
      try {
        const result = await ninjaGeneratorApi.cancel(id);
        if (generation === searchSerial.current && mounted.current)
          update((s) =>
            s.result?.session_id === id
              ? { ...s, result, searching: false }
              : s,
          );
      } catch (e) {
        if (generation === searchSerial.current && mounted.current)
          update((s) => ({
            ...s,
            result:
              s.result?.session_id === id && s.result.progress
                ? {
                    ...s.result,
                    progress: { ...s.result.progress, status: "INCOMPLETE" },
                    reason: errorMessage(e),
                  }
                : s.result,
            pending: false,
            searching: false,
            error: () => errorMessage(e),
          }));
      }
    },
    resume: (id: string) =>
      searchRun(() => ninjaGeneratorApi.advance(id, true)),
    families: (id: string, ninja: string, offset: number) => {
      update((s) => ({
        ...s,
        level: "families",
        ninja,
        familyOffset: offset,
        family: s.ninja === ninja ? s.family : undefined,
        profile: s.ninja === ninja ? s.profile : undefined,
        families: [],
        profiles: s.ninja === ninja ? s.profiles : undefined,
        concrete: s.ninja === ninja ? s.concrete : undefined,
        inspected: undefined,
      }));
      return run(
        () => ninjaGeneratorApi.families(id, ninja, offset),
        (s, families) => ({ ...s, families }),
      );
    },
    profiles: (
      id: string,
      family: BuildFamily,
      offset: number,
      position?: number,
    ) => {
      update((s) => ({
        ...s,
        level: "profiles",
        family,
        familyPosition: position ?? s.familyPosition,
        profile: s.family?.id === family.id ? s.profile : undefined,
        profiles: undefined,
        concrete: s.family?.id === family.id ? s.concrete : undefined,
        inspected: undefined,
      }));
      return run(
        () => ninjaGeneratorApi.profiles(id, family.id, offset),
        (s, profiles) => ({
          ...s,
          profiles,
          family: s.family
            ? { ...s.family, combined_profiles: profiles.count }
            : undefined,
          families: s.families.map((f) =>
            f.id === family.id
              ? { ...f, combined_profiles: profiles.count }
              : f,
          ),
        }),
      );
    },
    concrete: (id: string, family: number, profile: number, offset: string) => {
      update((s) => ({
        ...s,
        level: "concrete",
        profile,
        concrete: undefined,
        inspected: undefined,
      }));
      return run(
        () => ninjaGeneratorApi.concrete(id, family, profile, offset),
        (s, concrete) => ({ ...s, concrete }),
      );
    },
    inspect: (
      id: string,
      family: number,
      profile: number,
      offset: string,
      build: NinjaBuildDraft,
    ) =>
      run(
        () => ninjaGeneratorApi.inspect(id, family, profile, offset),
        (s, result) => ({ ...s, inspected: { rank: offset, build, result } }),
      ),
    navigate: (level: Level) => {
      serial.current++;
      update((s) => ({
        ...s,
        level,
        pending: false,
        error: "",
        inspected: undefined,
      }));
    },
  };
}
type Controller = ReturnType<typeof useNinjaGenerator>;
function Choices({
  title,
  offered,
  selected,
  onChange,
}: {
  title: string;
  offered: string[];
  selected: string[];
  onChange: (s: string[]) => void;
}) {
  return (
    <fieldset className="ng-context-choice">
      <legend>{title}</legend>
      <div className="ng-choice-actions">
        <button type="button" onClick={() => onChange([...offered])}>
          {uiText("Select all")}
        </button>
        <button type="button" onClick={() => onChange([])}>
          {uiText("Clear all")}
        </button>
      </div>
      <div className="ng-choices">
        {offered.map((value) => (
          <label key={value}>
            <input
              type="checkbox"
              checked={selected.includes(value)}
              onChange={() =>
                onChange(
                  selected.includes(value)
                    ? selected.filter((s) => s !== value)
                    : [...selected, value],
                )
              }
            />
            {displayLabel(value)}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
function Structure({
  profile,
  names,
}: {
  profile: DomainProfile;
  names: Record<string, string>;
}) {
  return (
    <ul>
      {profile.signature.sets.map((s) => (
        <li key={s.set_id}>
          {names[s.set_id] ?? s.set_id} ×{s.pieces}
          {s.slots !== null
            ? ` · ${[
                "Headband",
                "Necklace",
                "Pendant",
                "Amulet",
                "Bangle",
                "Bracelet",
                "Gloves",
                "Ring",
              ]
                .filter((_, i) => (s.slots! & (1 << i)) !== 0)
                .map((slot) => displayLabel(slot))
                .join(", ")}`
            : ""}
          <span className="muted">
            {s.bonuses.length
              ? ` · ${s.bonuses.map((b) => `${displayLabel(b.pair === null ? `${b.threshold}-piece` : ["Force pair", "Chakra pair", "Agility pair", "Power pair"][b.pair])} ${displayLabel(b.stage)}`).join(", ")}`
              : uiText(" · no active bonuses")}
          </span>
        </li>
      ))}
    </ul>
  );
}
/** `Defense Lowest ↓ · CC Resistance ↓`: what the applied order reads, in priority order. */
function orderText(labels: string[], keys: SortKey[]) {
  return keys
    .map(
      (k, i) =>
        `${displayLabel(labels[i] ?? "")} ${k.direction === "DESC" ? "↓" : "↑"}`,
    )
    .join(" · ");
}
/**
 * The value an identity or a Family is ordered by (Order Results), so the ranking can be checked.
 * `Exact` only when the ranking is certified; otherwise there is no ranking, never a bound.
 */
function RankLine({ rank, position }: { rank?: NinjaRank; position?: number }) {
  if (!rank) return null;
  if (!rank.exact)
    return (
      <p className="ng-rank muted" data-testid="ng-rank">
        {uiText(
          "No exact ranking (not certified) · listed after the ranked ones",
        )}
      </p>
    );
  return (
    <p className="ng-rank" data-testid="ng-rank">
      {position !== undefined && <strong>#{position} · </strong>}
      {rank.values
        .map(
          (v) =>
            `${displayLabel(v.label)}: ${v.text ?? uiText("no contribution")}`,
        )
        .join(" · ")}{" "}
      <span className="muted">{uiText("· Exact")}</span>
    </p>
  );
}
export function NinjaGenerator({
  session: s,
  update,
  controller: c,
  onOpenInBuilder,
  hasBuilderDraft,
}: {
  session: NinjaGeneratorSession;
  update: Update;
  controller: Controller;
  onOpenInBuilder: (b: NinjaBuildDraft) => void;
  hasBuilderDraft: boolean;
}) {
  const [replace, setReplace] = useState<NinjaBuildDraft>();
  const restore = useRef<HTMLButtonElement>(null);
  const pane = useRef<HTMLElement>(null);
  const wasInspecting = useRef(Boolean(s.inspected));
  useLayoutEffect(() => {
    if (
      wasInspecting.current &&
      !s.inspected &&
      s.level === "concrete" &&
      pane.current
    )
      pane.current.scrollTop = s.concreteScrollTop ?? 0;
    wasInspecting.current = Boolean(s.inspected);
  }, [s.inspected, s.level, s.concreteScrollTop]);
  useEffect(() => {
    if (!s.options && !s.pending && !s.error) void c.options();
  }, [s.options, s.pending, s.error]);
  const patch = (change: Partial<NinjaGeneratorSession>) =>
    update((current) => ({ ...current, ...change }));
  // What each side's source resolves to today (read by Rust; `All` needs no reading).
  const [ninjaResolved, setNinjaResolved] = useState<ResolvedSource>();
  const [equipmentResolved, setEquipmentResolved] = useState<ResolvedSource>();
  const [accessoryResolved, setAccessoryResolved] = useState<ResolvedSource>();
  const o = s.options;
  useEffect(() => {
    if (!o) return;
    const info =
      s.equipmentSource.type === "COLLECTION"
        ? equipmentResolved?.info
        : undefined;
    // Only while the description belongs to the source on screen.
    if (
      !info ||
      !equipmentResolved ||
      !sameSource(equipmentResolved.source, s.equipmentSource)
    )
      return;
    const offered = (
      info.compositions.length ? info.compositions : o.compositions
    ).map((parts) => parts.join("+"));
    update((current) => {
      const kept = current.compositions.filter((key) => offered.includes(key));
      if (kept.length === current.compositions.length) return current;
      const standard = STANDARD_COMPOSITIONS.filter((key) =>
        offered.includes(key),
      );
      return {
        ...current,
        compositions: kept.length
          ? kept
          : standard.length
            ? standard
            : offered.slice(0, 1),
      };
    });
  }, [o, s.equipmentSource, equipmentResolved, update]);
  const es = useLocale() === "es";
  const [picker, setPicker] = useState(false);
  const [showSummary, setShowSummary] = useState(!s.result);
  const [editing, setEditing] = useState(!s.result);
  const [tab, setTab] = useState(0);
  if (!o)
    return (
      <section className="ninja-generator">
        <h2>{uiText("Ninja Generator")}</h2>
        {s.error ? (
          <p role="alert">
            {engineText(resolveUiText(s.error))}
            <button onClick={() => void c.options()}>{uiText("Retry")}</button>
          </p>
        ) : (
          <p role="status">{uiText("Loading catalogue…")}</p>
        )}
      </section>
    );
  const options = { stats: o.stats, scopes: [], stages: [] };
  // Candidates are Source ∩ Role ∩ Manual. "Select all" and the manual list only offer the
  // Ninjas the source and the role allow; the application enforces the same intersection.
  const ninjaOk = sourceReady(ninjaResolved, s.ninjaSource);
  const sourceIds =
    s.ninjaSource.type === "ALL"
      ? o.ninjas.map((n) => n.id)
      : (ninjaResolved?.info?.entities ?? []);
  const allowed = ninjaOk
    ? o.ninjas.filter(
        (n) => sourceIds.includes(n.id) && (!s.role || n.role === s.role),
      )
    : [];
  const candidates = allowed.filter(
    (n) => !s.manualOn || s.manual.includes(n.id),
  );
  const equipmentOk = sourceReady(equipmentResolved, s.equipmentSource);
  const accessoryOk = sourceReady(accessoryResolved, s.accessorySource);
  const equipmentInfo =
    s.equipmentSource.type === "COLLECTION" && equipmentOk
      ? equipmentResolved?.info
      : undefined;
  const accessoryInfo =
    s.accessorySource.type === "COLLECTION" && accessoryOk
      ? accessoryResolved?.info
      : undefined;
  // The compositions a Collection of sets can form follow its own number of sets.
  const offeredCompositions = equipmentInfo?.compositions.length
    ? equipmentInfo.compositions
    : o.compositions;
  const stages = [...new Set(o.ninjas.flatMap((n) => n.awakenings))].sort(
    (a, b) =>
      a === b
        ? 0
        : a === "BASE"
          ? -1
          : b === "BASE"
            ? 1
            : a.localeCompare(b, undefined, { numeric: true }),
  );
  const valid =
    s.compositions.length > 0 &&
    s.awakenings.length > 0 &&
    s.natures.length > 0 &&
    candidates.length > 0 &&
    ninjaOk &&
    equipmentOk &&
    accessoryOk &&
    s.criteria.every((row) => validNumber(row.value)) &&
    (s.relevance !== "EVERY_SET_CONTRIBUTES" || s.criteria.length > 0);
  const makeQuery = () => {
    const query: NinjaQuery = {
      ...(s.opponent ? { opponent: s.opponent } : {}),
      ninjas: {
        source: s.ninjaSource,
        roles: s.role ? [s.role] : [],
        manual: s.manualOn
          ? s.manual.filter((id) => allowed.some((n) => n.id === id))
          : null,
        awakenings: s.awakenings,
        natures: s.natures,
      },
      equipment_candidates: s.equipmentSource,
      accessory_candidates: s.accessorySource,
      compositions: s.compositions.map((k) => k.split("+").map(Number)),
      accessory_scope: s.scope,
      accessory_source: s.source,
      accessory_relevance: s.relevance,
      match_mode: s.mode,
      criteria: s.criteria.map(({ stat_id, kind, comparator, value }) => ({
        stat_id,
        kind,
        comparator,
        value: Number(value),
      })),
    };
    return query;
  };
  const generate = () => void c.start(makeQuery(), toSortKeys(s.sort));
  // The universe of Find maximum: the query's candidates and scopes, never its requirements.
  const maximumScope = (): NinjaMaximumScope => {
    const { match_mode: _mode, criteria: _criteria, ...universe } = makeQuery();
    void _mode;
    void _criteria;
    return {
      ...universe,
      // Only the DIRECTION of the criteria is read (and only by Every set contributes).
      relevance_criteria:
        s.relevance === "EVERY_SET_CONTRIBUTES"
          ? s.criteria.map(({ stat_id, kind, comparator }) => ({
              stat_id,
              kind,
              comparator,
            }))
          : [],
    };
  };
  const changed =
    s.applied &&
    (!valid || JSON.stringify(makeQuery()) !== JSON.stringify(s.applied));
  const id = s.result?.session_id;
  const selected = o.ninjas.find((n) => n.id === s.ninja);
  const result = s.result?.ninjas.find((n) => n.ninja_id === s.ninja);
  // A certified successful context can establish a valid family even when another
  // context leaves the identity's total count uncertified. Unknown is never zero.
  const ninjasWithCertifiedContexts = new Set(
    s.result?.preflight
      .filter((p) => p.status === "EXACT" || p.status === "UNIVERSAL")
      .map((p) => p.context.character_id),
  );
  const validNinjas =
    s.result?.ninjas.filter((n) =>
      n.found_families !== undefined
        ? BigInt(n.found_families) > 0n
        : n.families.value !== null
          ? BigInt(n.families.value) > 0n
          : ninjasWithCertifiedContexts.has(n.ninja_id),
    ) ?? [];
  const ninjaPageCount = Math.ceil(validNinjas.length / 10);
  const pageNinjas = validNinjas.slice(
    s.ninjaPage * 10,
    (s.ninjaPage + 1) * 10,
  );
  // Order Results: the order the results on screen really have (empty: the default one).
  const order = s.result?.order;
  const orderPending =
    !!order?.requested &&
    (s.result?.progress?.status === "RUNNING" ||
      s.result?.progress?.status === "CANCELLED");
  // Rust echoes the keys in its own field order; the panel compares them with the draft as the
  // frontend writes them, so they are normalized through the draft rows.
  const orderApplied = toSortKeys(draftFromKeys(order?.applied_sort ?? []));
  const ranked = orderApplied.length > 0;
  const requirements =
    s.applied?.criteria
      .map(
        (d) =>
          `${displayLabel(o.stats.find((stat) => stat.stat_id === d.stat_id)?.label ?? d.stat_id)} ${SYMBOL[d.comparator]} ${d.value}`,
      )
      .join(
        uiText(s.applied.match_mode === "ALL" ? " · AND · " : " · OR · "),
      ) || uiText("No requirements — complete compatible builds");
  const open = (b: NinjaBuildDraft) => {
    if (hasBuilderDraft) setReplace(b);
    else onOpenInBuilder(b);
  };
  // A Maximum needs a candidate universe, not valid thresholds: the requirement values are free.
  const maximumReady =
    s.compositions.length > 0 &&
    s.awakenings.length > 0 &&
    s.natures.length > 0 &&
    candidates.length > 0 &&
    ninjaOk &&
    equipmentOk &&
    accessoryOk;
  const tabs = es
    ? ["Criterios", "Ninjas", "Equipo", "Accesorios", "Orden"]
    : ["Criteria", "Ninjas", "Equipment", "Accessories", "Order"];
  const pool = (src: CandidateSource, resolved?: ResolvedSource) =>
    src.type === "ALL"
      ? es
        ? "Catálogo completo"
        : "Full catalogue"
      : (resolved?.info?.collection_name ?? "…");
  const requirementsEditor = (
    <CriteriaEditor
      options={options}
      criteria={s.criteria}
      onChange={(criteria) => patch({ criteria })}
      maximumAction={(row) => {
        const stat = o.stats.find((x) => x.stat_id === row.stat_id);
        const kind =
          stat?.kinds.find((k) => k.id === row.kind) ?? stat?.kinds[0];
        if (!stat || !kind) return null;
        const scope = maximumScope();
        return (
          <NinjaMaximum
            // Anything the answer depends on remounts it: no stale or in-flight answer survives.
            key={JSON.stringify([stat.stat_id, kind.id, scope])}
            label={stat.label}
            kindLabel={kind.label}
            disabled={!maximumReady}
            ninjaName={(id) => o.ninjas.find((n) => n.id === id)?.name ?? id}
            calculate={() =>
              ninjaMaximumApi.find({
                objective: { stat_id: stat.stat_id, kind_id: kind.id },
                scope,
              })
            }
            onOpenInBuilder={open}
          />
        );
      }}
    />
  );
  const orderEditor = (
    <SortOrder
      inline={!s.detailedView}
      stats={o.stats}
      options={o.sort ?? { max_keys: 4, groups: [] }}
      rows={s.sort}
      onChange={(sort) => patch({ sort })}
      applied={orderApplied}
      hasResults={!!s.result}
      busy={s.pending || !!s.searching}
      onApply={() => void c.applyOrder(id!, toSortKeys(s.sort))}
      onReset={() => {
        patch({ sort: [] });
        if (s.result && ranked) void c.applyOrder(id!, []);
      }}
      note={t("soNinjaNote")}
    />
  );
  const compositionControl = (
    <CompositionFilter
      offered={offeredCompositions.map((parts) => ({
        parts,
        label: parts.join("+"),
      }))}
      selected={s.compositions}
      onChange={(compositions) => patch({ compositions })}
    />
  );
  const opponentContext = (
    <OpponentContext
      value={s.opponent}
      onChange={(opponent) => patch({ opponent })}
    />
  );
  const natureControls = (
    <div className="ng-contexts">
      <Choices
        title={uiText("Awakening")}
        offered={stages}
        selected={s.awakenings}
        onChange={(awakenings) => patch({ awakenings })}
      />
      <Choices
        title={uiText("Nature")}
        offered={o.natures}
        selected={s.natures}
        onChange={(natures) => patch({ natures: natures as NatureCode[] })}
      />
    </div>
  );
  const confirmation = replace && (
    <ConfirmDialog
      title={uiText("Replace Ninja Builder draft?")}
      body={uiText(
        "This copies this exact complete build into the temporary Ninja Builder draft. Saved Ninjas are unaffected.",
      )}
      confirm={uiText("Open in Ninja Builder")}
      busy={false}
      error=""
      restore={restore}
      onCancel={() => setReplace(undefined)}
      onConfirm={() => {
        onOpenInBuilder(replace);
        setReplace(undefined);
      }}
    />
  );
  const progressPanel = s.result?.progress && (
    <section className="ng-search-progress" aria-label={t("ngProgressLabel")}>
      <p role="status">
        <strong>
          {t(
            s.result.progress.status === "RUNNING"
              ? "ngRunning"
              : s.result.progress.status === "CANCELLED"
                ? "ngCancelled"
                : s.result.progress.status === "COMPLETE"
                  ? "ngComplete"
                  : "ngIncomplete",
          )}
        </strong>
        {" · "}
        {tf("ngContextProgress", {
          complete: s.result.progress.completed_contexts,
          total: s.result.progress.total_contexts,
        })}
      </p>
      <progress
        value={s.result.progress.completed_contexts}
        max={Math.max(1, s.result.progress.total_contexts)}
      />
      <p>
        {tf("ngContextStates", {
          pending: s.result.progress.pending_contexts,
          partial: s.result.progress.partial_contexts,
          solved: s.result.progress.solved_contexts,
          empty:
            s.result.progress.completed_contexts -
            s.result.progress.solved_contexts,
          unresolved: s.result.progress.unresolved_contexts,
        })}
      </p>
      {s.result.progress.status === "RUNNING" && (
        <button onClick={() => void c.cancel(id!)}>
          {t("ngCancelSearch")}
        </button>
      )}
      {s.result.progress.status === "CANCELLED" && (
        <>
          <p>{t("ngResumeNote")}</p>
          <button onClick={() => void c.resume(id!)}>
            {t("ngResumeSearch")}
          </button>
        </>
      )}
      {s.result.progress.status === "INCOMPLETE" && (
        <p role="alert">
          {engineText(s.result.reason) || t("ngResourceLimit")}
        </p>
      )}
      {s.result.progress.status !== "COMPLETE" && (
        <p>{t("ngPartialResults")}</p>
      )}
      {s.result.ninjas.some((n) => n.families.status !== "EXACT") && (
        <details>
          <summary>{t("ngUnresolvedNinjas")}</summary>
          <ul>
            {s.result.ninjas
              .filter((n) => n.families.status !== "EXACT")
              .map((n) => (
                <li key={n.ninja_id}>
                  {o.ninjas.find((option) => option.id === n.ninja_id)?.name ??
                    n.ninja_id}
                  {" · "}
                  {t(
                    n.families.status === "PENDING"
                      ? "ngPendingNinja"
                      : "ngUncertifiedNinja",
                  )}
                  {s
                    .result!.preflight.filter(
                      (p) => p.context.character_id === n.ninja_id && p.issue,
                    )
                    .map((p) => (
                      <p
                        key={`${p.context.awakening_stage}/${p.context.nature}`}
                      >
                        {p.context.awakening_stage} /{" "}
                        {displayLabel(p.context.nature)}: {engineText(p.issue)}
                      </p>
                    ))}
                </li>
              ))}
          </ul>
        </details>
      )}
    </section>
  );
  if (!s.detailedView)
    return (
      <section className="ninja-generator nx" ref={pane}>
        <div className="nx-title">
          <h2>{uiText("Ninja Generator")}</h2>
          <div>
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
            <button
              className="primary"
              disabled={!valid || s.pending || !!s.searching}
              onClick={() => {
                setEditing(false);
                setShowSummary(false);
                generate();
              }}
            >
              {uiText("Generate complete builds")}
            </button>
          </div>
        </div>
        <div className="nx-summary-control">
          <button
            className="nx-view-switch"
            onClick={() => patch({ detailedView: true })}
          >
            {es ? "Vista detallada" : "Detailed view"}
          </button>
          <button
            aria-controls="nx-summary"
            aria-expanded={showSummary}
            onClick={() => setShowSummary(!showSummary)}
          >
            {showSummary ? "▾" : "▸"}{" "}
            {es ? "Resumen de filtros" : "Filter summary"} · {s.criteria.length}{" "}
            {s.criteria.length === 1
              ? es
                ? "criterio"
                : "criterion"
              : es
                ? "criterios"
                : "criteria"}
          </button>
        </div>
        <div id="nx-summary" className="nx-summary" hidden={!showSummary}>
          {s.criteria.map((r) => (
            <span key={r.key}>
              {displayLabel(
                o.stats.find((x) => x.stat_id === r.stat_id)?.label ??
                  r.stat_id,
              )}{" "}
              {SYMBOL[r.comparator]} {r.value}
              {(
                o.stats
                  .find((x) => x.stat_id === r.stat_id)
                  ?.kinds.find((k) => !r.kind || k.id === r.kind)?.unit ?? ""
              )
                .toUpperCase()
                .match(/PERCENT|%/)
                ? "%"
                : ""}
            </span>
          ))}
          <span title={candidates.map((n) => n.name).join(", ")}>
            {candidates.length} ninjas ·{" "}
            {s.natures
              .map((x) =>
                displayLabel(
                  x === "NONE" ? "Unassigned" : x[0] + x.slice(1).toLowerCase(),
                ),
              )
              .join(" / ")}{" "}
            · {s.awakenings.map((x) => displayLabel(x)).join(" / ")}
          </span>
          <span>
            {tabs[2]} · {pool(s.equipmentSource, equipmentResolved)} ·{" "}
            {s.compositions.join(" / ")}
          </span>
          <span>
            {tabs[3]} · {pool(s.accessorySource, accessoryResolved)}
          </span>
        </div>
        <div className="nx-filters" hidden={!editing}>
          <nav>
            {tabs.map((name, i) => (
              <button
                key={i}
                aria-pressed={tab === i}
                onClick={() => setTab(i)}
              >
                {name}
              </button>
            ))}
          </nav>
          <div className="nx-filter-pane" hidden={tab !== 0}>
            <section
              className="ng-requirements-editor"
              aria-labelledby="ng-static-requirements"
            >
              <h3 id="ng-static-requirements">
                {uiText("Static requirements")}
              </h3>
              <label className="ng-field ng-match">
                <span>{uiText("Match")}</span>
                <select
                  aria-label={uiText("Match requirements")}
                  value={s.mode}
                  onChange={(e) => patch({ mode: e.target.value as MatchMode })}
                >
                  <option value="ALL">{uiText("ALL")}</option>
                  <option value="ANY">{uiText("ANY")}</option>
                </select>
              </label>
              {requirementsEditor}
            </section>
          </div>
          <div className="nx-filter-pane" hidden={tab !== 1}>
            <section
              className="ng-scope ng-scope-ninja"
              aria-labelledby="ng-ninja-scope"
            >
              <h3 id="ng-ninja-scope">{uiText("Ninja scope")}</h3>
              <CandidateSourceSelect
                compactCount={ninjaOk ? candidates.length : null}
                domain="NINJA"
                noun="Ninjas"
                value={s.ninjaSource}
                onChange={(ninjaSource) => patch({ ninjaSource })}
                onResolved={setNinjaResolved}
              />
              <label className="ng-field">
                <span>{es ? "Posición" : "Position"}</span>
                <select
                  aria-label={es ? "Posición" : "Position"}
                  value={s.role}
                  onChange={(e) => patch({ role: e.target.value })}
                >
                  <option value="">
                    {es ? "Cualquier posición" : "Any position"}
                  </option>
                  {["VANGUARD", "ASSAULTER", "SUPPORT"].map((v) => (
                    <option key={v} value={v}>
                      {displayLabel(v)}
                    </option>
                  ))}
                </select>
              </label>
              <div className="nx-manual-control">
                <span>{es ? "Selección manual" : "Manual selection"}</span>
                <div>
                  <button onClick={() => setPicker(true)}>
                    {s.manualOn
                      ? es
                        ? "Editar selección"
                        : "Edit selection"
                      : es
                        ? "Elegir ninjas"
                        : "Choose ninjas"}
                  </button>
                  {s.manualOn && (
                    <button onClick={() => patch({ manualOn: false })}>
                      {es ? "Usar todos" : "Use all"}
                    </button>
                  )}
                </div>
              </div>
              {picker && (
                <NinjaPicker
                  options={allowed}
                  initial={s.manual.filter((id) =>
                    allowed.some((n) => n.id === id),
                  )}
                  close={() => setPicker(false)}
                  apply={(manual) => {
                    patch({ manualOn: true, manual });
                    setPicker(false);
                  }}
                />
              )}
              {natureControls}
              <p className="muted ng-scope-note">
                {uiText(
                  "Unavailable contexts are excluded for each Ninja without substitution.",
                )}
              </p>
              <details className="nx-opponent">
                <summary>
                  {es ? "Avanzado · Rival" : "Advanced · Opponent"}
                  {s.opponent ? " · " + (es ? "Activo" : "Active") : ""}
                </summary>
                {opponentContext}
              </details>
            </section>
          </div>
          <div className="nx-filter-pane" hidden={tab !== 2}>
            <section
              className="ng-scope nx-gear-filters"
              aria-labelledby="ng-equipment-scope"
            >
              <h3 id="ng-equipment-scope">{uiText("Equipment scope")}</h3>
              <div className="nx-gear-source">
                <CandidateSourceSelect
                  compactCount={
                    s.equipmentSource.type === "ALL"
                      ? o.equipment.candidates.length
                      : (equipmentInfo?.candidate_count ?? null)
                  }
                  domain="EQUIPMENT"
                  noun="Equipment"
                  value={s.equipmentSource}
                  onChange={(equipmentSource) => patch({ equipmentSource })}
                  onResolved={setEquipmentResolved}
                />
                <p className="muted ng-scope-note">
                  {uiText("Equipment relevance: AnyValid")}
                </p>
              </div>
              {compositionControl}
            </section>
          </div>
          <div className="nx-filter-pane" hidden={tab !== 3}>
            <section
              className="ng-scope nx-accessory-filters"
              aria-labelledby="ng-accessory-scope"
            >
              <h3 id="ng-accessory-scope">{uiText("Accessory scope")}</h3>
              <CandidateSourceSelect
                compactCount={
                  s.accessorySource.type === "ALL"
                    ? o.accessories.candidates.length
                    : (accessoryInfo?.candidate_count ?? null)
                }
                domain="ACCESSORY"
                noun="Accessories"
                value={s.accessorySource}
                onChange={(accessorySource) => patch({ accessorySource })}
                onResolved={setAccessoryResolved}
              />
              <label className="ng-field">
                <span>{es ? "Combinaciones" : "Combinations"}</span>
                <select
                  aria-label={uiText("Accessory scope")}
                  value={s.scope}
                  onChange={(e) =>
                    patch({ scope: e.target.value as typeof s.scope })
                  }
                >
                  <option value="ACTIVE_PAIRS">{uiText("ActivePairs")}</option>
                  <option value="ALL_COMPLETE">{uiText("AllComplete")}</option>
                </select>
              </label>
              <label className="ng-field">
                <span>{es ? "Aportación" : "Contributions"}</span>
                <select
                  aria-label={uiText("Accessory source")}
                  value={s.source}
                  onChange={(e) =>
                    patch({ source: e.target.value as ContributionSource })
                  }
                >
                  <option value="TOTAL_ACCESSORY">
                    {uiText("Total Accessory")}
                  </option>
                  <option value="SET_BONUSES">{uiText("Set bonuses")}</option>
                </select>
              </label>
              <label className="ng-field">
                <span>{es ? "Conjuntos permitidos" : "Set relevance"}</span>
                <select
                  aria-label={uiText("Accessory relevance")}
                  value={s.relevance}
                  onChange={(e) =>
                    patch({ relevance: e.target.value as Relevance })
                  }
                >
                  <option value="ANY_VALID">{uiText("AnyValid")}</option>
                  <option value="EVERY_SET_CONTRIBUTES">
                    {uiText("Every set contributes")}
                  </option>
                </select>
              </label>
            </section>
          </div>
          <div className="nx-filter-pane" hidden={tab !== 4}>
            {orderEditor}
          </div>
        </div>
        {s.error && <p role="alert">{engineText(resolveUiText(s.error))}</p>}
        {s.pending && (
          <p role="status">{uiText("Computing the requested page…")}</p>
        )}
        {changed && (
          <p className="nx-notice">
            {es
              ? "Filtros editados. Los resultados corresponden a"
              : "Edited filters. Results belong to"}{" "}
            {requirements}.
          </p>
        )}
        {progressPanel}
        {s.result && (
          <PopoverProvider scope={s.result.session_id}>
            <NinjaExplorer
              key={s.result.session_id}
              search={s.result}
              options={o}
              results={validNinjas}
              open={open}
              saved={s.explorerPosition}
              remember={(explorerPosition) => patch({ explorerPosition })}
            />
          </PopoverProvider>
        )}
        {!s.result && !s.pending && (
          <div className="nx-welcome">
            <div>
              <h3>{es ? "Prueba una combinación" : "Try a combination"}</h3>
              <p>
                {es
                  ? "Genera builds con los filtros de arriba. Puedes cambiar los ninjas, las colecciones y los criterios antes de empezar."
                  : "Generate builds with the filters above. You can change the ninjas, collections and criteria before searching."}
              </p>
            </div>
          </div>
        )}
        {confirmation}
      </section>
    );
  return (
    <section className="ninja-generator" ref={pane}>
      <div className="nx-report-title">
        <h2>{uiText("Ninja Generator")}</h2>
        <button onClick={() => patch({ detailedView: false })}>
          {es ? "Volver al explorador" : "Back to explorer"}
        </button>
      </div>
      <p className="muted">
        {uiText("Complete builds · certified static contributions ·")}{" "}
        {ranked
          ? uiText("ranked Ninjas and Build Families")
          : uiText("canonical order")}
      </p>
      <details className="ng-query" open={!s.result}>
        <summary>{uiText("Query and scopes")}</summary>
        <div className="ng-query-grid">
          <section
            className="ng-scope ng-scope-ninja"
            aria-labelledby="ng-ninja-scope"
          >
            <h3 id="ng-ninja-scope">{uiText("Ninja scope")}</h3>
            <CandidateSourceSelect
              domain="NINJA"
              noun="Ninjas"
              value={s.ninjaSource}
              onChange={(ninjaSource) => patch({ ninjaSource })}
              onResolved={setNinjaResolved}
            />
            <label className="ng-field">
              <span>{uiText("Role")}</span>
              <select
                aria-label={uiText("Ninja role")}
                value={s.role}
                onChange={(e) => patch({ role: e.target.value })}
              >
                <option value="">{uiText("Any role")}</option>
                {["VANGUARD", "ASSAULTER", "SUPPORT"].map((v) => (
                  <option key={v} value={v}>
                    {displayLabel(v)}
                  </option>
                ))}
              </select>
            </label>
            <label className="ng-field ng-manual-toggle">
              <input
                type="checkbox"
                aria-label={uiText("Restrict to a manual selection")}
                checked={s.manualOn}
                onChange={(e) => patch({ manualOn: e.target.checked })}
              />
              <span>{uiText("Restrict to a manual selection")}</span>
            </label>
            <p className="ng-pool-summary">
              {candidates.length}
              {uiText(" candidate Ninjas")}
            </p>
            <p className="muted ng-scope-note">
              {uiText(
                "Candidates are the Ninjas that satisfy the source, the role and the manual selection together.",
              )}
            </p>
            {s.manualOn && candidates.length === 0 && (
              <p role="alert" className="error">
                {uiText(
                  "Nothing can be searched: no Ninja satisfies the source, the role and the manual selection together.",
                )}
              </p>
            )}
            {s.manualOn && (
              <fieldset>
                <legend>{uiText("Manual Ninja selection")}</legend>
                <button
                  onClick={() => patch({ manual: allowed.map((n) => n.id) })}
                >
                  {uiText("Select all")}
                </button>
                <button onClick={() => patch({ manual: [] })}>
                  {uiText("Clear all")}
                </button>
                <div className="ng-manual">
                  {allowed.map((n) => (
                    <label key={n.id}>
                      <input
                        type="checkbox"
                        checked={s.manual.includes(n.id)}
                        onChange={() =>
                          patch({
                            manual: s.manual.includes(n.id)
                              ? s.manual.filter((id) => id !== n.id)
                              : [...s.manual, n.id],
                          })
                        }
                      />
                      {n.name}
                    </label>
                  ))}
                </div>
              </fieldset>
            )}
            {natureControls}
            <p className="muted ng-scope-note">
              {uiText(
                "Unavailable contexts are excluded for each Ninja without substitution.",
              )}
            </p>
            {opponentContext}
          </section>
          <section className="ng-scope" aria-labelledby="ng-equipment-scope">
            <h3 id="ng-equipment-scope">{uiText("Equipment scope")}</h3>
            <CandidateSourceSelect
              domain="EQUIPMENT"
              noun="Equipment"
              value={s.equipmentSource}
              onChange={(equipmentSource) => patch({ equipmentSource })}
              onResolved={setEquipmentResolved}
            />
            <p className="ng-pool-summary">
              {uiText("Pool: ")}
              {sourceLabel(equipmentInfo?.label ?? "All Equipment")} ·{" "}
              {equipmentInfo?.candidate_count ?? o.equipment.candidates.length}{" "}
              {uiText("candidates")}
            </p>
            {compositionControl}
            <p className="muted ng-scope-note">
              {uiText("Equipment relevance: AnyValid")}
            </p>
          </section>
          <section className="ng-scope" aria-labelledby="ng-accessory-scope">
            <h3 id="ng-accessory-scope">{uiText("Accessory scope")}</h3>
            <CandidateSourceSelect
              domain="ACCESSORY"
              noun="Accessories"
              value={s.accessorySource}
              onChange={(accessorySource) => patch({ accessorySource })}
              onResolved={setAccessoryResolved}
            />
            <p className="ng-pool-summary">
              {uiText("Pool: ")}
              {sourceLabel(accessoryInfo?.label ?? "All Accessories")} ·{" "}
              {accessoryInfo?.candidate_count ??
                o.accessories.candidates.length}{" "}
              {uiText("candidates")}
            </p>
            <label className="ng-field">
              <span>{uiText("Accessory scope")}</span>
              <select
                aria-label={uiText("Accessory scope")}
                value={s.scope}
                onChange={(e) =>
                  patch({ scope: e.target.value as typeof s.scope })
                }
              >
                <option value="ACTIVE_PAIRS">{uiText("ActivePairs")}</option>
                <option value="ALL_COMPLETE">{uiText("AllComplete")}</option>
              </select>
            </label>
            <label className="ng-field">
              <span>{uiText("Accessory source")}</span>
              <select
                aria-label={uiText("Accessory source")}
                value={s.source}
                onChange={(e) =>
                  patch({ source: e.target.value as ContributionSource })
                }
              >
                <option value="TOTAL_ACCESSORY">
                  {uiText("Total Accessory")}
                </option>
                <option value="SET_BONUSES">{uiText("Set bonuses")}</option>
              </select>
            </label>
            <label className="ng-field">
              <span>{uiText("Accessory relevance")}</span>
              <select
                aria-label={uiText("Accessory relevance")}
                value={s.relevance}
                onChange={(e) =>
                  patch({ relevance: e.target.value as Relevance })
                }
              >
                <option value="ANY_VALID">{uiText("AnyValid")}</option>
                <option value="EVERY_SET_CONTRIBUTES">
                  {uiText("Every set contributes")}
                </option>
              </select>
            </label>
          </section>
        </div>
        <section
          className="ng-requirements-editor"
          aria-labelledby="ng-static-requirements"
        >
          <h3 id="ng-static-requirements">{uiText("Static requirements")}</h3>
          <label className="ng-field ng-match">
            <span>{uiText("Match")}</span>
            <select
              aria-label={uiText("Match requirements")}
              value={s.mode}
              onChange={(e) => patch({ mode: e.target.value as MatchMode })}
            >
              <option value="ALL">{uiText("ALL")}</option>
              <option value="ANY">{uiText("ANY")}</option>
            </select>
          </label>
          {requirementsEditor}
          <p className="muted">
            {uiText(
              "Requirements constrain static contributions. They do not maximize or rank stats.",
            )}
          </p>
          <button disabled={!valid} onClick={generate}>
            {uiText("Generate complete builds")}
          </button>
        </section>
      </details>
      {(s.level === "ninjas" || !s.result) && orderEditor}
      {s.pending && (
        <p role="status">{uiText("Computing the requested page…")}</p>
      )}
      {s.error && (
        <p role="alert" className="error">
          {engineText(resolveUiText(s.error))}
        </p>
      )}
      {s.result && (
        <>
          {progressPanel}
          {changed && (
            <p role="status">
              {uiText(
                "Form changed. These results still use the previous query.",
              )}
            </p>
          )}
          <p className="ng-requirements">{requirements}</p>
          {s.result.sources && (
            <p className="muted" data-testid="frozen-sources">
              {uiText("Searched in: Ninjas ")}
              {sourceLabel(s.result.sources.ninja_source.label)}
              {uiText(" · Equipment ")}
              {sourceLabel(s.result.sources.equipment.label)}
              {uiText(" · Accessories")}{" "}
              {sourceLabel(s.result.sources.accessories.label)}
              {uiText(
                ". The candidates were fixed when this search started; changing a Collection does not change it.",
              )}
            </p>
          )}
          <p className="muted">
            {uiText("Applied scope: Equipment")}{" "}
            {s.applied?.compositions.map((c) => c.join("+")).join(" / ")}
            {uiText(" · Accessories ")}
            {displayLabel(s.applied?.accessory_scope ?? "")} /{" "}
            {displayLabel(s.applied?.accessory_source ?? "")} /{" "}
            {displayLabel(s.applied?.accessory_relevance ?? "")}
          </p>
          <p>
            {s.result.ninjas.length}
            {uiText(" candidate Ninjas ·")} {s.result.preflight.length}
            {uiText(" eligible contexts ·")}{" "}
            {s.result.preflight.filter((p) => p.baseline_satisfies).length}{" "}
            {uiText("baselines satisfy ·")}{" "}
            {s.result.preflight.filter((p) => p.status === "UNIVERSAL").length}{" "}
            {uiText("certified universes")}
          </p>
          {s.result.preflight.some((p) => p.issue) && (
            <p role="alert">
              {uiText(
                "Some contexts are not certified within the search budget or precision contract. Unknown counts are not zero. Certified families remain available.",
              )}
            </p>
          )}
          {order?.requested &&
            !order.applied &&
            s.result.progress &&
            (s.result.progress.status === "RUNNING" ||
              s.result.progress.status === "CANCELLED") && (
              <p>{t("ngAwaitingOrder")}</p>
            )}
          {order?.requested &&
            !order.applied &&
            (!s.result.progress ||
              (s.result.progress.status !== "RUNNING" &&
                s.result.progress.status !== "CANCELLED")) && (
              <p
                role="status"
                className="muted"
                data-testid="ng-order-not-applied"
              >
                {uiText("The requested order could not be applied: ")}
                {engineText(order.reason)}
                {uiText(" The results are listed in the default order.")}
              </p>
            )}
          {ranked && (
            <p className="muted" data-testid="ng-order-note">
              {uiText("Ordered by ")}
              {orderText(order!.labels, orderApplied)}
              {uiText(
                ". Ninja Results and Build Families are ranked; Combined Profiles and Concrete Builds keep their canonical order.",
              )}
            </p>
          )}
          {ranked && order!.uncertified_ninjas > 0 && (
            <p className="muted" data-testid="ng-order-uncertified">
              {order!.uncertified_ninjas}{" "}
              {order!.uncertified_ninjas === 1
                ? uiText("Ninja has")
                : uiText("Ninjas have")}
              {uiText(
                " no exact ranking (a context could not be certified) and",
              )}{" "}
              {order!.uncertified_ninjas === 1 ? uiText("is") : uiText("are")}
              {uiText(" listed after the ranked ones.")}
            </p>
          )}
          <nav className="ng-path" aria-label={uiText("Result navigation")}>
            <button
              disabled={s.level === "ninjas"}
              onClick={() => c.navigate("ninjas")}
            >
              {uiText("Ninja Results")}
            </button>
            {selected && (
              <button
                disabled={s.level === "families"}
                onClick={() => c.navigate("families")}
              >
                {selected.name}
                {uiText(" · Build Families")}
              </button>
            )}
            {s.family && (
              <button
                disabled={s.level === "profiles"}
                onClick={() => c.navigate("profiles")}
              >
                {ranked && s.familyPosition
                  ? `Family #${s.familyPosition}`
                  : `Family ${s.family.id + 1}`}{" "}
                {uiText("· Combined Profiles")}
              </button>
            )}
            {s.profile !== undefined && s.concrete && (
              <button
                disabled={s.level === "concrete" && !s.inspected}
                onClick={() => c.navigate("concrete")}
              >
                {uiText("Profile ")}
                {s.profile + 1}
                {uiText(" · Concrete Builds")}
              </button>
            )}
          </nav>
          {s.level === "ninjas" && (
            <>
              <div className="ng-results-heading">
                <h3>
                  {s.result.progress && s.result.progress.status !== "COMPLETE"
                    ? t("ngFoundResults")
                    : uiText("Ninja Results")}{" "}
                  {"\u00b7"} {validNinjas.length}{" "}
                  {validNinjas.length === 1 ? uiText("Ninja") : "Ninjas"}
                  {uiText(" with valid builds")}
                </h3>
                <nav
                  className="ng-ninja-pager"
                  aria-label={uiText("Ninja Results pages")}
                >
                  <button
                    disabled={s.pending || s.ninjaPage === 0}
                    onClick={() => patch({ ninjaPage: s.ninjaPage - 1 })}
                  >
                    {uiText("Previous")}
                  </button>
                  <span>
                    {uiText("Page ")}
                    {ninjaPageCount === 0 ? 0 : s.ninjaPage + 1} of{" "}
                    {ninjaPageCount}
                  </span>
                  <button
                    disabled={s.pending || s.ninjaPage + 1 >= ninjaPageCount}
                    onClick={() => patch({ ninjaPage: s.ninjaPage + 1 })}
                  >
                    {uiText("Next")}
                  </button>
                </nav>
              </div>
              {ninjaPageCount === 0 && (
                <p>
                  {s.result.progress?.status === "RUNNING" ||
                  s.result.progress?.status === "CANCELLED"
                    ? t("ngNoFoundYet")
                    : s.result.ninjas.some((n) => n.families.status !== "EXACT")
                      ? uiText(
                          "No certified Build Families found. Some counts remain uncertified.",
                        )
                      : uiText(
                          "No Ninjas with valid builds found for this query.",
                        )}
                </p>
              )}
              <div className="ng-ninjas">
                {pageNinjas.map((r, index) => {
                  const n = o.ninjas.find((n) => n.id === r.ninja_id)!;
                  return (
                    <article className="ng-ninja" key={n.id}>
                      <Media
                        id={n.portrait_id ?? undefined}
                        name={n.name}
                        className="portrait"
                      />
                      <div>
                        <h3>{n.name}</h3>
                        <p>
                          {displayLabel(n.role)} ·{" "}
                          {displayLabel(
                            n.combat_type ?? uiText("Unknown combat type"),
                          )}
                        </p>
                        <p>
                          {countText(r.families)}
                          {uiText(" Build Families ·")}{" "}
                          {countText(r.concrete_builds)}
                          {uiText(" Concrete Builds")}
                        </p>
                        {r.families.status !== "EXACT" &&
                          r.found_families !== undefined && (
                            <p>
                              {tf("ngFoundCounts", {
                                families: r.found_families,
                                builds: r.found_concrete_builds ?? "0",
                              })}
                            </p>
                          )}
                        <p className="muted">
                          {r.baseline_satisfied_contexts}/{r.eligible_contexts}{" "}
                          {uiText("eligible baselines satisfy")}
                        </p>
                        {ranked && (
                          <RankLine
                            rank={s.result!.ranks?.[r.ninja_id]}
                            position={s.ninjaPage * 10 + index + 1}
                          />
                        )}
                        <button
                          disabled={
                            s.pending ||
                            r.families.value === "0" ||
                            orderPending
                          }
                          onClick={() => void c.families(id!, n.id, 0)}
                        >
                          {uiText("View families")}
                        </button>
                      </div>
                    </article>
                  );
                })}
              </div>
            </>
          )}
          {s.level === "families" && (
            <>
              <h3>
                {selected?.name}
                {uiText(" — Build Families")}
              </h3>
              {s.result.preflight
                .filter((p) => p.context.character_id === s.ninja && p.issue)
                .map((p, i) => (
                  <p key={i} role="alert">
                    {p.context.awakening_stage} /{" "}
                    {displayLabel(p.context.nature)}: {engineText(p.issue)}
                  </p>
                ))}
              {!s.families.length && !s.pending && (
                <p>
                  {result?.families.status === "EXACT"
                    ? uiText("No complete builds satisfy this query.")
                    : uiText(
                        "No certified families are available. This does not establish impossibility.",
                      )}
                </p>
              )}
              {ranked && (
                <p className="muted" data-testid="ng-families-ranked">
                  {uiText("Build Families are ranked by")}{" "}
                  {orderText(order!.labels, orderApplied)}
                  {uiText(
                    ". Combined Profiles and Concrete Builds keep their canonical order.",
                  )}
                </p>
              )}
              {s.families.map((f, index) => (
                <article className="ng-family" key={f.id}>
                  <h4>
                    {uiFormat(
                      ranked
                        ? "Build Family #{number}"
                        : "Build Family {number}",
                      {
                        number: ranked ? s.familyOffset + index + 1 : f.id + 1,
                      },
                    )}
                  </h4>
                  {ranked && <RankLine rank={f.rank} />}
                  <p>
                    {uiText("Awakening: ")}
                    {f.context.awakening_stage}
                    {uiText(" · Nature:")} {displayLabel(f.context.nature)}
                  </p>
                  <p>
                    {uiText("Equipment: ")}
                    {engineText(f.equipment)}
                  </p>
                  <p>
                    {uiText("Accessories: ")}
                    {engineText(f.accessories)}
                  </p>
                  <p>
                    {countText(f.concrete_builds)}
                    {uiText(" Concrete Builds · Combined Profiles: ")}
                    {countText(f.combined_profiles)}
                  </p>
                  <p className="muted">
                    {uiFormat(
                      "Guarantees the complete {mode} query predicate. Other stats may vary.",
                      { mode: uiText(s.applied?.match_mode ?? "") },
                    )}
                  </p>
                  <button
                    disabled={s.pending}
                    onClick={() =>
                      void c.profiles(id!, f, 0, s.familyOffset + index + 1)
                    }
                  >
                    {uiText("Explore Combined Profiles")}
                  </button>
                </article>
              ))}
              <div className="ng-pagination">
                <button
                  disabled={s.pending || s.familyOffset === 0}
                  onClick={() =>
                    void c.families(
                      id!,
                      s.ninja!,
                      Math.max(0, s.familyOffset - 10),
                    )
                  }
                >
                  {uiText("Previous families")}
                </button>
                <span>
                  {uiText("Page ")}
                  {Math.floor(s.familyOffset / 10) + 1}
                </span>
                <button
                  disabled={
                    s.pending ||
                    s.families.length < 10 ||
                    (result?.families.value !== null &&
                      BigInt(result?.families.value ?? "0") <=
                        BigInt(s.familyOffset + 10))
                  }
                  onClick={() =>
                    void c.families(id!, s.ninja!, s.familyOffset + 10)
                  }
                >
                  {uiText("Next families")}
                </button>
              </div>
            </>
          )}
          {s.level === "profiles" && s.profiles && (
            <>
              <h3>
                {uiText("Combined Profiles · ")}
                {s.family?.context.awakening_stage} / {s.family?.context.nature}
              </h3>
              <p>
                {uiText("Count: ")}
                {countText(s.profiles.count)}
              </p>
              {ranked && (
                <p className="muted" data-testid="ng-profiles-canonical">
                  {uiText(
                    "Combined Profiles keep their canonical order: the order ranks Ninjas and Build Families only.",
                  )}
                </p>
              )}
              {s.profiles.issue && (
                <p role="alert">{engineText(s.profiles.issue)}</p>
              )}
              {s.profiles.items.map((p) => (
                <article className="ng-profile" key={p.id}>
                  <h4>
                    {uiText("Profile ")}
                    {p.id + 1}
                  </h4>
                  <div className="ng-selections">
                    <section>
                      <h5>
                        {uiText("Equipment structure / effective bonuses")}
                      </h5>
                      <Structure
                        profile={p.equipment}
                        names={o.equipment_sets}
                      />
                    </section>
                    <section>
                      <h5>{uiText("Accessory structure / bonus state")}</h5>
                      <Structure
                        profile={p.accessories}
                        names={o.accessory_sets}
                      />
                    </section>
                  </div>
                  <table>
                    <thead>
                      <tr>
                        <th>{uiText("Requirement / contribution kind")}</th>
                        <th>{uiText("Ninja")}</th>
                        <th>{uiText("Equipment")}</th>
                        <th>
                          {uiText("Accessories")}
                          {s.applied?.accessory_source === "SET_BONUSES"
                            ? uiText(" · set bonuses")
                            : ""}
                        </th>
                        <th>{uiText("Total")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {s.result!.dimensions.map((d, i) => (
                        <tr key={i}>
                          <th>
                            {displayLabel(
                              o.stats.find(
                                (stat) => stat.stat_id === d.criterion.stat_id,
                              )?.label ?? d.criterion.stat_id,
                            )}{" "}
                            {SYMBOL[d.criterion.comparator]} {d.criterion.value}
                            <small>
                              {d.kind.operation} ·{" "}
                              {d.kind.stacking_rule ?? "unspecified stacking"} ·{" "}
                              {d.kind.cap_policy ?? "unspecified cap"}
                            </small>
                          </th>
                          <td>{projectionText(p.baseline[i])}</td>
                          <td>
                            {projectionText(p.equipment.contributions[i])}
                          </td>
                          <td>
                            {projectionText(p.accessories.contributions[i])}
                          </td>
                          <td>{projectionText(p.total[i])}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                  <p>
                    {BigInt(p.concrete_count).toLocaleString()}
                    {uiText(" Concrete Builds")}
                  </p>
                  <button
                    disabled={s.pending}
                    onClick={() =>
                      void c.concrete(id!, s.family!.id, p.id, "0")
                    }
                  >
                    {uiText("Request Concrete Builds")}
                  </button>
                </article>
              ))}
              <div className="ng-pagination">
                <button
                  disabled={s.pending || s.profiles.offset === 0}
                  onClick={() =>
                    void c.profiles(
                      id!,
                      s.family!,
                      Math.max(0, s.profiles!.offset - 5),
                    )
                  }
                >
                  {uiText("Previous profiles")}
                </button>
                <span>
                  {uiText("Page ")}
                  {Math.floor(s.profiles.offset / 5) + 1}
                </span>
                <button
                  disabled={s.pending || !s.profiles.has_more}
                  onClick={() =>
                    void c.profiles(id!, s.family!, s.profiles!.offset + 5)
                  }
                >
                  {uiText("Next profiles")}
                </button>
              </div>
            </>
          )}
          {s.level === "concrete" && s.concrete && (
            <PopoverProvider
              scope={`ninja-concrete/${id}/${s.family?.id}/${s.profile}/${s.concrete.offset}`}
            >
              <h3>
                {uiText("Concrete Builds · ")}
                {s.family?.context.awakening_stage} / {s.family?.context.nature}
              </h3>
              {ranked && (
                <p className="muted" data-testid="ng-concrete-canonical">
                  {uiText(
                    "Concrete Builds keep their canonical order: the order ranks Ninjas and Build Families only.",
                  )}
                </p>
              )}
              {s.concrete.items.map((b, i) => {
                const rank = (
                  BigInt(s.concrete!.offset) + BigInt(i)
                ).toString();
                return (
                  <article className="ng-concrete" key={rank}>
                    <h4>
                      {uiText("Concrete Build ")}
                      {(BigInt(rank) + 1n).toLocaleString()}
                    </h4>
                    <p>
                      {selected?.name} · {b.profile.awakening_stage} /{" "}
                      {b.profile.nature}
                    </p>
                    <NinjaConcretePieces
                      presentation={s.concrete!.presentation[i]}
                      number={(BigInt(rank) + 1n).toString()}
                    />
                    <div className="generated-actions">
                      <CompareButton
                        recipe={{ type: "NINJA_BUILD", build: b }}
                        name={`${selected?.name ?? ""} · ${uiText("Concrete Build ")}${(BigInt(rank) + 1n).toString()}`}
                        origin="GENERATOR"
                      />
                      <button
                        disabled={s.pending}
                        aria-expanded={s.inspected?.rank === rank}
                        aria-controls={`ng-inspector-${rank}`}
                        onClick={() => {
                          patch({
                            concreteScrollTop: pane.current?.scrollTop ?? 0,
                          });
                          void c.inspect(
                            id!,
                            s.family!.id,
                            s.profile!,
                            rank,
                            b,
                          );
                        }}
                      >
                        {uiText("Inspect build")}
                      </button>
                      <button ref={restore} onClick={() => open(b)}>
                        {uiText("Open in Ninja Builder")}
                      </button>
                    </div>
                    {s.inspected?.rank === rank && (
                      <section
                        className="ng-concrete-inspector"
                        id={`ng-inspector-${rank}`}
                        aria-label={uiFormat(
                          "Concrete Build {number} inspector",
                          { number: (BigInt(rank) + 1n).toString() },
                        )}
                      >
                        <header className="ng-inspector-heading">
                          <h3>{uiText("Inspect build · read-only")}</h3>
                          <button onClick={() => c.navigate("concrete")}>
                            {uiText("Close inspector")}
                          </button>
                        </header>
                        <NinjaResults
                          result={s.inspected.result}
                          stale={false}
                        />
                      </section>
                    )}
                  </article>
                );
              })}
              <div className="ng-pagination">
                <button
                  disabled={s.pending || s.concrete.offset === "0"}
                  onClick={() =>
                    void c.concrete(
                      id!,
                      s.family!.id,
                      s.profile!,
                      (BigInt(s.concrete!.offset) > 6n
                        ? BigInt(s.concrete!.offset) - 6n
                        : 0n
                      ).toString(),
                    )
                  }
                >
                  {uiText("Previous builds")}
                </button>
                <span>
                  {uiText("Page ")}
                  {(BigInt(s.concrete.offset) / 6n + 1n).toLocaleString()}
                </span>
                <button
                  disabled={s.pending || !s.concrete.has_more}
                  onClick={() =>
                    void c.concrete(
                      id!,
                      s.family!.id,
                      s.profile!,
                      (BigInt(s.concrete!.offset) + 6n).toString(),
                    )
                  }
                >
                  {uiText("Next builds")}
                </button>
              </div>
            </PopoverProvider>
          )}
        </>
      )}
      {confirmation}
    </section>
  );
}
