import { useEffect, useMemo, useState } from "react";
import {
  equipmentBuilderApi,
  errorMessage,
  savedEquipmentApi,
  type EquipmentBuild,
  type EquipmentLoadout,
  type EquipmentOption,
  type EquipmentSelection,
  type SemanticOptions,
  type SetPreview,
  type SlotKey,
} from "./api";
import { BuildResultTabs } from "./BuildResults";
import { CatalogueLibrary, StagePicker } from "./CatalogueLibrary";
import { CollapsibleSection } from "./CollapsibleSection";
import { t, tf, type MessageKey } from "./i18n";
import { BonusText, DetailsPopover } from "./ItemDetailsPopover";
import { LoadoutSlotCard } from "./LoadoutSlotCard";
import { Media } from "./Media";
import { LibraryPreview, LoadoutPreview, bonusesFor } from "./PiecePreview";
import { PopoverProvider } from "./PopoverProvider";
import { SavedLoadoutsControls } from "./SavedLoadouts";
import {
  AdvancedFiltersButton,
  AdvancedFiltersDrawer,
  MatchBadge,
  SemanticSummary,
  useSemanticFilter,
} from "./SemanticFilters";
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
  const [sets, setSets] = useState<SetPreview[]>([]);
  const [semanticOptions, setSemanticOptions] = useState<SemanticOptions>();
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
        if (current) {
          setOptions(r.pieces);
          setSets(r.sets ?? []);
          setSemanticOptions(r.semantic);
        }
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
  const semantic = useSemanticFilter(
    semanticOptions,
    equipmentBuilderApi.filter,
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
    <PopoverProvider scope="equipment-builder">
      <section className="equipment-builder" aria-label={t("EquipmentBuilder")}>
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("ebEyebrow")}</span>
            <h1>{t("EquipmentBuilder")}</h1>
            <p className="muted">{t("ebIntro")}</p>
          </div>
          <div className="builder-actions">
            <SavedLoadoutsControls
              kind="equipment"
              api={savedEquipmentApi}
              loadout={loadout}
              onApply={onChange}
            />
            <button onClick={() => onChange(emptyLoadout())}>
              {t("ebClearAll")}
            </button>
          </div>
        </header>
        <p className="notice">{t("ebNotice")}</p>
        <AdvancedFiltersDrawer filter={semantic} />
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
              toolbarExtra={
                <AdvancedFiltersButton
                  filter={semantic}
                  count={semantic.applied?.criteria.length ?? 0}
                />
              }
              prefilter={(p) => semantic.allows(p.variants[0].set_id)}
              belowControls={(visible) => (
                <SemanticSummary filter={semantic} visible={visible} />
              )}
              renderItem={(p) => {
                const occupied = loadout[p.slot];
                const match = semantic.matchFor(p.variants[0].set_id);
                const equipped = p.variants.find((o) => same(o, occupied));
                const stages = p.variants.map((o) => o.stage);
                const action = t(occupied ? "libReplace" : "libAdd");
                return (
                  <article className="library-card">
                    <DetailsPopover
                      label={tf("pvLibraryLabel", { title: p.title })}
                      className="preview-trigger"
                      panelClassName="builder-preview"
                      panelSize={{ width: 440, height: 480 }}
                      content={
                        <LibraryPreview
                          title={p.title}
                          setName={p.set_name}
                          kindLabel={t("pvType")}
                          kind={p.kind}
                          variants={p.variants.map((o) => ({
                            stage: o.stage,
                            stageLabel: o.stage,
                            stats: o.stats,
                          }))}
                          bonusesAt={(stage) =>
                            bonusesFor(sets, p.variants[0].set_id, stage)
                          }
                        />
                      }
                    >
                      <Media
                        id={p.asset_id}
                        name={p.title}
                        className="piece-image"
                      />
                    </DetailsPopover>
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
                      {match && (
                        <MatchBadge
                          filter={semantic}
                          match={match}
                          title={p.title}
                        />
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
                      preview={
                        option && (
                          <LoadoutPreview
                            preview={result?.previews?.find(
                              (pv) => pv.slot === key.toUpperCase(),
                            )}
                            current={{
                              piece_id: option.piece_id,
                              stage: option.stage,
                              title: `${option.set_name} ${option.name}`,
                            }}
                          />
                        )
                      }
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
    </PopoverProvider>
  );
}

function Results({
  result,
  stale,
}: {
  result: EquipmentBuild;
  stale: boolean;
}) {
  return (
    <div className={stale ? "results stale" : "results"}>
      <p role="status" className="tag">
        {tf("ebEquippedCount", { count: result.equipped.length })} ·{" "}
        {result.complete ? t("ebComplete") : t("ebIncomplete")}
      </p>
      <BuildResultTabs
        result={result}
        bonuses={{
          count: result.active_bonuses.length,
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
        }}
      />
    </div>
  );
}
