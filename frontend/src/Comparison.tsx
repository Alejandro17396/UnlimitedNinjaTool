import {
  Disclosure,
  Technical,
  HumanFormationValue,
  Provider as FormationProvider,
} from "./FormationBreakdown";
import {
  ActionsContext,
  type Actions,
  type Picker,
  type Side,
} from "./ComparisonActions";
export { CompareButton, CompareLibraryButton } from "./ComparisonActions";
import {
  createContext,
  useContext,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { errorMessage, savedFormationApi } from "./api";
import {
  comparisonApi,
  domainOfRecipe,
  type Recipe,
  type SelectionSnapshot,
  type ComparisonSource,
  type ComparisonDomain,
  type ComparisonItem,
  type SemanticDifference,
  type NumericDifference,
  type Change,
  type ComparisonResponse,
  type Projection,
  type SelfEligibility,
  type PackageQuery,
} from "./comparisonApi";
import { useEvaluation } from "./useEvaluation";
import { Modal, ConfirmDialog } from "./SavedDialogs";
import { EffectTable } from "./PlayerDetail";
import { Media } from "./Media";
import { LoadoutPreview, StatusBadge } from "./PiecePreview";
import { DetailsPopover } from "./ItemDetailsPopover";
import { PopoverProvider } from "./PopoverProvider";
import { ComparisonPagination } from "./ComparisonPagination";
import { ComparisonPicker, type Drafts, categoryOf } from "./ComparisonPicker";
import {
  actorName,
  pairNames,
  quantity,
  sideLabel,
} from "./comparisonPresentation";
import { ComparisonOverview, CombatNotes } from "./ComparisonOverview";
import { PlayerTableSession } from "./playerTableSettings";
import { ComparisonReader, type ReaderCache } from "./ComparisonReader";
import { Tabs } from "./Tabs";
import { t, tf } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import "./comparison.css";
import {
  FormationComparison,
  FormationRoster,
  visualMembers,
} from "./FormationComparison";

const SessionContext = createContext<{
  a: SelectionSnapshot | null;
  b: SelectionSnapshot | null;
  members: { a: number | null; b: number | null };
  selectMember: (side: Side, id: number | null) => void;
  formationQuery: PackageQuery;
  setFormationQuery: (q: PackageQuery) => void;
  only: boolean;
  setOnly: (v: boolean) => void;
  active: string;
  setActive: (v: string) => void;
  evaluation: ReturnType<typeof useComparisonEvaluation>;
  setSide: (side: Side, item: SelectionSnapshot | null) => void;
  swap: () => void;
  clear: () => void;
  open: (item: ComparisonItem) => void;
} | null>(null);
function useComparisonEvaluation(
  a: SelectionSnapshot | null,
  b: SelectionSnapshot | null,
  revision: number,
  formationQuery: PackageQuery,
) {
  const input = useMemo(
    () =>
      a || b
        ? {
            a,
            b,
            revision,
            ...(domainOfRecipe((a ?? b)!.recipe) === "FORMATION"
              ? { formation_query: formationQuery }
              : {}),
          }
        : undefined,
    [a, b, revision, formationQuery],
  );
  return useEvaluation(input, comparisonApi.evaluate);
}
export function ComparisonProvider({
  children,
  onNavigate,
  onOpenInBuilder,
  revision,
  drafts,
}: {
  children: ReactNode;
  onNavigate: () => void;
  onOpenInBuilder: (
    recipe: Recipe,
    savedFormation?: { id: number; name: string },
  ) => void;
  revision: number;
  drafts: Drafts;
}) {
  const [a, setA] = useState<SelectionSnapshot | null>(null);
  const [b, setB] = useState<SelectionSnapshot | null>(null);
  const [only, setOnly] = useState(true);
  const [active, setActive] = useState("summary");
  const [picker, setPicker] = useState<Picker>();
  const [candidate, setCandidate] = useState<SelectionSnapshot>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [openItem, setOpenItem] = useState<ComparisonItem>();
  const [openBusy, setOpenBusy] = useState(false);
  const [openError, setOpenError] = useState("");
  const openRequest = useRef(0);
  const savedOrigin =
    openItem?.domain === "FORMATION"
      ? /^SAVED_FORMATION:(\d+)$/.exec(openItem.selection.origin)
      : null;
  function closeOpenDialog() {
    ++openRequest.current;
    setOpenItem(undefined);
    setOpenBusy(false);
    setOpenError("");
  }
  async function openBuilder() {
    if (!openItem?.builder_recipe || openBusy) return;
    if (!savedOrigin) {
      onOpenInBuilder(structuredClone(openItem.builder_recipe));
      closeOpenDialog();
      return;
    }
    const request = ++openRequest.current;
    const id = Number(savedOrigin[1]);
    setOpenBusy(true);
    setOpenError("");
    try {
      const [saved, formation] = await Promise.all([
        savedFormationApi.get(id),
        savedFormationApi.load(id),
      ]);
      if (request !== openRequest.current) return;
      onOpenInBuilder(
        { type: "FORMATION_BUILD", formation },
        { id, name: saved.name },
      );
      closeOpenDialog();
    } catch (err) {
      if (request !== openRequest.current) return;
      setOpenError(errorMessage(err));
      setOpenBusy(false);
    }
  }
  const captureId = useRef(0);
  const restore = useRef<HTMLElement | null>(null);
  const [members, setMembers] = useState<{
    a: number | null;
    b: number | null;
  }>({ a: null, b: null });
  const [formationQuery, setFormationQuery] = useState<PackageQuery>({});
  const evaluation = useComparisonEvaluation(a, b, revision, formationQuery);
  const setSide = (side: Side, item: SelectionSnapshot | null) => {
    setMembers((m) => ({ ...m, [side]: null }));
    if (side === "a") setA(item);
    else setB(item);
  };
  const capture = async (source: ComparisonSource, side?: Side) => {
    // Copy before any await: changing a Builder while IPC is pending cannot change the capture.
    const copied = structuredClone(source);
    const id = ++captureId.current;
    setBusy(true);
    setError("");
    try {
      const next = await comparisonApi.capture(copied);
      if (id !== captureId.current) return;
      setPicker(undefined);
      const current = a ?? b;
      if (
        (current &&
          domainOfRecipe(current.recipe) !== domainOfRecipe(next.recipe)) ||
        (!side && a && b)
      )
        setCandidate(next);
      else setSide(side ?? (a ? "b" : "a"), structuredClone(next));
      onNavigate();
    } catch (e) {
      if (id === captureId.current) setError(errorMessage(e));
    } finally {
      if (id === captureId.current) setBusy(false);
    }
  };
  const incompatible =
    !!candidate &&
    !!(a ?? b) &&
    domainOfRecipe(candidate.recipe) !== domainOfRecipe((a ?? b)!.recipe);
  const actions: Actions = {
    capture: (s, side) => void capture(s, side),
    library: setPicker,
    busy,
  };
  return (
    <ActionsContext.Provider value={actions}>
      <SessionContext.Provider
        value={{
          a,
          b,
          members,
          selectMember: (side, id) => setMembers((m) => ({ ...m, [side]: id })),
          formationQuery,
          setFormationQuery,
          only,
          setOnly,
          active,
          setActive,
          evaluation,
          setSide,
          swap: () => {
            setA(b);
            setB(a);
            setMembers({ a: members.b, b: members.a });
          },
          clear: () => {
            setA(null);
            setB(null);
            setActive("summary");
            setMembers({ a: null, b: null });
          },
          open: setOpenItem,
        }}
      >
        <PlayerTableSession a={a} b={b} revision={revision}>
          {children}
        </PlayerTableSession>
        {error && (
          <div role="alert" className="comparison-error">
            <span>
              {t("cmpCaptureError")}: {error}
            </span>
            <button onClick={() => setError("")}>{t("svDismiss")}</button>
          </div>
        )}
        {picker && (
          <ComparisonPicker
            key={revision}
            picker={picker}
            drafts={drafts}
            currentDomain={
              (a ?? b) ? domainOfRecipe((a ?? b)!.recipe) : undefined
            }
            busy={busy}
            error={error}
            onCancel={() => {
              setPicker(undefined);
              setError("");
              ++captureId.current;
              setBusy(false);
            }}
            onCapture={(s) => void capture(s, picker.side)}
          />
        )}
        {candidate && (
          <Modal
            title={t("Compare")}
            role="dialog"
            onCancel={() => setCandidate(undefined)}
          >
            <p>{t(incompatible ? "cmpOtherDomain" : "cmpOccupied")}</p>
            <div className="modal-actions">
              <button onClick={() => setCandidate(undefined)}>
                {t("svCancel")}
              </button>
              {incompatible ? (
                <button
                  onClick={() => {
                    setMembers({ a: null, b: null });
                    setA(structuredClone(candidate));
                    setB(null);
                    setCandidate(undefined);
                  }}
                >
                  {t("cmpNewPair")}
                </button>
              ) : (
                (["a", "b"] as const).map((side) => (
                  <button
                    key={side}
                    onClick={() => {
                      setSide(side, structuredClone(candidate));
                      setCandidate(undefined);
                    }}
                  >
                    {t("cmpReplace")} {(side === "a" ? a : b)?.name} ·{" "}
                    {sideLabel(side)}
                  </button>
                ))
              )}
            </div>
          </Modal>
        )}
        {openItem && (
          <ConfirmDialog
            title={t("cmpReplaceDraft")}
            body={t(
              savedOrigin ? "cmpOpenSavedFormationBody" : "cmpReplaceDraftBody",
            )}
            confirm={t("cmpOpen")}
            busy={openBusy}
            error={openError}
            restore={restore}
            onCancel={closeOpenDialog}
            onConfirm={() => void openBuilder()}
          />
        )}
      </SessionContext.Provider>
    </ActionsContext.Provider>
  );
}
function sourceText(source: Record<string, unknown>) {
  const domain = source.origin as Exclude<ComparisonDomain, "FORMATION">;
  return [
    categoryOf[domain] ? t(categoryOf[domain]) : "",
    String(source.description ?? ""),
  ]
    .filter(Boolean)
    .join(" · ");
}
const changeKey: Record<
  Change,
  "cmpAdded" | "cmpRemoved" | "cmpModified" | "cmpUnchanged"
> = {
  ADDED: "cmpAdded",
  REMOVED: "cmpRemoved",
  MODIFIED: "cmpModified",
  UNCHANGED: "cmpUnchanged",
};
function OriginalEffectEvidence({
  source,
  labels,
}: {
  source: Record<string, unknown>;
  labels: Record<string, string>;
}) {
  const original = source.original_action as
    { stat_id: string; operation: string; value: number } | undefined;
  if (source.comparison_basis !== "DEFENSIVE_EQUIVALENT" || !original)
    return null;
  return (
    <small>
      {displayLabel(
        labels[original.stat_id] ??
          original.stat_id.replace(/^stat:/, "").replaceAll("_", " "),
      )}{" "}
      ·{" "}
      {quantity(
        original.operation === "REDUCE_PERCENT_POINTS"
          ? -original.value
          : original.value,
        "ADD_PERCENT_POINTS",
        true,
      )}{" "}
      · {String(source.target_label ?? "")}
    </small>
  );
}
function coveragePolicy(coverage: Record<string, unknown>) {
  return (
    Object.entries(coverage)
      .map(
        ([k, v]) =>
          `${k === "natures" ? t("cmpNature") : displayLabel(k)}: ${(Array.isArray(v) ? v : [v]).map((v) => displayLabel(String(v).charAt(0) + String(v).slice(1).toLowerCase())).join(", ")}`,
      )
      .join(" · ") || t("cmpAnyCoverage")
  );
}
function CoverageDetails({
  projection: p,
  names,
}: {
  projection: Projection;
  names: { a: string; b: string };
}) {
  const values = (v: unknown[]) =>
    v
      .map((v) =>
        displayLabel(String(v).charAt(0) + String(v).slice(1).toLowerCase()),
      )
      .join(", ") || "—";
  const policy = coveragePolicy;
  return (
    <section className="comparison-coverage">
      <h4>{t("cmpCoverage")}</h4>
      <div className="comparison-columns">
        <div>
          <b>{names.a}</b>
          {p.coverage.a.map((v, i) => (
            <p key={i}>{policy(v)}</p>
          ))}
        </div>
        <div>
          <b>{names.b}</b>
          {p.coverage.b.map((v, i) => (
            <p key={i}>{policy(v)}</p>
          ))}
        </div>
      </div>
      {p.coverage.axes.map((axis) => (
        <div key={axis.axis}>
          <b>{displayLabel(axis.axis)}</b>
          <dl className="comparison-rule-summary">
            <div>
              <dt>{t("cmpShared")}</dt>
              <dd>{values(axis.shared)}</dd>
            </div>
            <div>
              <dt>{tf("cmpSameOnly", { name: names.a })}</dt>
              <dd>
                {values(axis.a_only)}
                {axis.a_unrestricted && ` · ${t("cmpUnrestricted")}`}
              </dd>
            </div>
            <div>
              <dt>{tf("cmpSameOnly", { name: names.b })}</dt>
              <dd>
                {values(axis.b_only)}
                {axis.b_unrestricted && ` · ${t("cmpUnrestricted")}`}
              </dd>
            </div>
          </dl>
        </div>
      ))}
      {!!p.coverage_included.length && (
        <p>
          {t("cmpIfCoverage")}: {p.coverage_included.map(policy).join(" ∩ ")}
          {p.coverage_excluded.length
            ? `; ${t("cmpExcept")}: ${p.coverage_excluded.map(policy).join(" / ")}`
            : ""}
        </p>
      )}
      <p>{t("cmpProfileHelp")}</p>
    </section>
  );
}
function rankingMetric(selector: Record<string, unknown>) {
  const metric = String(selector.ranking_key ?? "");
  return metric === "CURRENT_HP"
    ? t("cmpCurrentHP")
    : metric === "HP"
      ? "HP"
      : metric === "ATTACK"
        ? t("cmpAttackMetric")
        : metric === "CONTROL_RESISTANCE" || metric === "CC_RESISTANCE"
          ? t("cmpCCMetric")
          : displayLabel(
              metric
                .replace(/^stat:/, "")
                .replaceAll("_", " ")
                .toLowerCase(),
            );
}
function selectedRecipient(selector: Record<string, unknown>) {
  if (selector.selection === "HIGHEST" || selector.selection === "LOWEST")
    return tf("cmpRankedAlly", {
      rank: t(selector.selection === "HIGHEST" ? "cmpHighest" : "cmpLowest"),
      metric: rankingMetric(selector),
    });
  return t(
    selector.selection === "RANDOM" ? "cmpRandomAlly" : "cmpSelectedAlly",
  );
}
function scenarioTitle(p: Projection, names: { a: string; b: string }) {
  if (p.audience === "SELF_ONLY") {
    const conditions = (["a", "b"] as const).flatMap((side) =>
      (p[side === "a" ? "self_a" : "self_b"]?.conditions ?? []).map((c) =>
        tf(c.selected ? "cmpIfSelfSelected" : "cmpBaselineSelfNotSelected", {
          name: names[side],
          recipient: selectedRecipient(c.selector),
        }),
      ),
    );
    if (conditions.length) return [...new Set(conditions)].join(" · ");
    return t("cmpSelf");
  }
  const selected = p.included.filter(
    (s) => s.selection !== "ALL" || s.quantity != null,
  );
  if (selected.length > 1) return t("cmpIfSharedSelection");
  if (selected.length === 1)
    return `${p.audience === "OTHER_RECIPIENTS" ? `${t("cmpOtherRecipients")} · ` : ""}${selectedRecipient(selected[0])}${p.excluded.some((s) => s.selection !== "ALL" || s.quantity != null) ? ` · ${t("cmpOnlyThisSelection")}` : ""}`;
  return `${displayLabel(p.label)}${p.excluded_labels.length ? ` · ${t("cmpExcept")}: ${p.excluded_labels.map((v) => displayLabel(v)).join(" / ")}` : ""}`;
}
function SelfEligibilityLabel({ value }: { value?: SelfEligibility | null }) {
  if (!value) return null;
  return (
    <small className="comparison-self-eligibility">
      <b>
        {t(
          (
            {
              GUARANTEED: "cmpSelfGuaranteed",
              CONFIGURABLE: "cmpSelfConfigurable",
              SCENARIO_DEPENDENT: "cmpSelfScenario",
              IMPOSSIBLE: "cmpSelfImpossible",
              UNKNOWN: "cmpSelfUnknown",
            } as const
          )[value.state],
        )}
      </b>
      {value.natures.length > 0 && value.state === "CONFIGURABLE" && (
        <span>
          {t("cmpCompatibleNatures")}:{" "}
          {value.natures
            .map((n) => displayLabel(n.charAt(0) + n.slice(1).toLowerCase()))
            .join(", ")}
        </span>
      )}
      {value.state === "CONFIGURABLE" && (
        <span>
          {t(
            value.current_eligible
              ? "cmpCurrentNatureCompatible"
              : "cmpNeedsCompatibleNature",
          )}
        </span>
      )}
    </small>
  );
}
function SelfNatureCoverage({
  a,
  b,
  labels,
}: {
  a: ComparisonItem;
  b: ComparisonItem;
  labels: Record<string, string>;
}) {
  if (!(a.self_nature_options?.length || b.self_nature_options?.length))
    return null;
  return (
    <aside className="comparison-self-context">
      <p>{t("cmpOneNature")}</p>
      <details>
        <summary>{t("cmpSelfNatureOptions")}</summary>
        <p>{t("cmpSelfNatureOptionsHelp")}</p>
        <div className="comparison-columns">
          {[a, b].map((item, side) => (
            <section key={side}>
              <h4>{actorName(item)}</h4>
              {item.self_nature_options?.map((option) => (
                <details key={option.nature}>
                  <summary>
                    {displayLabel(
                      option.nature.charAt(0) +
                        option.nature.slice(1).toLowerCase(),
                    )}
                  </summary>
                  {option.contributions.map((c, i) => (
                    <p key={i}>
                      {displayLabel(labels[c.key.stat_id] ?? c.key.stat_id)} ·{" "}
                      {quantity(c.value, c.key.operation)} ·{" "}
                      {t(
                        c.selection_dependent
                          ? "cmpSelectionPotential"
                          : "cmpSelfGuaranteed",
                      )}
                      {c.source.comparison_basis === "DEFENSIVE_EQUIVALENT"
                        ? ` · ${t("cmpEquivalent")}`
                        : ""}
                    </p>
                  ))}
                </details>
              ))}
            </section>
          ))}
        </div>
      </details>
    </aside>
  );
}
export function NumericRows({
  rows,
  labels,
  names = { a: "A", b: "B" },
}: {
  rows: NumericDifference[];
  labels: Record<string, string>;
  names?: { a: string; b: string };
}) {
  if (!rows.some((r) => r.projection))
    return <NumericTable rows={rows} labels={labels} names={names} />;
  const groups = new Map<string, NumericDifference[]>();
  for (const row of rows) {
    const key = JSON.stringify(row.key);
    groups.set(key, [...(groups.get(key) ?? []), row]);
  }
  return (
    <div className="comparison-stat-groups">
      {[...groups.entries()].map(([key, group]) => {
        const equivalent = group.some(
          (r) => r.projection?.has_defensive_equivalent,
        );
        const name = equivalent
          ? t("cmpCCEquivalent")
          : displayLabel(
              labels[group[0].key.stat_id] ??
                group[0].key.stat_id.replace(/^stat:/, "").replaceAll("_", " "),
            );
        const primary = group.filter(
          (r) => r.projection?.audience !== "OTHER_RECIPIENTS",
        );
        const other = primary.length
          ? group.filter((r) => r.projection?.audience === "OTHER_RECIPIENTS")
          : [];
        return (
          <section
            aria-label={name}
            className="comparison-stat-group"
            key={key}
          >
            <header>
              <h4>{name}</h4>
              {group.some(
                (r) => r.projection?.status === "SCENARIO_DEPENDENT",
              ) && (
                <>
                  <span className="tag">{t("cmpScenarioDependent")}</span>
                  <p>{t("cmpScenarioRowsHelp")}</p>
                </>
              )}
            </header>
            <NumericTable
              rows={primary.length ? primary : group}
              labels={labels}
              names={names}
              grouped
            />
            {!!other.length && (
              <details className="comparison-other-recipients">
                <summary>{t("cmpOtherRecipients")}</summary>
                <NumericTable
                  rows={other}
                  labels={labels}
                  names={names}
                  grouped
                />
              </details>
            )}
          </section>
        );
      })}
    </div>
  );
}
function NumericTable({
  rows,
  labels,
  names = { a: "A", b: "B" },
  grouped = false,
}: {
  rows: NumericDifference[];
  labels: Record<string, string>;
  names?: { a: string; b: string };
  grouped?: boolean;
}) {
  const [selected, setSelected] = useState<NumericDifference>();
  return rows.length ? (
    <div className="table-scroll">
      <table className="comparison-stats">
        <thead>
          <tr>
            <th>{t(grouped ? "cmpScenarioRecipient" : "cmpStat")}</th>
            <th>{names.a}</th>
            <th>{names.b}</th>
            <th>{tf("cmpThan", { right: names.b, left: names.a })}</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r, i) => (
            <tr key={i}>
              <th scope="row">
                {!grouped &&
                  displayLabel(
                    labels[r.key.stat_id] ??
                      r.key.stat_id.replace(/^stat:/, "").replaceAll("_", " "),
                  )}
                {r.projection && (
                  <>
                    <small className="comparison-profile-recipient">
                      {scenarioTitle(r.projection, names)}
                    </small>
                    {!!r.projection.coverage_included.length && (
                      <small>
                        {t("cmpIfCoverage")}:{" "}
                        {r.projection.coverage_included
                          .map(coveragePolicy)
                          .join(" ∩ ")}
                        {r.projection.coverage_excluded.length
                          ? `; ${t("cmpExcept")}: ${r.projection.coverage_excluded.map(coveragePolicy).join(" / ")}`
                          : ""}
                      </small>
                    )}
                    {!(
                      grouped && r.projection.status === "SCENARIO_DEPENDENT"
                    ) && (
                      <span className="tag comparison-comparability">
                        {t(
                          (
                            {
                              COMPARABLE: "cmpComparable",
                              DIFFERENT_COVERAGE: "cmpDifferentCoverage",
                              DIFFERENT_DISTRIBUTION:
                                "cmpDifferentDistribution",
                              SCENARIO_DEPENDENT: "cmpScenarioDependent",
                              NOT_COMPARABLE: "cmpNotComparable",
                              UNAVAILABLE: "cmpUnavailable",
                            } as const
                          )[r.projection.status],
                        )}
                      </span>
                    )}
                    {r.projection.coverage.different && (
                      <small>
                        {t(
                          r.projection.coverage.axes.some(
                            (a) =>
                              a.axis === "natures" &&
                              (a.a_only.length > 0 ||
                                a.b_only.length > 0 ||
                                a.a_unrestricted !== a.b_unrestricted),
                          )
                            ? "cmpDifferentNature"
                            : "cmpDifferentCoverage",
                        )}
                      </small>
                    )}
                    {r.projection.coverage.disjoint && (
                      <small className="notice">
                        {t(
                          r.projection.coverage.axes.some(
                            (a) => a.axis === "natures" && !a.shared.length,
                          )
                            ? "cmpNoSharedNature"
                            : "cmpNoSharedCoverage",
                        )}
                      </small>
                    )}
                    {!grouped &&
                      r.projection.status === "SCENARIO_DEPENDENT" && (
                        <small>{t("cmpScenarioHelp")}</small>
                      )}
                  </>
                )}
                <small>
                  {t(
                    r.key.operation === "ADD_FLAT"
                      ? "cmpFlat"
                      : r.key.operation === "ADD_PERCENT_POINTS"
                        ? "cmpPercentAdd"
                        : r.key.operation === "REDUCE_PERCENT_POINTS"
                          ? "cmpPercentReduce"
                          : "cmpMultiplier",
                  )}{" "}
                  ·{" "}
                  {t(
                    r.key.recipient === "SELF"
                      ? "cmpSelf"
                      : r.key.recipient === "WEARER"
                        ? "cmpWearer"
                        : r.key.recipient === "ENEMY"
                          ? "cmpEnemyRecipients"
                          : "cmpFriendlyRecipients",
                  )}
                </small>
                {!r.projection &&
                (r.a.parts[0]?.source.target_label ??
                  r.b.parts[0]?.source.target_label) ? (
                  <small>
                    {String(
                      r.a.parts[0]?.source.target_label ??
                        r.b.parts[0]?.source.target_label,
                    )}
                  </small>
                ) : null}
                {r.key.qualifiers.defensive_equivalence ? (
                  <small>{t("cmpDefensiveEquivalent")}</small>
                ) : null}
                <button
                  type="button"
                  className="cmp-read"
                  aria-haspopup="dialog"
                  onClick={() => setSelected(r)}
                >
                  {t("cmpBreakdown")}
                </button>
                {selected === r && (
                  <Modal
                    role="dialog"
                    title={
                      displayLabel(labels[r.key.stat_id] ?? r.key.stat_id) +
                      " · " +
                      t("cmpBreakdown")
                    }
                    onCancel={() => setSelected(undefined)}
                  >
                    <div className="cmp-context-body">
                      <button onClick={() => setSelected(undefined)}>
                        {t("cmpClosePanel")}
                      </button>
                      {r.projection && (
                        <CoverageDetails
                          projection={r.projection}
                          names={names}
                        />
                      )}
                      {r.projection && (
                        <details>
                          <summary>{t("cmpRules")}</summary>
                          <pre>{JSON.stringify(r.projection, null, 2)}</pre>
                        </details>
                      )}
                      <p>
                        {t("stacking")}: {r.key.stacking_rule ?? t("noData")} ·{" "}
                        {t("cap")}: {r.key.cap_policy ?? t("noData")}
                      </p>
                      <pre>{JSON.stringify(r.key.qualifiers, null, 2)}</pre>
                      <div className="comparison-columns">
                        {(["a", "b"] as const).map((side) => (
                          <div key={side}>
                            <b>{names[side]}</b>
                            {r[side].parts.map((p, j) => (
                              <div key={j}>
                                {sourceText(p.source)} ·{" "}
                                {String(p.source.target_label ?? "")} ·{" "}
                                {quantity(
                                  p.value,
                                  r.key.operation,
                                  r.key.stat_id.startsWith("basis:"),
                                )}
                                {r.key.stat_id.startsWith("basis:") && (
                                  <small>
                                    {String(p.source.comparison_basis)} ·{" "}
                                    {p.source.own === undefined
                                      ? ""
                                      : t(p.source.own ? "fcOwn" : "fcAllies")}
                                  </small>
                                )}
                                {r.key.stat_id.startsWith("basis:") && (
                                  <details>
                                    <summary>{t("cmpDetails")}</summary>
                                    <pre>
                                      {JSON.stringify(p.source, null, 2)}
                                    </pre>
                                  </details>
                                )}
                                <OriginalEffectEvidence
                                  source={p.source}
                                  labels={labels}
                                />
                              </div>
                            ))}
                          </div>
                        ))}
                      </div>
                    </div>
                  </Modal>
                )}
              </th>
              {(["a", "b"] as const).map((side) => (
                <td key={side}>
                  {r.projection &&
                  r[side].value === null &&
                  r[side].parts.length
                    ? r[side].parts
                        .map((p) =>
                          quantity(
                            p.value,
                            r.key.operation,
                            r.key.stat_id.startsWith("basis:"),
                          ),
                        )
                        .join(" ; ")
                    : quantity(
                        r[side].value,
                        r.key.operation,
                        r.key.stat_id.startsWith("basis:"),
                      )}
                  {r.projection?.has_defensive_equivalent && (
                    <small>
                      {t(
                        r[side].parts.some(
                          (p) =>
                            p.source.comparison_basis ===
                            "DEFENSIVE_EQUIVALENT",
                        )
                          ? "cmpEquivalent"
                          : "cmpDirectContribution",
                      )}
                    </small>
                  )}
                  <SelfEligibilityLabel
                    value={r.projection?.[side === "a" ? "self_a" : "self_b"]}
                  />
                  {r[side].state !== "APPLIED" && (
                    <small>
                      {t(
                        r[side].state === "UNKNOWN" &&
                          (r[side].value !== null || r[side].parts.length > 0)
                          ? "cmpNotComparable"
                          : r[side].state === "ABSENT"
                            ? "cmpAbsent"
                            : r[side].state === "UNKNOWN"
                              ? "cmpUnknown"
                              : "cmpUnavailable",
                      )}
                    </small>
                  )}
                </td>
              ))}
              <td
                className="comparison-delta"
                data-direction={
                  r.delta === null || r.delta === 0
                    ? "none"
                    : r.delta > 0
                      ? "up"
                      : "down"
                }
              >
                {r.delta !== null && r.delta !== 0 && (
                  <span aria-hidden="true">{r.delta > 0 ? "↑ " : "↓ "}</span>
                )}
                {quantity(r.delta, r.key.operation, true)}
                {r.reason && (
                  <small>
                    {t(
                      r.reason === "NON_ADDITIVE_CONTRIBUTION"
                        ? "cmpNonAdditive"
                        : r.reason === "KNOWN_SUBTOTAL_BUT_INCOMPLETE"
                          ? "fcIncomplete"
                          : r.reason === "SYMBOLIC_PROJECTION_LIMIT"
                            ? "cmpProjectionLimit"
                            : "cmpInsufficient",
                    )}
                  </small>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  ) : (
    <p>{t("cmpNoRows")}</p>
  );
}
export function SemanticRows({
  rows,
  a,
  b,
  effects = false,
}: {
  rows: SemanticDifference[];
  a: ComparisonItem;
  b: ComparisonItem;
  effects?: boolean;
}) {
  const names = pairNames(a, b);
  return rows.length ? (
    <div className="comparison-differences">
      {rows.map((r, i) => (
        <article
          className="comparison-difference"
          key={
            a.domain === "FORMATION"
              ? `${r.a?.lineage ?? ""}/${r.b?.lineage ?? ""}`
              : i
          }
        >
          <header>
            {(() => {
              const fact = r.b ?? r.a;
              const item = r.b ? b : a;
              const set =
                fact?.source.set_id ??
                (fact?.source.build_source as { set_id?: string } | undefined)
                  ?.set_id;
              const slot = Object.values(item.visual_slots ?? {}).find(
                (s) => s.set_id === set,
              );
              return set && slot ? (
                <Media
                  id={slot.asset_id}
                  name={slot.set_name ?? ""}
                  className="piece-image"
                />
              ) : null;
            })()}
            <span className={`tag comparison-${r.change.toLowerCase()}`}>
              {t(changeKey[r.change])}
            </span>
            {a.domain !== "FORMATION" && (
              <small className="cmp-fact-owner">
                {r.a && r.b ? t("cmpInBoth") : names[r.a ? "a" : "b"]}
              </small>
            )}
            <strong>
              {r.change === "MODIFIED" && r.a?.label !== r.b?.label ? (
                <>
                  {r.a?.label} <span className="muted">→</span> {r.b?.label}
                </>
              ) : (
                (r.b?.label ?? r.a?.label)
              )}
            </strong>
          </header>
          <div className="comparison-effect-glance">
            {(["a", "b"] as const)
              .filter(
                (side) =>
                  r[side] &&
                  (r.change === "MODIFIED" || side === (r.b ? "b" : "a")),
              )
              .map((side) => {
                const f = r[side]!;
                const row = (side === "a" ? a : b).effect_rows[f.lineage]?.[0];
                return (
                  <div key={side}>
                    {r.change === "MODIFIED" && (
                      <span className="comparison-side">{names[side]}</span>
                    )}
                    <span className="muted">
                      {(side === "a" ? a : b).domain === "FORMATION" ? (
                        <FormationProvider
                          source={f.source}
                          item={side === "a" ? a : b}
                        />
                      ) : (
                        sourceText(f.source)
                      )}
                    </span>
                    {f.source.comparison_dimension ===
                      "stat:control_resistance" && (
                      <span className="tag">
                        {t("cmpExplainsCCEquivalent")}
                      </span>
                    )}
                    {!effects && f.semantics?.character_id ? (
                      <span className="tag">
                        {String(f.semantics.awakening_stage)} ·{" "}
                        {displayLabel(String(f.semantics.nature))}
                      </span>
                    ) : null}
                    {effects && (
                      <span className="comparison-badges">
                        {[
                          row?.target,
                          row?.trigger,
                          row?.chance,
                          row?.duration,
                          row?.condition,
                        ]
                          .filter(
                            (v) =>
                              v &&
                              ![
                                "—",
                                "None",
                                "Not specified",
                                "While source is active",
                              ].includes(v),
                          )
                          .map((v, j) => (
                            <span className="tag" key={j}>
                              {displayLabel(v!)}
                            </span>
                          ))}
                      </span>
                    )}
                    {!effects &&
                    f.semantics?.state &&
                    ["ACTIVE", "INCOMPLETE", "BLOCKED", "UNAVAILABLE"].includes(
                      String(f.semantics.state),
                    ) ? (
                      <StatusBadge state={f.semantics.state as "ACTIVE"} />
                    ) : null}
                    {!effects &&
                    f.semantics?.state &&
                    ![
                      "ACTIVE",
                      "INCOMPLETE",
                      "BLOCKED",
                      "UNAVAILABLE",
                    ].includes(String(f.semantics.state)) ? (
                      <span className="tag">
                        {displayLabel(String(f.semantics.state))}
                      </span>
                    ) : null}
                    {!effects &&
                    (f.semantics?.effective_stage ?? f.semantics?.stage) ? (
                      <span className="tag">
                        {String(
                          f.semantics?.effective_stage ?? f.semantics?.stage,
                        )}
                      </span>
                    ) : null}
                  </div>
                );
              })}
          </div>
          <Disclosure className="comparison-disclosure" label={t("cmpDetails")}>
            {!!r.changed_fields.length && (
              <p className="muted">
                {t("cmpChangedFields")}:{" "}
                {r.changed_fields.map((v) => displayLabel(v)).join(", ")}
              </p>
            )}
            <div className="comparison-columns">
              {(["a", "b"] as const).map((side) => {
                const f = r[side];
                return (
                  <section key={side}>
                    <h4>{names[side]}</h4>
                    {f ? (
                      <>
                        <p className="muted">{sourceText(f.source)}</p>
                        {effects ? (
                          <>
                            <dl className="comparison-rule-summary">
                              {[
                                "target",
                                "trigger",
                                "chance",
                                "duration",
                                "condition",
                              ].map((field) => {
                                const row = (side === "a" ? a : b).effect_rows[
                                  f.lineage
                                ]?.[0];
                                const value = row?.[field as "target"];
                                return value && value !== "—" ? (
                                  <div key={field}>
                                    <dt>{t(field as "target")}</dt>
                                    <dd>{value}</dd>
                                  </div>
                                ) : null;
                              })}
                              <div>
                                <dt>{t("cmpTiming")}</dt>
                                <dd>
                                  {displayLabel(
                                    String(
                                      f.semantics?.resolution_timing ?? "",
                                    ),
                                  )}
                                </dd>
                              </div>
                            </dl>
                            {a.domain === "FORMATION" && (
                              <dl className="comparison-rule-summary">
                                {[
                                  "applied_recipients",
                                  "basis_recipients",
                                  "eligible_candidates",
                                ].map((field) => (
                                  <div key={field}>
                                    <dt>
                                      {t(
                                        field === "eligible_candidates"
                                          ? "fcPending"
                                          : "fcRecipients",
                                      )}
                                      {field === "basis_recipients"
                                        ? " · nominal"
                                        : ""}
                                    </dt>
                                    <dd>
                                      {Array.isArray(f.semantics?.[field])
                                        ? (f.semantics[field] as string[])
                                            .map(
                                              (id) =>
                                                visualMembers(
                                                  side === "a" ? a : b,
                                                ).find(
                                                  (m) => m.character_id === id,
                                                )?.name ?? id,
                                            )
                                            .join(", ") || "—"
                                        : "—"}
                                    </dd>
                                  </div>
                                ))}
                              </dl>
                            )}
                            <EffectTable
                              rows={
                                (side === "a" ? a : b).effect_rows[f.lineage] ??
                                []
                              }
                            />
                          </>
                        ) : (
                          <>
                            {a.domain === "FORMATION" ? (
                              <HumanFormationValue value={f.semantics} />
                            ) : (
                              <SemanticValue value={f.semantics} />
                            )}
                            {(side === "a" ? a : b).bonus_rows?.[f.lineage]
                              ?.length ? (
                              <EffectTable
                                rows={
                                  (side === "a" ? a : b).bonus_rows[f.lineage]
                                }
                              />
                            ) : null}
                            {f.source.source_text ? (
                              <p>{String(f.source.source_text)}</p>
                            ) : null}
                          </>
                        )}
                        {!!f.reasons.length && (
                          <p className="notice">
                            {(
                              (side === "a" ? a : b).effect_reasons?.[
                                f.lineage
                              ]?.map((r) => r.explanation) ??
                              f.reasons.map((r) => displayLabel(r))
                            ).join(" · ")}
                          </p>
                        )}
                        {a.domain === "FORMATION" ? (
                          <Technical
                            value={{ rules: f.semantics, provenance: f.source }}
                          />
                        ) : (
                          <details>
                            <summary>{t("cmpRules")}</summary>
                            <pre>
                              {JSON.stringify(
                                { rules: f.semantics, provenance: f.source },
                                null,
                                2,
                              )}
                            </pre>
                          </details>
                        )}
                      </>
                    ) : (
                      <p>—</p>
                    )}
                  </section>
                );
              })}
            </div>
          </Disclosure>
        </article>
      ))}
    </div>
  ) : (
    <p>{t("cmpNoRows")}</p>
  );
}
function SemanticValue({ value }: { value: Record<string, unknown> | null }) {
  if (!value) return <p>—</p>;
  if (typeof value.text === "string") return <p>{value.text}</p>;
  if ("source_text" in value || "display_text" in value)
    return (
      <>
        <p>{String(value.display_text ?? value.source_text ?? "")}</p>
        {Array.isArray(value.editorial_notes) &&
          value.editorial_notes.map((note, i) => (
            <p key={i}>{String((note as { note?: string }).note ?? "")}</p>
          ))}
        {value.display_text &&
        value.source_text &&
        value.display_text !== value.source_text ? (
          <details>
            <summary>{t("source")}</summary>
            <p>{String(value.source_text)}</p>
          </details>
        ) : null}
      </>
    );
  if (value.piece_id)
    return (
      <p>
        {displayLabel(
          String(value.piece_id).split(":").pop()!.replaceAll("_", " "),
        )}{" "}
        · <b>{String(value.stage)}</b>
      </p>
    );
  if (value.type && value.stage)
    return (
      <p>
        <b>{String(value.stage)}</b>
        {value.weapon ? ` · ${String(value.weapon).split("_").pop()}` : ""}
      </p>
    );
  if (value.mechanic_id)
    return (
      <p>
        {displayLabel(String(value.mechanic_id))}
        {value.value !== null ? ` · ${String(value.value)}` : ""}
      </p>
    );
  if (value.character_id)
    return (
      <p>
        {String(value.awakening_stage)} · {displayLabel(String(value.nature))}
        {value.opponent ? (
          <small>{JSON.stringify(value.opponent)}</small>
        ) : null}
      </p>
    );
  if (value.state)
    return (
      <p>
        {displayLabel(String(value.state))} ·{" "}
        {String(value.effective_stage ?? value.stage ?? "")}
        {value.current !== undefined ? (
          <small>{tf("cmpPieceCount", { count: String(value.current) })}</small>
        ) : null}
      </p>
    );
  return <pre>{JSON.stringify(value, null, 2)}</pre>;
}
/** Same hover as the Builder, with presentation data from this captured selection's evaluation. */
function SnapshotPiece({
  item,
  lineage,
  name,
}: {
  item: ComparisonItem;
  lineage: string;
  name?: string;
}) {
  const slot = item.visual_slots?.[lineage];
  const preview = item.piece_previews?.[lineage];
  const title = `${slot?.set_name ?? ""} · ${slot?.name ?? t("cmpEmptySlot")}`;
  const image = (
    <Media id={slot?.asset_id} name={name ?? title} className="piece-image" />
  );
  if (
    !preview ||
    preview.set_id !== slot?.set_id ||
    preview.piece_id !== slot.piece_id ||
    (preview.stage !== slot.stage && preview.stage_label !== slot.stage)
  )
    return image;
  return (
    <DetailsPopover
      label={tf("pvLoadoutLabel", { title })}
      className="preview-trigger"
      panelClassName="builder-preview"
      panelSize={{ width: 440, height: 480 }}
      content={
        <LoadoutPreview
          preview={preview}
          current={{ piece_id: preview.piece_id, stage: preview.stage, title }}
        />
      }
    >
      {image}
    </DetailsPopover>
  );
}
function SnapshotIdentity({
  side,
  capture,
  item,
}: {
  side: Side;
  capture: SelectionSnapshot | null;
  item?: ComparisonItem | null;
}) {
  const session = useContext(SessionContext)!;
  const actions = useContext(ActionsContext)!;
  const base = item?.source_type === "BASE" || !!capture?.catalogue_recipe;
  const profile =
    capture?.recipe.type === "NINJA_BUILD"
      ? capture.recipe.build.profile
      : undefined;
  const name = item?.visual_name ?? capture?.name ?? t("cmpChooseItem");
  const stages = [
    ...new Set(
      Object.values(item?.visual_slots ?? {})
        .map((s) => s.stage)
        .filter(Boolean),
    ),
  ];
  const formation =
    item?.domain === "FORMATION" ||
    (!!capture && domainOfRecipe(capture.recipe) === "FORMATION");
  const position = formation ? side.toUpperCase() : sideLabel(side);
  const source = capture?.origin;
  const sourceLabel =
    source === "LIBRARY"
      ? t("cmpLibraryShort")
      : source === "BUILDER"
        ? t("cmpDraftShort")
        : source?.startsWith("SAVED")
          ? t("cmpSavedShort")
          : source === "GENERATOR"
            ? t("cmpGenerator")
            : source;
  return (
    <article
      aria-label={
        formation
          ? position + " " + t(side === "a" ? "cmpReference" : "cmpAlternative")
          : position + " · " + name
      }
    >
      <div className="comparison-identity">
        {!formation &&
          (!item ||
            item.domain === "NINJA" ||
            !Object.values(item.visual_slots ?? {}).some((s) => s.set_id)) && (
            <Media
              id={item?.asset_id}
              name={name}
              className="portrait comparison-portrait"
            />
          )}
        {item && item.domain !== "NINJA" && item.domain !== "FORMATION" && (
          <div className="comparison-mini-pieces">
            {Object.entries(item.visual_slots ?? {})
              .filter(([, s]) => s.set_id)
              .map(([key]) => (
                <SnapshotPiece key={key} item={item} lineage={key} />
              ))}
          </div>
        )}
        <div>
          <span className="comparison-role">
            {formation
              ? [position, sourceLabel].filter(Boolean).join(" · ")
              : [position, sourceLabel].filter(Boolean).join(" · ")}
          </span>
          <h2>{name}</h2>
          {capture && (
            <div className="comparison-badges">
              {(!base || profile || formation) && (
                <span className="tag">
                  {item?.domain === "FORMATION"
                    ? t("fcTalentsOnly")
                    : t(base ? "cmpBase" : "cmpBuild")}
                </span>
              )}
              {profile && (
                <span className="tag">{profile.awakening_stage}</span>
              )}
              {profile && !base && (
                <span className="tag">
                  {t("cmpNature")}:{" "}
                  {displayLabel(
                    profile.nature.charAt(0) +
                      profile.nature.slice(1).toLowerCase(),
                  )}
                </span>
              )}
              {!profile &&
                stages.map((stage) => (
                  <span className="tag" key={stage}>
                    {stage}
                  </span>
                ))}
            </div>
          )}
          {item && (
            <p
              className={
                base &&
                item.domain !== "NINJA" &&
                !formation &&
                source === "LIBRARY"
                  ? "cmp-sr"
                  : "comparison-completeness"
              }
            >
              {base ? (
                t(item.domain === "NINJA" ? "cmpBaseNinja" : "cmpBaseSelection")
              ) : (
                <>
                  <b>
                    {item.equipped}/{item.total}
                  </b>{" "}
                  ·{" "}
                  {item.domain === "FORMATION"
                    ? t("fcMembersConfigured")
                    : t(
                        item.equipped === item.total
                          ? "cmpCompleteBuild"
                          : "cmpPartialBuild",
                      )}
                </>
              )}
            </p>
          )}
          {item?.domain === "EQUIPMENT" &&
            item.visual_slots?.["EQUIPMENT/WEAPON"]?.name && (
              <small>
                {[
                  item.visual_slots["EQUIPMENT/WEAPON"].name,
                  base ? item.equipped + "/" + item.total : null,
                ]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
            )}
          {capture?.name && capture.name !== name && (
            <small>{capture.name}</small>
          )}
        </div>
      </div>
      {item?.domain === "FORMATION" && (
        <FormationRoster
          item={item}
          selected={session.members[side]}
          onSelect={(id) => {
            session.selectMember(side, id);
            session.setActive("members");
          }}
        />
      )}
      <div className="builder-actions comparison-card-actions">
        <button
          disabled={actions.busy}
          onClick={() =>
            actions.library({
              side,
              domain: capture ? domainOfRecipe(capture.recipe) : undefined,
            })
          }
        >
          {t(capture ? "cmpReplace" : "cmpChooseItem")}{" "}
          <span className="cmp-sr">{position}</span>
        </button>
        {capture && (
          <button
            disabled={actions.busy}
            onClick={() => session.setSide(side, null)}
          >
            {t("cmpClear")} <span className="cmp-sr">{position}</span>
          </button>
        )}
        {item && (
          <button disabled={!item.can_open} onClick={() => session.open(item)}>
            {t("cmpOpen")}
          </button>
        )}
      </div>
      {capture && (
        <details className="comparison-capture-details">
          <summary>{t("cmpDetails")}</summary>
          <p>
            {capture.origin} · {capture.captured_at}
          </p>
          <pre>{JSON.stringify(capture.recipe, null, 2)}</pre>
          {item?.issues.map((issue, i) => (
            <p key={i}>{issue}</p>
          ))}
        </details>
      )}
      {!!item?.issues.length && (
        <p role="status" className="notice">
          {t("cmpIncomplete")}
        </p>
      )}
    </article>
  );
}
function LoadoutChanges({
  rows,
  a,
  b,
}: {
  rows: SemanticDifference[];
  a: ComparisonItem;
  b: ComparisonItem;
}) {
  const names = pairNames(a, b);
  const slots = rows.filter(
    (r) =>
      (r.a ?? r.b)?.lineage.startsWith("EQUIPMENT/") ||
      (r.a ?? r.b)?.lineage.startsWith("ACCESSORY/"),
  );
  const other = rows.filter((r) => !slots.includes(r));
  return (
    <>
      {(["EQUIPMENT", "ACCESSORY"] as const).map((origin) => {
        const group = slots.filter((r) =>
          (r.a ?? r.b)?.lineage.startsWith(`${origin}/`),
        );
        return group.length ? (
          <section className="comparison-loadout-group" key={origin}>
            <h4>{t(categoryOf[origin])}</h4>
            <div className="comparison-slot-grid">
              {group.map((r, i) => {
                const lineage = (r.a ?? r.b)!.lineage;
                return (
                  <article
                    className={`comparison-slot comparison-${r.change.toLowerCase()}`}
                    key={i}
                  >
                    <header>
                      <b>
                        {a.visual_slots?.[lineage]?.slot ??
                          b.visual_slots?.[lineage]?.slot ??
                          displayLabel((r.a ?? r.b)!.label)}
                      </b>
                      <span className="tag">{t(changeKey[r.change])}</span>
                    </header>
                    <div className="comparison-slot-pair">
                      {(["a", "b"] as const).map((side) => {
                        const slot = (side === "a" ? a : b).visual_slots?.[
                          lineage
                        ];
                        return (
                          <div key={side}>
                            <span className="comparison-side">
                              {names[side]}
                            </span>
                            <SnapshotPiece
                              item={side === "a" ? a : b}
                              lineage={lineage}
                              name={slot?.name ?? t("cmpEmptySlot")}
                            />
                            <strong>
                              {slot?.set_id
                                ? (slot.name ?? t("cmpUnavailable"))
                                : t("cmpEmptySlot")}
                            </strong>
                            {slot?.set_name && <small>{slot.set_name}</small>}
                            {slot?.stage && (
                              <span className="tag">{slot.stage}</span>
                            )}
                          </div>
                        );
                      })}
                    </div>
                    <details>
                      <summary>{t("cmpDetails")}</summary>
                      <pre>
                        {JSON.stringify(
                          { a: r.a?.semantics, b: r.b?.semantics },
                          null,
                          2,
                        )}
                      </pre>
                    </details>
                  </article>
                );
              })}
            </div>
          </section>
        ) : null;
      })}
      {!!other.length && <SemanticRows rows={other} a={a} b={b} />}
    </>
  );
}
function ChangesSummary({
  differences,
  a,
  b,
  labels,
}: {
  differences: NonNullable<ComparisonResponse["differences"]>;
  a: ComparisonItem;
  b: ComparisonItem;
  labels: Record<string, string>;
}) {
  const changed = <T extends { change: Change }>(rows: T[]) =>
    rows.filter((r) => r.change !== "UNCHANGED");
  const stats = changed(differences.profiles ?? differences.numeric);
  const statCount = new Set(stats.map((r) => JSON.stringify(r.key))).size;
  const effects = changed([...differences.effects, ...differences.immunities]);
  const components = changed(differences.components);
  const bonuses = changed(differences.bonuses);
  const evidence = changed(differences.documentation);
  return (
    <div className="comparison-changes">
      <SelfNatureCoverage a={a} b={b} labels={labels} />
      <div className="comparison-counts">
        {[
          [statCount, t("cmpStatChanges")],
          [effects.length, t("cmpEffectChanges")],
          [components.length, t("cmpLoadoutChanges")],
          [bonuses.length, t("cmpBonusChanges")],
        ].map(([count, label]) => (
          <div key={label}>
            <strong>{count}</strong>
            <span>{label}</span>
          </div>
        ))}
      </div>
      {![stats, effects, components, bonuses, evidence].some(
        (rows) => rows.length,
      ) && <p className="comparison-no-changes">{t("cmpNoChanges")}</p>}
      {!!stats.length && (
        <section>
          <h3>{t("cmpStatsChanged")}</h3>
          <NumericRows rows={stats} labels={labels} names={pairNames(a, b)} />
        </section>
      )}
      {(["ADDED", "REMOVED", "MODIFIED"] as const).map((change, i) => {
        const rows = effects.filter((r) => r.change === change);
        return rows.length ? (
          <section key={change}>
            <h3>
              {t(
                (
                  [
                    "cmpEffectsGained",
                    "cmpEffectsLost",
                    "cmpEffectsModified",
                  ] as const
                )[i],
              )}
            </h3>
            <SemanticRows rows={rows} a={a} b={b} effects />
          </section>
        ) : null;
      })}
      {!!components.length && (
        <section>
          <h3>{t("cmpLoadoutChanges")}</h3>
          <LoadoutChanges rows={components} a={a} b={b} />
        </section>
      )}
      {!!bonuses.length && (
        <section>
          <h3>{t("cmpBonusChanges")}</h3>
          <SemanticRows rows={bonuses} a={a} b={b} />
        </section>
      )}
      {!!evidence.length && (
        <section>
          <h3>{t("cmpEvidence")}</h3>
          <SemanticRows rows={evidence} a={a} b={b} />
        </section>
      )}
    </div>
  );
}
export function ComparisonView() {
  const session = useContext(SessionContext)!;
  const actions = useContext(ActionsContext)!;
  const { a, b, evaluation } = session;
  const [formationOnly, setFormationOnly] = useState(false);
  const result = evaluation.pending ? undefined : evaluation.result;
  const readerCache = useMemo<ReaderCache>(() => new Map(), [result]);
  const [effectFilter, setEffectFilter] = useState("all");
  const differences = result?.differences;
  const domain = (a ?? b) ? domainOfRecipe((a ?? b)!.recipe) : undefined;
  const only = domain === "FORMATION" ? formationOnly : session.only;
  const setOnly = domain === "FORMATION" ? setFormationOnly : session.setOnly;
  const active = [
    "technical",
    "effects",
    ...(domain === "NINJA" ? ["reader"] : []),
  ].includes(session.active)
    ? session.active
    : "summary";
  const names =
    result?.a && result.b ? pairNames(result.a, result.b) : undefined;
  const [technical, setTechnical] = useState("changes");
  const visible = <T extends { change: Change }>(rows: T[]) =>
    only ? rows.filter((r) => r.change !== "UNCHANGED") : rows;
  const effects = visible(differences?.effects ?? []).filter(
    (r) =>
      effectFilter === "all" ||
      [r.a, r.b].some(
        (f) =>
          f &&
          (effectFilter === "events"
            ? f.semantics?.trigger !== "ALWAYS"
            : effectFilter === "pending"
              ? f.reasons.length > 0
              : f.semantics?.trigger === "ALWAYS" && !f.reasons.length),
      ),
  );
  return (
    <PopoverProvider
      scope={JSON.stringify([a, b, result?.catalogue, evaluation.pending])}
    >
      <section
        className={
          domain === "FORMATION"
            ? "comparison-view comparison-player comparison-formations"
            : "comparison-view comparison-player"
        }
        aria-label={t("Compare")}
      >
        <header className="builder-heading">
          <div>
            <h1>{t("Compare")}</h1>
            {domain === "FORMATION" ? (
              <small>{t("fcFormations")}</small>
            ) : (
              domain && <small>{t(categoryOf[domain])}</small>
            )}
          </div>
          <div className="builder-actions">
            <button disabled={!a || !b || actions.busy} onClick={session.swap}>
              {t("cmpSwap")}
            </button>
            <button
              disabled={actions.busy || (!a && !b)}
              onClick={session.clear}
            >
              {t("cmpClearAll")}
            </button>
          </div>
        </header>
        <div className="comparison-columns comparison-snapshots">
          {(["a", "b"] as const).map((side) => (
            <SnapshotIdentity
              key={side}
              side={side}
              capture={side === "a" ? a : b}
              item={result?.[side]}
            />
          ))}
        </div>
        {evaluation.pending && <p role="status">{t("ebEvaluating")}</p>}
        {evaluation.error && (
          <p role="alert" className="error">
            {evaluation.error}{" "}
            <button onClick={evaluation.retry}>{t("retry")}</button>
          </p>
        )}
        {result && (
          <details className="comparison-revision">
            <summary>
              {t(
                domain === "FORMATION" ? "cmpRevision" : "cmpCatalogueRevision",
              )}
            </summary>
            <p>
              {domain !== "FORMATION" && t("cmpRevision")}
              {result.catalogue.pack_id}@{result.catalogue.pack_version} · r
              {result.catalogue.revision}
            </p>
          </details>
        )}
        {result &&
          [a, b].some(
            (s) =>
              s?.captured_catalogue &&
              JSON.stringify(s.captured_catalogue) !==
                JSON.stringify(result.catalogue),
          ) && (
            <p role="status" className="notice">
              {t("cmpRecalculated")}
            </p>
          )}
        {!a && !b && (
          <section className="cmp-start">
            <h3>{t("cmpChooseMode")}</h3>
            {Object.entries(categoryOf).map(([domain, category]) => (
              <button
                key={domain}
                onClick={() =>
                  actions.library({
                    side: "a",
                    domain: domain as ComparisonDomain,
                  })
                }
              >
                {t(category)}
              </button>
            ))}
            <button
              onClick={() =>
                actions.library({ side: "a", domain: "FORMATION" })
              }
            >
              {t("fcFormations")}
            </button>
          </section>
        )}
        {a && !b && domain === "FORMATION" && (
          <button onClick={() => actions.library({ side: "b" })}>
            {t("cmpSelectB")}
          </button>
        )}
        {differences && result.a && result.b && (
          <>
            {(result.formation ||
              active === "technical" ||
              active === "effects") && (
              <label className="comparison-only">
                <input
                  type="checkbox"
                  checked={only}
                  onChange={(e) => setOnly(e.target.checked)}
                />
                {t("cmpOnly")}
              </label>
            )}
            {result.formation ? (
              <FormationComparison
                result={result}
                only={only}
                active={session.active}
                setActive={session.setActive}
                members={session.members}
                selectMember={session.selectMember}
                query={session.formationQuery}
                setQuery={session.setFormationQuery}
              />
            ) : (
              <Tabs
                label={t("Compare")}
                active={active}
                onActive={session.setActive}
                tabs={[
                  {
                    id: "summary",
                    label: t("cmpSummary"),
                    content: active === "summary" && (
                      <ComparisonOverview
                        player={result.player}
                        recordedGrants={result.recorded_grants}
                        d={differences}
                        a={result.a}
                        b={result.b}
                        labels={result.stat_labels}
                        directions={result.stat_directions}
                        scenario={(r) =>
                          r.projection
                            ? scenarioTitle(r.projection, names!)
                            : displayLabel(r.key.recipient)
                        }
                        onEffects={() => session.setActive("effects")}
                        detail={(row) => (
                          <NumericRows
                            rows={[row]}
                            labels={result.stat_labels}
                            names={names}
                          />
                        )}
                      />
                    ),
                  },
                  ...(domain === "NINJA"
                    ? [
                        {
                          id: "reader",
                          label: t("cmpReader"),
                          content: active === "reader" && (
                            <ComparisonReader
                              a={result.a}
                              b={result.b}
                              cache={readerCache}
                            />
                          ),
                        },
                      ]
                    : []),
                  {
                    id: "effects",
                    label: t("cmpEffects"),
                    content: active === "effects" && (
                      <>
                        <CombatNotes
                          a={result.a}
                          b={result.b}
                          d={differences}
                          full
                        />
                        <label className="comparison-effect-filter">
                          {t("cmpEffects")}
                          <select
                            value={effectFilter}
                            onChange={(e) => setEffectFilter(e.target.value)}
                          >
                            {[
                              ["all", "cmpAll"],
                              ["static", "cmpStatic"],
                              ["pending", "cmpConditional"],
                              ["events", "cmpActions"],
                            ].map(([v, k]) => (
                              <option key={v} value={v}>
                                {t(k as "cmpAll")}
                              </option>
                            ))}
                          </select>
                        </label>
                        {!!visible(differences.immunities).length && (
                          <>
                            <h3>{t("cmpImmunities")}</h3>
                            <SemanticRows
                              rows={visible(differences.immunities)}
                              a={result.a}
                              b={result.b}
                            />
                          </>
                        )}
                        {!!effects.length && (
                          <ComparisonPagination
                            items={effects}
                            reset={effectFilter + only}
                            label={t("cmpEffects")}
                          >
                            {(page) => (
                              <SemanticRows
                                rows={page}
                                a={result.a!}
                                b={result.b!}
                                effects
                              />
                            )}
                          </ComparisonPagination>
                        )}
                        {!!visible(differences.documentation).length && (
                          <>
                            <h3>{t("cmpEvidence")}</h3>
                            <SemanticRows
                              rows={visible(differences.documentation)}
                              a={result.a}
                              b={result.b}
                            />
                          </>
                        )}
                      </>
                    ),
                  },
                  {
                    id: "technical",
                    label: t("cmpTechnical"),
                    content: active === "technical" && (
                      <Tabs
                        label={t("cmpTechnical")}
                        active={technical}
                        onActive={setTechnical}
                        tabs={[
                          {
                            id: "changes",
                            label: t("cmpChanges"),
                            content: (
                              <ChangesSummary
                                differences={differences}
                                a={result.a}
                                b={result.b}
                                labels={result.stat_labels}
                              />
                            ),
                          },
                          {
                            id: "stats",
                            label: t("cmpStats"),
                            content: (
                              <>
                                {differences.profiles && (
                                  <p className="comparison-profile-help">
                                    {t("cmpProfileHelp")}
                                  </p>
                                )}
                                <SelfNatureCoverage
                                  a={result.a}
                                  b={result.b}
                                  labels={result.stat_labels}
                                />
                                <NumericRows
                                  rows={visible(
                                    differences.profiles ?? differences.numeric,
                                  )}
                                  labels={result.stat_labels}
                                  names={names}
                                />
                                {differences.profiles && (
                                  <details className="comparison-received">
                                    <summary>{t("cmpReceivedLedger")}</summary>
                                    <p>{t("cmpReceivedHelp")}</p>
                                    <NumericRows
                                      names={names}
                                      rows={visible(differences.numeric)}
                                      labels={result.stat_labels}
                                    />
                                  </details>
                                )}
                              </>
                            ),
                          },
                          {
                            id: "loadout",
                            label: t("cmpLoadout"),
                            content: (
                              <>
                                {!!visible(differences.components).length && (
                                  <>
                                    <h3>{t("cmpLoadoutChanges")}</h3>
                                    <LoadoutChanges
                                      rows={visible(differences.components)}
                                      a={result.a}
                                      b={result.b}
                                    />
                                  </>
                                )}
                                {!!visible(differences.bonuses).length && (
                                  <>
                                    <h3>{t("cmpBonuses")}</h3>
                                    <SemanticRows
                                      rows={visible(differences.bonuses)}
                                      a={result.a}
                                      b={result.b}
                                    />
                                  </>
                                )}
                              </>
                            ),
                          },
                        ]}
                      />
                    ),
                  },
                ]}
              />
            )}
          </>
        )}
      </section>
    </PopoverProvider>
  );
}
