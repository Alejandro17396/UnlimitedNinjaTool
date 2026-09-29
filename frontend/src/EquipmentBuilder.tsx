import { useEffect, useMemo, useState } from "react";
import {
  equipmentBuilderApi,
  errorMessage,
  type BuildContribution,
  type EquipmentBuild,
  type EquipmentLoadout,
  type EquipmentOption,
  type EquipmentSelection,
  type SlotKey,
} from "./api";
import { CatalogueLibrary, StagePicker } from "./CatalogueLibrary";
import { CollapsibleSection } from "./CollapsibleSection";
import { DataTable, type Column } from "./DataTable";
import { t, tf, type MessageKey } from "./i18n";
import { BonusText } from "./ItemDetailsPopover";
import { LoadoutSlotCard } from "./LoadoutSlotCard";
import { Media } from "./Media";
import { effectColumns } from "./PlayerDetail";
import { Tabs } from "./Tabs";
import { useEvaluation } from "./useEvaluation";

/** Pieces shown per Equipment Library page (2 columns x 3 rows on desktop). */
export const LIBRARY_PAGE_SIZE = 6;

export const emptyLoadout = (): EquipmentLoadout => ({
  weapon: null,
  armor: null,
  headband: null,
  cloak: null,
  boots: null,
  belt: null,
});
const slots: { key: SlotKey; label: MessageKey }[] = [
  { key: "weapon", label: "ebWeapon" },
  { key: "armor", label: "ebArmor" },
  { key: "headband", label: "ebHeadband" },
  { key: "cloak", label: "ebCloak" },
  { key: "boots", label: "ebBoots" },
  { key: "belt", label: "ebBelt" },
];
const slotLabel = (key: SlotKey) => t(slots.find((s) => s.key === key)!.label);
const columns: Column<BuildContribution>[] = [
  { id: "stat", label: t("ebColStat"), value: (r) => r.stat, visible: true },
  {
    id: "value",
    label: t("ebColContribution"),
    value: (r) => r.value,
    visible: true,
  },
  {
    id: "operation",
    label: t("operation"),
    value: (r) => r.operation,
    visible: true,
  },
  { id: "source", label: t("source"), value: (r) => r.source, visible: true },
  { id: "cap", label: t("cap"), value: (r) => r.cap, visible: false },
  {
    id: "stacking",
    label: t("stacking"),
    value: (r) => r.stacking,
    visible: false,
  },
];

/** One real catalogue piece; its recorded stages are variants, not separate entries. */
interface PieceEntry {
  key: string;
  slot: SlotKey;
  title: string;
  kind: string;
  set_name: string;
  asset_id: string | null;
  variants: EquipmentOption[];
}
const slotOf = (o: EquipmentOption) => o.slot.toLowerCase() as SlotKey;
const selectionOf = (o: EquipmentOption): EquipmentSelection => ({
  set_id: o.set_id,
  piece_id: o.piece_id,
  stage: o.stage,
});
const same = (o: EquipmentOption, s: EquipmentSelection | null) =>
  !!s &&
  o.set_id === s.set_id &&
  o.piece_id === s.piece_id &&
  o.stage === s.stage;
// Rust supplies stages already ordered per piece; grouping preserves that order.
function groupPieces(options: EquipmentOption[]): PieceEntry[] {
  const entries = new Map<string, PieceEntry>();
  for (const o of options) {
    const key = `${o.set_id}|${o.piece_id}`;
    const entry = entries.get(key);
    if (entry) entry.variants.push(o);
    else
      entries.set(key, {
        key,
        slot: slotOf(o),
        title: `${o.set_name} ${o.name}`,
        kind: o.name,
        set_name: o.set_name,
        asset_id: o.asset_id,
        variants: [o],
      });
  }
  return [...entries.values()];
}

