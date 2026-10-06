import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  accessoryGeneratorApi,
  api,
  equipmentGeneratorApi,
  errorMessage,
  type Category,
  type Detail,
  type Evaluation,
  type Field,
  type Summary,
} from "./api";

import { AccessoryBuilder, emptyAccessoryLoadout } from "./AccessoryBuilder";
import { AddToCollectionButton } from "./AddToCollection";
import { Collections } from "./Collections";
import {
  AccessoryGenerator,
  emptyAccessoryGeneratorSession,
} from "./AccessoryGenerator";
import { EquipmentBuilder, emptyLoadout } from "./EquipmentBuilder";
import {
  EquipmentGenerator,
  emptyGeneratorSession,
} from "./EquipmentGenerator";
import { useGeneratorSearch } from "./generatorSearch";
import { t } from "./i18n";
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
import { GameDataManager } from "./GameDataManager";
import { emptyFormationSession } from "./formationSession";
import { NinjaBuilder, emptyNinjaSession } from "./NinjaBuilder";
import {
  NinjaGenerator,
  emptyNinjaGeneratorSession,
  useNinjaGenerator,
} from "./NinjaGenerator";
import { RuntimeDetails } from "./RuntimeDetails";
import { Media } from "./Media";
import { PopoverProvider } from "./PopoverProvider";
import { SetDetailsPopover } from "./ItemDetailsPopover";
import { PlayerDetail, EffectTable } from "./PlayerDetail";

