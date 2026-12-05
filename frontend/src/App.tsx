import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  accessoryGeneratorApi,
  api,
  equipmentGeneratorApi,
  errorMessage,
  type Category,
  type Detail,
  type Evaluation,
  type Summary,
} from "./api";

import { AccessoryBuilder, emptyAccessoryLoadout } from "./AccessoryBuilder";
import { AddToCollectionButton } from "./AddToCollection";
import { Collections } from "./Collections";
import {
  AccessoryGenerator,
  emptyAccessoryGeneratorSession,
  emptyAccessoryGeneratorUi,
} from "./AccessoryGenerator";
import { EquipmentBuilder, emptyLoadout } from "./EquipmentBuilder";
import {
  EquipmentGenerator,
  emptyGeneratorSession,
  emptyGeneratorUi,
} from "./EquipmentGenerator";
import { useGeneratorSearch } from "./generatorSearch";
import { t, setLocale, useLocale, useUiTextState } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import {
  LibraryFilterBar,
  ReasonLines,
  domainOf,
  summaryFacets,
  useFilterSession,
  useLibraryFilter,
  type FilterSession,
} from "./libraryFilters";
import { FormationBuilder } from "./FormationBuilder";
import { Combat, type CombatSession } from "./Combat";
import { GameDataManager, emptyGameDataSession } from "./GameDataManager";
import { refreshStatusHelp } from "./status-help/runtime";
import type { WriteOutcome } from "./gameDataApi";
import {
  emptyFormationSession,
  isDirty,
  openFormationSession,
} from "./formationSession";
import { NinjaBuilder, emptyNinjaSession } from "./NinjaBuilder";
import {
  NinjaGenerator,
  emptyNinjaGeneratorSession,
  useNinjaGenerator,
} from "./NinjaGenerator";
import { EntityDetailView, Sections } from "./EntityDetailView";
import { emptyDiscoverySession } from "./GuidedDiscovery";
import { DiscoveryEvaluation as GuidedDiscovery } from "./DiscoveryEvaluation";
import { Media } from "./Media";
import { ComparisonProvider, ComparisonView } from "./Comparison";