export function EquipmentBuilder({
  loadout,
  onChange,
}: {
  loadout: EquipmentLoadout;
  onChange: (next: EquipmentLoadout) => void;
}) {
  const [options, setOptions] = useState<EquipmentOption[]>();
  const [optionsError, setOptionsError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const [choosing, setChoosing] = useState<string>();
  useEffect(() => {
    let current = true;
    setOptionsError("");
    setOptions(undefined);
    equipmentBuilderApi
      .options()
      .then((r) => {
        if (current) setOptions(r.pieces);
      })
      .catch((e) => {
        if (current) setOptionsError(errorMessage(e));
      });
    return () => {
      current = false;
    };
  }, [attempt]);
  const evaluation = useEvaluation(
    options ? loadout : undefined,
    equipmentBuilderApi.evaluate,
  );
  const pieces = useMemo(
    () => (options ? groupPieces(options) : []),
    [options],
  );
  const filters = useMemo(
    () => [
      {
        id: "set",
        label: t("ebFilterSet"),
        allLabel: t("ebAllSets"),
        value: (p: PieceEntry) => p.set_name,
      },
      {
        id: "kind",
        label: t("ebFilterKind"),
        allLabel: t("ebAllKinds"),
        value: (p: PieceEntry) => p.kind,
      },
    ],
    [],
  );
  // A slot holds one piece: placing into an occupied slot replaces its content.
  const place = (slot: SlotKey, option: EquipmentOption | null) =>
    onChange({ ...loadout, [slot]: option ? selectionOf(option) : null });
  const equippedOption = (slot: SlotKey) =>
    options?.find((o) => same(o, loadout[slot]));
  const equippedCount = Object.values(loadout).filter(Boolean).length;
  const error = optionsError || evaluation.error;
  const result = evaluation.result;
  return (
    <section className="equipment-builder" aria-label={t("EquipmentBuilder")}>
      <header className="builder-heading">
        <div>
          <span className="eyebrow">{t("ebEyebrow")}</span>
          <h1>{t("EquipmentBuilder")}</h1>
          <p className="muted">{t("ebIntro")}</p>
        </div>
        <button onClick={() => onChange(emptyLoadout())}>
          {t("ebClearAll")}
        </button>
      </header>
      <p className="notice">{t("ebNotice")}</p>
      {error && (
        <div role="alert" className="error">
          {error}{" "}
          <button
            onClick={() => {
              if (optionsError) setAttempt((a) => a + 1);
              else evaluation.retry();
            }}
          >
            {t("retry")}
          </button>
        </div>
      )}
      {!options && !error && <p role="status">{t("ebLoading")}</p>}
      {options && (
        <>
          <CatalogueLibrary
            label={t("ebLibrary")}
            items={pieces}
            itemKey={(p) => p.key}
            searchText={(p) => `${p.title} ${slotLabel(p.slot)}`}
            searchPlaceholder={t("ebSearchPlaceholder")}
            filters={filters}
            pageSize={LIBRARY_PAGE_SIZE}
            renderItem={(p) => {
              const occupied = loadout[p.slot];
              const equipped = p.variants.find((o) => same(o, occupied));
              const stages = p.variants.map((o) => o.stage);
              const action = t(occupied ? "libReplace" : "libAdd");
              return (
                <article className="library-card">
                  <Media
                    id={p.asset_id}
                    name={p.title}
                    className="piece-image"
                  />
                  <div className="library-card-body">
                    <strong>{p.title}</strong>
                    <span className="muted">
                      {slotLabel(p.slot)} · {stages.join(" / ")}
                    </span>
                    {equipped && (
                      <span className="tag">
                        {tf("libEquipped", { stage: equipped.stage })}
                      </span>
                    )}
                  </div>
                  <button
                    aria-label={tf("libAction", { action, title: p.title })}
                    aria-expanded={
                      stages.length > 1 ? choosing === p.key : undefined
                    }
                    onClick={() => {
                      if (stages.length === 1) {
                        place(p.slot, p.variants[0]);
                        setChoosing(undefined);
                      } else setChoosing(p.key);
                    }}
                  >
                    {action}
                  </button>
                  {choosing === p.key && (
                    <StagePicker
                      title={p.title}
                      stages={stages}
                      onCancel={() => setChoosing(undefined)}
                      onPick={(stage) => {
                        place(
                          p.slot,
                          p.variants.find((o) => o.stage === stage) ?? null,
                        );
                        setChoosing(undefined);
                      }}
                    />
                  )}
                </article>
              );
            }}
          />
          <CollapsibleSection
            className="current-loadout"
            label={t("ebLoadout")}
            summary={tf("ebEquippedCount", { count: equippedCount })}
          >
            <div className="loadout-slots">
              {slots.map(({ key }) => {
                const option = equippedOption(key);
                const variants = option
                  ? options.filter(
                      (o) =>
                        o.set_id === option.set_id &&
                        o.piece_id === option.piece_id,
                    )
                  : [];
                return (
                  <LoadoutSlotCard
                    key={key}
                    label={slotLabel(key)}
                    piece={
                      option && {
                        title: `${option.set_name} ${option.name}`,
                        imageId: option.asset_id,
                        stage: option.stage,
                        stages: variants.map((o) => o.stage),
                        stats: option.stats,
                      }
                    }
                    onStage={(stage) =>
                      place(
                        key,
                        variants.find((o) => o.stage === stage) ?? null,
                      )
                    }
                    onRemove={() => place(key, null)}
                  />
                );
              })}
            </div>
          </CollapsibleSection>
          <section
            className="builder-results"
            aria-label={t("ebResults")}
            aria-busy={evaluation.pending}
          >
            {!result && !error && <p role="status">{t("ebEvaluating")}</p>}
            {result && <Results result={result} stale={evaluation.pending} />}
          </section>
        </>
      )}
    </section>
  );
}

/** The contributions Rust aggregated into one summary row, taken from the existing ledger. */
function Breakdown({
  row,
  result,
}: {
  row: BuildContribution;
  result: EquipmentBuild;
}) {
  const indices = result.raw.summary?.[Number(row.id)]?.ledger_indices;
  const parts = (indices ?? []).flatMap((i) => result.ledger[i] ?? []);
  if (!parts.length) return <p className="muted">{t("ebBreakdownMissing")}</p>;
  return (
    <div className="breakdown">
      <h4>{t("ebBreakdown")}</h4>
      <ul>
        {parts.map((c) => (
          <li key={c.id}>
            <span>{c.source}</span>
            <b>{c.value}</b>
          </li>
        ))}
      </ul>
    </div>
  );
}

function Results({
  result,
  stale,
}: {
  result: EquipmentBuild;
  stale: boolean;
}) {
  const technical = useMemo(
    () => JSON.stringify(result.raw, null, 2),
    [result.raw],
  );
  return (
    <div className={stale ? "results stale" : "results"}>
      <p role="status" className="tag">
        {tf("ebEquippedCount", { count: result.equipped.length })} ·{" "}
        {result.complete ? t("ebComplete") : t("ebIncomplete")}
      </p>
      <Tabs
        label={t("ebViews")}
        tabs={[
          {
            id: "bonuses",
            label: t("ebTabBonuses"),
            badge: result.active_bonuses.length,
            content: (
              <>
                {!result.active_bonuses.length && (
                  <p className="muted">{t("ebBonusEmpty")}</p>
                )}
                {result.active_bonuses.map((b) => (
                  <article
                    className="bonus-card"
                    key={`${b.set_id}/${b.threshold}`}
                  >
                    <h3>
                      {tf("ebBonusTitle", {
                        set: b.set_name,
                        threshold: b.threshold,
                      })}{" "}
                      <span className="tag">{b.text.stage}</span>
                    </h3>
                    <small>{tf("ebSupport", { support: b.support })}</small>
                    <BonusText bonus={b.text} />
                  </article>
                ))}
              </>
            ),
          },
          {
            id: "summary",
            label: t("ebTabSummary"),
            badge: result.summary.length,
            content: (
              <>
                <p className="muted">{t("ebSummaryHint")}</p>
                <DataTable
                  rows={result.summary}
                  columns={columns}
                  rowId={(r) => r.id}
                  expand={(row) => <Breakdown row={row} result={result} />}
                />
              </>
            ),
          },
          {
            id: "conditional",
            label: t("ebTabConditional"),
            badge: result.conditional_effects.length,
            content: (
              <>
                <p className="muted">{t("ebConditionalHint")}</p>
                {!result.conditional_effects.length && (
                  <p>{t("ebNoneGranted")}</p>
                )}
                {result.conditional_effects.map((e) => (
                  <article className="bonus-card" key={e.id}>
                    <h3>{e.source}</h3>
                    <p>
                      {tf("ebSupportTiming", {
                        support: e.support,
                        timing: e.timing,
                      })}
                    </p>
                    <DataTable
                      rows={e.rows}
                      columns={effectColumns.map((c) => ({
                        ...c,
                        visible:
                          c.visible || c.id === "chance" || c.id === "duration",
                      }))}
                      rowId={(r) => r.id}
                    />
                    <details>
                      <summary>{t("ebWhyNot")}</summary>
                      <code>{e.reason}</code>
                    </details>
                  </article>
                ))}
              </>
            ),
          },
          {
            id: "ledger",
            label: t("ebTabLedger"),
            badge: result.ledger.length,
            content: (
              <DataTable
                rows={result.ledger}
                columns={columns}
                rowId={(r) => r.id}
              />
            ),
          },
          {
            id: "technical",
            label: t("ebTabTechnical"),
            content: (
              <>
                <h3>{t("ebTechnicalTitle")}</h3>
                <pre>{technical}</pre>
              </>
            ),
          },
        ]}
      />
    </div>
  );
}