const categories: Category[] = ["Ninjas", "Equipment", "Accessories"];
function Fields({ fields }: { fields: Field[] }) {
  return (
    <dl className="fields">
      {fields.map((field, i) =>
        field.children.length > 0 ? (
          <div className="field-group" key={`${field.label}-${i}`}>
            <dt>{field.label.replaceAll("_", " ")}</dt>
            <dd>
              <Fields fields={field.children} />
            </dd>
          </div>
        ) : (
          <div className="field" key={`${field.label}-${i}`}>
            <dt>{field.label.replaceAll("_", " ")}</dt>
            <dd>
              {field.children.length > 0 ? (
                <Fields fields={field.children} />
              ) : field.value === null ? (
                <span className="muted">{t("noData")}</span>
              ) : (
                String(field.value)
              )}
            </dd>
          </div>
        ),
      )}
    </dl>
  );
}
function Sections({ fields }: { fields: Field[] }) {
  return (
    <div className="sections">
      {fields.map((field, i) => (
        <details className="section" key={field.label} open={i < 2}>
          <summary>{field.label}</summary>
          <Fields fields={field.children.length ? field.children : [field]} />
        </details>
      ))}
    </div>
  );
}
function ErrorBox({ message, retry }: { message: string; retry?: () => void }) {
  return (
    <div className="error" role="alert">
      <p>{message}</p>
      {retry && <button onClick={retry}>{t("retry")}</button>}
    </div>
  );
}
function EntityDetail({ category, id }: { category: Category; id: string }) {
  const [detail, setDetail] = useState<Detail>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const [stage, setStage] = useState("");
  const [view, setView] = useState<"overview" | "structured" | "technical">(
    "overview",
  );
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
        if (current) setError(errorMessage(e));
      });
    return () => {
      current = false;
    };
  }, [category, id, attempt]);
  if (error)
    return <ErrorBox message={error} retry={() => setAttempt((a) => a + 1)} />;
  if (!detail) return <p role="status">{t("loadingDetail")}</p>;
  const variant =
    detail.player.variants.find((v) => v.stage === stage) ??
    detail.player.variants[0];
  const selectedDetail = variant
    ? { ...detail, player: { ...detail.player, ...variant } }
    : detail;
  return (
    <PopoverProvider scope={`${detail.id}/${variant?.stage ?? ""}/${view}`}>
      <header className="entity-header">
        <Media
          id={
            detail.assets.find(
              (a) => a.entity_id === detail.id && a.role === "PORTRAIT",
            )?.asset_id
          }
          name={detail.name}
          className="portrait"
        />
        <div>
          <span className="eyebrow">
            {category} / {t("definition")}
          </span>
          <h2>{detail.name}</h2>
          <p className="muted">{t("readOnly")}</p>
        </div>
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
      </header>
      <div className="set-context">
        {detail.player.variants.length > 0 && (
          <label className="variant-picker">
            {t("variant")}
            <select
              aria-label={t("variant")}
              value={variant?.stage}
              onChange={(e) => setStage(e.target.value)}
            >
              {detail.player.variants.map((v) => (
                <option key={v.stage} value={v.stage}>
                  {v.stage}
                </option>
              ))}
            </select>
          </label>
        )}
        {category === "Equipment" && (
          <SetDetailsPopover
            name={detail.name}
            bonuses={selectedDetail.player.bonuses}
            stage={variant?.stage}
          />
        )}
      </div>
      <div className="detail-tabs" role="tablist" aria-label={t("definition")}>
        {(["overview", "structured", "technical"] as const).map((v) => (
          <button
            key={v}
            role="tab"
            aria-selected={view === v}
            onClick={() => setView(v)}
          >
            {t(v)}
          </button>
        ))}
      </div>
      {view === "overview" && (
        <PlayerDetail
          key={variant?.stage ?? detail.id}
          detail={selectedDetail}
          equipment={category === "Equipment"}
          stage={variant?.stage}
        />
      )}
      {view === "structured" && (
        <>
          <p className="notice">{t("individual")}</p>
          <EffectTable
            key={variant?.stage ?? detail.id}
            rows={selectedDetail.player.effects}
          />
        </>
      )}
      {view === "technical" && (
        <details className="technical">
          <summary>{t("technical")}</summary>
          <code>{detail.id}</code>
          <RuntimeDetails />
          <Sections fields={detail.sections} />
          <details className="section">
            <summary>{t("assets")}</summary>
            <pre>{JSON.stringify(detail.assets, null, 2)}</pre>
          </details>
        </details>
      )}
    </PopoverProvider>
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
}: {
  category: Category;
  session: CatalogueSession;
  update: (category: Category, patch: Partial<CatalogueSession>) => void;
  /** Applied filters of the three lists: they outlive this view like the search and the page. */
  filters: FilterSession;
}) {
  const { rows, selected, query, page } = session;
  const [error, setError] = useState("");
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
        if (current) setError(errorMessage(e));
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
                      className="avatar"
                    />
                    <span className="entity-name" title={row.name}>
                      <strong>{row.name}</strong>
                      <small>
                        {[row.role, row.combat_type]
                          .filter(Boolean)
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
  const [error, setError] = useState("");
  async function run() {
    setBusy(true);
    setError("");
    setResult(undefined);
    try {
      setResult(await api.evaluate());
    } catch (e) {
      setError(errorMessage(e));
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
  const [view, setView] = useState<
    | Category
    | "Collections"
    | "Evaluator"
    | "EquipmentBuilder"
    | "AccessoryBuilder"
    | "NinjaBuilder"
    | "FormationBuilder"
    | "NinjaGenerator"
    | "EquipmentGenerator"
    | "AccessoryGenerator"
    | "GameDataManager"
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
  const [accessoryLoadout, setAccessoryLoadout] = useState(
    emptyAccessoryLoadout,
  );
  const [ninjaSession, setNinjaSession] = useState(emptyNinjaSession);
  // The Formation workspace is its own session document: the Ninja Builder's draft and the
  // standalone builders' drafts are never shared with it.
  const [formationSession, setFormationSession] = useState(
    emptyFormationSession,
  );
  const [ninjaGeneratorSession, setNinjaGeneratorSession] = useState(
    emptyNinjaGeneratorSession,
  );
  const ninjaSearch = useNinjaGenerator(setNinjaGeneratorSession);
  // Library and Collection-picker filters: application state kept while the user navigates, never
  // saved. They are query data only; a Collection never stores them.
  const libraryFilters = useFilterSession();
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
  return (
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
          <span className="tag">
            {view === "EquipmentBuilder" ||
            view === "AccessoryBuilder" ||
            view === "NinjaBuilder" ||
            view === "FormationBuilder"
              ? t("temporaryBuild")
              : t("readOnly")}
          </span>
        </header>
        {view === "NinjaGenerator" ? (
          <NinjaGenerator
            session={ninjaGeneratorSession}
            update={setNinjaGeneratorSession}
            controller={ninjaSearch}
            hasBuilderDraft={ninjaSession.ninja !== null}
            onOpenInBuilder={(build) => {
              const next = structuredClone(build);
              setNinjaSession({
                ninja: next.profile,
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
          />
        ) : (
          <Catalogue
            key={view}
            category={view}
            session={catalogues[view]}
            update={updateCatalogue}
            filters={libraryFilters}
          />
        )}
      </main>
    </div>
  );
}