const categories: Category[] = ["Ninjas", "Equipment", "Accessories"];
function ErrorBox({ message, retry }: { message: string; retry?: () => void }) {
  return (
    <div className="error" role="alert">
      <p>{message}</p>
      {retry && <button onClick={retry}>{t("retry")}</button>}
    </div>
  );
}
function EntityDetail({
  category,
  id,
  summary,
}: {
  category: Category;
  id: string;
  summary?: Summary;
}) {
  const [detail, setDetail] = useState<Detail>();
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let current = true;
    setDetail(undefined);
    setError("");
    api
      .detail(category, id)
      .then((data) => {
        if (current) setDetail(data);
      })
      .catch((e) => {
        if (current) setError(() => errorMessage(e));
      });
    return () => {
      current = false;
    };
  }, [category, id, attempt]);
  if (error)
    return <ErrorBox message={error} retry={() => setAttempt((a) => a + 1)} />;
  if (!detail) return <p role="status">{t("loadingDetail")}</p>;
  return (
    <EntityDetailView
      category={category}
      detail={summary?.id === detail.id ? { ...summary, ...detail } : detail}
      actions={
        <AddToCollectionButton
          domain={
            category === "Ninjas"
              ? "NINJA"
              : category === "Equipment"
                ? "EQUIPMENT"
                : "ACCESSORY"
          }
          contentId={detail.id}
          name={detail.name}
        />
      }
    />
  );
}
const cataloguePageSize = 6;
type CatalogueSession = {
  rows?: Summary[];
  selected: string;
  query: string;
  page: number;
};
const emptyCatalogueSession = (): CatalogueSession => ({
  selected: "",
  query: "",
  page: 0,
});
function Catalogue({
  category,
  session,
  update,
  filters,
  onDiscover,
}: {
  category: Category;
  session: CatalogueSession;
  update: (category: Category, patch: Partial<CatalogueSession>) => void;
  /** Applied filters of the three lists: they outlive this view like the search and the page. */
  filters: FilterSession;
  /** Opens Guided Discovery (strategic profiles) for players who do not know every stat. */
  onDiscover: () => void;
}) {
  const { rows, selected, query, page } = session;
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  const filter = useLibraryFilter(domainOf[category], filters);
  const facets = useMemo(() => summaryFacets(rows ?? []), [rows]);
  // A different set of filters is a different list: it starts again from its first page.
  const lastFilters = useRef(filter.signature);
  useEffect(() => {
    if (lastFilters.current === filter.signature) return;
    lastFilters.current = filter.signature;
    update(category, { page: 0 });
  }, [filter.signature, category, update]);
  useEffect(() => {
    if (rows !== undefined) return;
    let current = true;
    setError("");
    api
      .list(category)
      .then((data) => {
        if (current) update(category, { rows: data });
      })
      .catch((e) => {
        if (current) setError(() => errorMessage(e));
      });
    return () => {
      current = false;
    };
  }, [category, rows, attempt, update]);
  // Name, simple facets and the advanced query narrow the list together (AND).
  const filtered = (rows ?? []).filter(
    (row) =>
      row.name.toLocaleLowerCase().includes(query.toLocaleLowerCase().trim()) &&
      filter.facetsAllow(row.role_code, row.combat_type_code) &&
      filter.allows(row.id),
  );
  const explanation = selected ? filter.explanation(selected) : null;
  const pages = Math.max(1, Math.ceil(filtered.length / cataloguePageSize));
  const currentPage = Math.min(page, pages - 1);
  const visible = filtered.slice(
    currentPage * cataloguePageSize,
    (currentPage + 1) * cataloguePageSize,
  );
  return (
    <div className="catalogue">
      <section className="list-pane" aria-label={t(category)}>
        <div className="list-top">
          <span className="eyebrow">{t("local")}</span>
          <h1>{t(category)}</h1>
          <label htmlFor="search">{t("search")}</label>
          <input
            id="search"
            type="search"
            placeholder={t("searchHint")}
            value={query}
            onChange={(e) =>
              update(category, { query: e.target.value, page: 0 })
            }
          />
          <LibraryFilterBar
            filter={filter}
            roles={facets.roles}
            combats={facets.combats}
          />
          <button type="button" className="gd-link" onClick={onDiscover}>
            {t("dscLibraryLink")} →
          </button>
        </div>
        {error ? (
          <ErrorBox message={error} retry={() => setAttempt((a) => a + 1)} />
        ) : !rows ? (
          <p role="status">{t("loading")}</p>
        ) : !filter.ready || filter.error ? null : (
          <>
            <p className="count" role="status">
              {filtered.length} {t("results")}
            </p>
            <ul className="entity-list">
              {visible.map((row) => (
                <li key={row.id}>
                  <button
                    aria-pressed={selected === row.id}
                    onClick={() => update(category, { selected: row.id })}
                  >
                    <Media
                      id={row.portrait_id}
                      name={row.name}
                      className={
                        category === "Ninjas"
                          ? "avatar"
                          : "avatar set-thumbnail"
                      }
                    />
                    <span className="entity-name" title={row.name}>
                      <strong>{row.name}</strong>
                      <small>
                        {[row.role, row.combat_type]
                          .filter(Boolean)
                          .map((value) => displayLabel(value!))
                          .join(" · ")}
                      </small>
                      <ReasonLines lines={filter.reasons(row.id)} />
                    </span>
                    <span aria-hidden="true">›</span>
                  </button>
                </li>
              ))}
            </ul>
            {filtered.length === 0 && <p className="empty">{t("empty")}</p>}
            {filtered.length > 0 && (
              <div
                className="catalogue-pagination"
                role="group"
                aria-label={t("cataloguePages")}
              >
                <span aria-live="polite" aria-atomic="true">
                  {t("page")} {currentPage + 1} {t("of")} {pages}
                </span>
                <div>
                  <button
                    disabled={currentPage === 0}
                    onClick={() => update(category, { page: currentPage - 1 })}
                  >
                    {t("previous")}
                  </button>
                  <button
                    disabled={currentPage + 1 >= pages}
                    onClick={() => update(category, { page: currentPage + 1 })}
                  >
                    {t("next")}
                  </button>
                </div>
              </div>
            )}
          </>
        )}
      </section>
      <section
        key={selected}
        className="detail-pane"
        aria-label={t("definition")}
      >
        {selected ? (
          <>
            {explanation && (
              <details className="section library-explain">
                <summary>{t("lfExplainTitle")}</summary>
                {explanation}
              </details>
            )}
            <EntityDetail
              key={`${category}-${selected}`}
              category={category}
              id={selected}
              summary={
                category === "Ninjas"
                  ? rows?.find((row) => row.id === selected)
                  : undefined
              }
            />
          </>
        ) : (
          <div className="welcome">
            <span className="seal" aria-hidden="true">
              忍
            </span>
            <span className="eyebrow">{t("explore")}</span>
            <h2>{t("choose")}</h2>
            <p>
              {t("chooseHint")}
              <br />
            </p>
            <span className="tag">SQLite → Rust → Tauri → React</span>
          </div>
        )}
      </section>
    </div>
  );
}
function Evaluator() {
  const [result, setResult] = useState<Evaluation>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useUiTextState();
  async function run() {
    setBusy(true);
    setError("");
    setResult(undefined);
    try {
      setResult(await api.evaluate());
    } catch (e) {
      setError(() => errorMessage(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className="evaluator">
      <span className="eyebrow">{t("core")}</span>
      <h1>{t("evaluatorTitle")}</h1>
      <p>
        <strong>{t("demo")}</strong>
        <br />
        {t("demoHint")}
      </p>
      <button className="primary" disabled={busy} onClick={run}>
        {busy ? t("running") : t("run")}
      </button>
      {error && <ErrorBox message={error} />}
      {result && (
        <div className="evaluation-result">
          <div className="result-heading">
            <h2>{t("result")}</h2>
            <span className="tag">
              {result.ledger.length} {t("contributions")}
            </span>
          </div>
          <code>{result.case_id}</code>
          <p role="status">
            {result.assertion_failures.length === 0
              ? t("assertionsPass")
              : t("assertionsFail")}
          </p>
          {result.assertion_failures.map((f) => (
            <p className="error" key={f}>
              {f}
            </p>
          ))}
          <p className="notice">{t("ledgerHint")}</p>
          <h3>{t("ledger")}</h3>
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>{t("target")}</th>
                  <th>{t("operation")}</th>
                  <th>{t("value")}</th>
                  <th>{t("origin")}</th>
                  <th>{t("stacking")}</th>
                </tr>
              </thead>
              <tbody>
                {result.ledger.map((r, i) => (
                  <tr key={i}>
                    <td>
                      <strong>{r.actor_id}</strong>
                      <br />
                      {r.stat_id}
                    </td>
                    <td>{r.operation}</td>
                    <td className="numeric">{r.value}</td>
                    <td>
                      {r.source_id}
                      <br />
                      <small>
                        {t("actor")}: {r.source_actor_id}
                      </small>
                      <br />
                      <small>
                        {r.source_effect_id ?? r.source_piece_id ?? "—"}
                      </small>
                      {r.source_effect_id && r.source_piece_id && (
                        <small>{r.source_piece_id}</small>
                      )}
                    </td>
                    <td>
                      {r.stacking_rule ?? "—"}
                      <br />
                      {r.cap_policy ?? "—"}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <h3>{t("breakdown")}</h3>
          <Sections fields={result.sections} />
        </div>
      )}
    </section>
  );
}
export default function App() {
  const language = useLocale();
  const [view, setView] = useState<
    | "GuidedDiscovery"
    | Category
    | "Collections"
    | "Evaluator"
    | "EquipmentBuilder"
    | "AccessoryBuilder"
    | "NinjaBuilder"
    | "FormationBuilder"
    | "Combat"
    | "NinjaGenerator"
    | "EquipmentGenerator"
    | "AccessoryGenerator"
    | "GameDataManager"
    | "Compare"
  >("Ninjas");
  // Lists and navigation survive view changes, but a fresh app reads the catalogue again.
  const [catalogues, setCatalogues] = useState<
    Record<Category, CatalogueSession>
  >(() => ({
    Ninjas: emptyCatalogueSession(),
    Equipment: emptyCatalogueSession(),
    Accessories: emptyCatalogueSession(),
  }));
  const updateCatalogue = useCallback(
    (category: Category, patch: Partial<CatalogueSession>) => {
      setCatalogues((previous) => ({
        ...previous,
        [category]: { ...previous[category], ...patch },
      }));
    },
    [],
  );
  // Session drafts: they survive navigation between views, not an application restart. The
  // standalone builders and the Ninja Builder each own their drafts; Saved Loadouts are the
  // explicit, copying bridge between them.
  const [loadout, setLoadout] = useState(emptyLoadout);
  const [comparisonRevision, setComparisonRevision] = useState(0);
  const [accessoryLoadout, setAccessoryLoadout] = useState(
    emptyAccessoryLoadout,
  );
  const [ninjaSession, setNinjaSession] = useState(emptyNinjaSession);
  // The Formation workspace is its own session document: the Ninja Builder's draft and the
  // standalone builders' drafts are never shared with it.
  // The Game Data Manager's Draft lives here (memory only), so navigating elsewhere keeps it.
  const [gameDataSession, setGameDataSession] = useState(emptyGameDataSession);
  const [formationSession, setFormationSession] = useState(
    emptyFormationSession,
  );
  const [combat, setCombat] = useState<CombatSession>({ revision: 0 });
  const [ninjaGeneratorSession, setNinjaGeneratorSession] = useState(
    emptyNinjaGeneratorSession,
  );
  const ninjaSearch = useNinjaGenerator(setNinjaGeneratorSession);
  // Library and Collection-picker filters: application state kept while the user navigates, never
  // saved. They are query data only; a Collection never stores them.
  const libraryFilters = useFilterSession();
  // Guided Discovery keeps its choices, results and open "Why?" while the user navigates.
  const [discoverySession, setDiscoverySession] = useState(
    emptyDiscoverySession,
  );
  const updateDiscovery = useCallback(
    (patch: Partial<ReturnType<typeof emptyDiscoverySession>>) =>
      setDiscoverySession((previous) => ({ ...previous, ...patch })),
    [],
  );
  const collectionFilters = useFilterSession();
  // The generator keeps its criteria and results for the session too. Opening a result copies it
  // into the Equipment Builder's draft; nothing stays linked to the search.
  const [generatorSession, setGeneratorSession] = useState(
    emptyGeneratorSession,
  );
  const [accessoryGeneratorSession, setAccessoryGeneratorSession] = useState(
    emptyAccessoryGeneratorSession,
  );
  // The searches belong here, not to the views: a first answer that is still being computed when
  // the user leaves a Generator lands in its session and is there when they come back.
  const equipmentSearch = useGeneratorSearch(
    equipmentGeneratorApi,
    setGeneratorSession,
  );
  const accessorySearch = useGeneratorSearch(
    accessoryGeneratorApi,
    setAccessoryGeneratorSession,
  );
  // The catalogue changed at runtime (Game Data Manager: Apply, Archive, Delete, Restore). Every
  // list or result cached here was read from the previous revision: it is dropped and read again
  // when shown. Inputs the user made (criteria, builder drafts, filters, selections) are kept.
  // Views other than the Game Data Manager are not mounted while it writes, so they read the new
  // catalogue when they are opened; Rust refuses any Generator session of an older revision.
  const onCatalogueChanged = useCallback((_outcome: WriteOutcome) => {
    setComparisonRevision((r) => r + 1);
    refreshStatusHelp();
    setCatalogues((previous) => ({
      Ninjas: { ...previous.Ninjas, rows: undefined },
      Equipment: { ...previous.Equipment, rows: undefined },
      Accessories: { ...previous.Accessories, rows: undefined },
    }));
    setGeneratorSession((s) => ({
      ...s,
      options: undefined,
      search: undefined,
      ui: emptyGeneratorUi(),
    }));
    setAccessoryGeneratorSession((s) => ({
      ...s,
      options: undefined,
      search: undefined,
      ui: emptyAccessoryGeneratorUi(),
    }));
    // Strategic profiles are relative to the catalogue: answers of the previous revision go.
    setDiscoverySession((s) => ({
      ...s,
      response: undefined,
      answered: undefined,
      selected: null,
    }));
    setNinjaGeneratorSession((s) => ({
      ...s,
      options: undefined,
      applied: undefined,
      result: undefined,
      error: "",
      level: "ninjas",
      ninjaPage: 0,
      ninja: undefined,
      family: undefined,
      familyPosition: undefined,
      profile: undefined,
      familyOffset: 0,
      families: [],
      profiles: undefined,
      concrete: undefined,
      inspected: undefined,
    }));
  }, []);
  return (
    <ComparisonProvider
      revision={comparisonRevision}
      onNavigate={() => setView("Compare")}
      drafts={{
        formation: formationSession.formation,
        formationName: formationSession.document.name,
        equipment: loadout,
        accessories: accessoryLoadout,
        ninja: ninjaSession.ninja
          ? {
              profile: ninjaSession.ninja,
              pvp: ninjaSession.pvp,
              equipment: ninjaSession.equipment,
              accessories: ninjaSession.accessories,
            }
          : undefined,
      }}
      onOpenInBuilder={(recipe, saved) => {
        if (recipe.type === "FORMATION_BUILD") {
          setFormationSession((s) =>
            openFormationSession(s, recipe.formation, saved),
          );
          setView("FormationBuilder");
        } else if (recipe.type === "EQUIPMENT_BUILD") {
          setLoadout(recipe.loadout);
          setView("EquipmentBuilder");
        } else if (recipe.type === "ACCESSORY_BUILD") {
          setAccessoryLoadout(recipe.loadout);
          setView("AccessoryBuilder");
        } else if (recipe.type === "NINJA_BUILD") {
          setNinjaSession({
            ninja: recipe.build.profile,
            pvp: recipe.build.pvp,
            equipment: recipe.build.equipment,
            accessories: recipe.build.accessories,
            tab: "equipment",
          });
          setView("NinjaBuilder");
        }
      }}
    >
      <div className="app">
        <aside className="sidebar">
          <div className="brand">
            <span className="brand-mark">UN</span>
            <div>
              UNLIMITED<span>NINJA / TOOL</span>
            </div>
          </div>
          <span className="nav-label">{t("library")}</span>
          <nav aria-label={t("library")}>
            <button
              aria-current={view === "GuidedDiscovery" ? "page" : undefined}
              onClick={() => setView("GuidedDiscovery")}
            >
              <span className="nav-number" aria-hidden="true">
                ✦
              </span>
              {t("GuidedDiscovery")}
            </button>
            {categories.map((category, i) => (
              <button
                key={category}
                aria-current={view === category ? "page" : undefined}
                onClick={() => setView(category)}
              >
                <span className="nav-number">0{i + 1}</span>
                {t(category)}
              </button>
            ))}
            <button
              aria-current={view === "Collections" ? "page" : undefined}
              onClick={() => setView("Collections")}
            >
              <span className="nav-number">0{categories.length + 1}</span>
              {t("Collections")}
            </button>
          </nav>
          <div className="nav-divider" />
          <span className="nav-label">{t("builders")}</span>
          <button
            aria-current={view === "NinjaBuilder" ? "page" : undefined}
            onClick={() => setView("NinjaBuilder")}
          >
            {t("NinjaBuilder")}
          </button>
          <button
            aria-current={view === "FormationBuilder" ? "page" : undefined}
            onClick={() => setView("FormationBuilder")}
          >
            {t("FormationBuilder")}
          </button>
          <button
            aria-current={view === "Combat" ? "page" : undefined}
            onClick={() => setView("Combat")}
          >
            {t("Combat")}
          </button>
          <button
            aria-current={view === "EquipmentBuilder" ? "page" : undefined}
            onClick={() => setView("EquipmentBuilder")}
          >
            {t("EquipmentBuilder")}
          </button>
          <button
            aria-current={view === "AccessoryBuilder" ? "page" : undefined}
            onClick={() => setView("AccessoryBuilder")}
          >
            {t("AccessoryBuilder")}
          </button>
          <div className="nav-divider" />
          <span className="nav-label">{t("generators")}</span>
          <button
            aria-current={view === "EquipmentGenerator" ? "page" : undefined}
            onClick={() => setView("EquipmentGenerator")}
          >
            {t("EquipmentGenerator")}
          </button>
          <button
            aria-current={view === "AccessoryGenerator" ? "page" : undefined}
            onClick={() => setView("AccessoryGenerator")}
          >
            {t("AccessoryGenerator")}
          </button>
          <button
            aria-current={view === "NinjaGenerator" ? "page" : undefined}
            onClick={() => setView("NinjaGenerator")}
          >
            {t("NinjaGenerator")}
          </button>

          <div className="nav-divider" />
          <span className="nav-label">{t("tools")}</span>
          <button
            aria-current={view === "Compare" ? "page" : undefined}
            onClick={() => setView("Compare")}
          >
            {t("Compare")}
          </button>
          <button
            aria-current={view === "GameDataManager" ? "page" : undefined}
            onClick={() => setView("GameDataManager")}
          >
            {t("GameDataManager")}
          </button>

          <span className="nav-label">{t("laboratory")}</span>
          <button
            className="eval-nav"
            aria-current={view === "Evaluator" ? "page" : undefined}
            onClick={() => setView("Evaluator")}
          >
            ↗ {t("evaluator")}
          </button>
          <footer>
            <span className="status-dot" /> {t("persistent")}
          </footer>
        </aside>
        <main>
          <header className="topbar">
            <span>
              {t("workspace")} <b>/</b> {t(view)}
            </span>
            <div className="topbar-actions">
              {(view === "EquipmentGenerator" ||
                view === "AccessoryGenerator") && (
                <div className="gx-switch">
                  <button
                    aria-pressed={view === "EquipmentGenerator"}
                    onClick={() => setView("EquipmentGenerator")}
                  >
                    {t("Equipment")}
                  </button>
                  <button
                    aria-pressed={view === "AccessoryGenerator"}
                    onClick={() => setView("AccessoryGenerator")}
                  >
                    {t("Accessories")}
                  </button>
                </div>
              )}
              <span className="tag">
                {view === "EquipmentBuilder" ||
                view === "AccessoryBuilder" ||
                view === "NinjaBuilder" ||
                view === "FormationBuilder"
                  ? t("temporaryBuild")
                  : view === "GameDataManager"
                    ? t("gdTopbarTag")
                    : t("readOnly")}
              </span>
              <div
                className="language-switch"
                role="group"
                aria-label={
                  language === "es"
                    ? "Idioma de la interfaz"
                    : "Interface language"
                }
              >
                <button
                  type="button"
                  lang="en"
                  aria-label="English"
                  aria-pressed={language === "en"}
                  onClick={() => setLocale("en")}
                >
                  EN
                </button>
                <button
                  type="button"
                  lang="es"
                  aria-label="Español"
                  aria-pressed={language === "es"}
                  onClick={() => setLocale("es")}
                >
                  ES
                </button>
              </div>
            </div>
          </header>
          {view === "Compare" ? (
            <ComparisonView />
          ) : view === "GuidedDiscovery" ? (
            <GuidedDiscovery
              session={discoverySession}
              update={updateDiscovery}
              onOpenInLibrary={(category, id) => {
                // Read-only navigation: the entry opens in its Library list, nothing else changes.
                updateCatalogue(category, { selected: id, query: "", page: 0 });
                setView(category);
              }}
              onAdvancedFilters={(category) => setView(category)}
            />
          ) : view === "NinjaGenerator" ? (
            <NinjaGenerator
              session={ninjaGeneratorSession}
              update={setNinjaGeneratorSession}
              controller={ninjaSearch}
              hasBuilderDraft={ninjaSession.ninja !== null}
              onOpenInBuilder={(build) => {
                const next = structuredClone(build);
                setNinjaSession({
                  ninja: next.profile,
                  pvp: next.pvp,
                  equipment: next.equipment,
                  accessories: next.accessories,
                  tab: "equipment",
                });
                setView("NinjaBuilder");
              }}
            />
          ) : view === "EquipmentGenerator" ? (
            <EquipmentGenerator
              session={generatorSession}
              update={setGeneratorSession}
              controller={equipmentSearch}
              builderDraft={loadout}
              onOpenInBuilder={(next) => {
                setLoadout(next);
                setView("EquipmentBuilder");
              }}
            />
          ) : view === "AccessoryGenerator" ? (
            <AccessoryGenerator
              session={accessoryGeneratorSession}
              update={setAccessoryGeneratorSession}
              controller={accessorySearch}
              builderDraft={accessoryLoadout}
              onOpenInBuilder={(next) => {
                setAccessoryLoadout(next);
                setView("AccessoryBuilder");
              }}
            />
          ) : view === "NinjaBuilder" ? (
            <NinjaBuilder session={ninjaSession} update={setNinjaSession} />
          ) : view === "FormationBuilder" ? (
            <FormationBuilder
              session={formationSession}
              update={setFormationSession}
              onCombat={() => {
                setCombat((previous) => ({
                  ...previous,
                  own: "draft",
                  draft: formationSession.formation,
                  draftName: formationSession.document.name ?? t("fbUntitled"),
                  draftSavedId: formationSession.document.id ?? undefined,
                  preferred: formationSession.selected,
                  rival: undefined,
                  options: previous.options
                    ? {
                        ...previous.options,
                        levels: [{}, {}],
                        current_hp: {},
                        recipients: {},
                      }
                    : undefined,
                  revision: previous.revision + 1,
                }));
                setView("Combat");
              }}
            />
          ) : view === "Combat" ? (
            <Combat
              session={combat}
              update={setCombat}
              onFormationSaved={(row, team) =>
                setFormationSession((old) =>
                  old.document.id === row.id && !isDirty(old)
                    ? openFormationSession(old, team, row)
                    : old,
                )
              }
            />
          ) : view === "EquipmentBuilder" ? (
            <EquipmentBuilder loadout={loadout} onChange={setLoadout} />
          ) : view === "AccessoryBuilder" ? (
            <AccessoryBuilder
              loadout={accessoryLoadout}
              onChange={setAccessoryLoadout}
            />
          ) : view === "Collections" ? (
            <Collections filters={collectionFilters} />
          ) : view === "Evaluator" ? (
            <Evaluator />
          ) : view === "GameDataManager" ? (
            <GameDataManager
              onOpenInLibrary={(category, id) => {
                // Read-only navigation: the entry opens in its Library list, nothing else changes.
                updateCatalogue(category, { selected: id, query: "", page: 0 });
                setView(category);
              }}
              onCatalogueChanged={onCatalogueChanged}
              session={gameDataSession}
              setSession={setGameDataSession}
            />
          ) : (
            <Catalogue
              key={view}
              category={view}
              session={catalogues[view]}
              update={updateCatalogue}
              filters={libraryFilters}
              onDiscover={() => setView("GuidedDiscovery")}
            />
          )}
        </main>
      </div>
    </ComparisonProvider>
  );
}
