import { BuilderReadout } from "./BuilderReadout";
import { BuilderCatalogue } from "./BuilderCatalogue";
import { useMemo, useState, type ReactNode } from "react";
import {
  equipmentBuilderApi,
  savedEquipmentApi,
  type EquipmentBuild,
  type EquipmentLoadout,
  type EquipmentOption,
  type EquipmentOptions,
  type PiecePreview,
  type SemanticSetMatch,
  type SlotKey,
  type WeaponRule,
} from "./api";
import { AddToCollectionButton } from "./AddToCollection";
import { BuilderActions } from "./BuilderActions";
import { BuildResultTabs } from "./BuildResults";
import { CatalogueLibrary, StagePicker } from "./CatalogueLibrary";
import { CollapsibleSection } from "./CollapsibleSection";
import { t, tf, useLocale, type MessageKey } from "./i18n";
import { BonusText, DetailsPopover } from "./ItemDetailsPopover";
import { LoadoutSlotCard } from "./LoadoutSlotCard";
import { Media } from "./Media";
import { LibraryPreview, LoadoutPreview, bonusesFor } from "./PiecePreview";
import { PopoverProvider } from "./PopoverProvider";
import { sameSelection, selectionOf } from "./selections";
import {
  AdvancedFiltersButton,
  AdvancedFiltersDrawer,
  MatchBadge,
  SemanticSummary,
  useSemanticFilter,
} from "./SemanticFilters";
import { useBuilderOptions } from "./useBuilderOptions";
import { useEvaluation } from "./useEvaluation";
import { CompareButton } from "./Comparison";
import { EquipSet } from "./EquipSet";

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

/**
 * The Library preview opens on the lowest registered stage that satisfies the active filters, so
 * what it shows agrees with the `MATCH` tag. Stages come in registration order and Rust decided
 * which of them matched; with no match the preview keeps its default.
 */
function firstMatchingStage(
  stages: string[],
  match: SemanticSetMatch | undefined,
): string | undefined {
  return match && stages.find((s) => match.stages.some((m) => m.stage === s));
}

/**
 * The Equipment editor: Advanced Filters, Library and Current Loadout over a controlled loadout.
 * It is the body that both the standalone builder and the Ninja Builder mount; it holds only UI
 * state (search, filters, pages, the stage chooser) and never evaluates anything itself.
 *
 * `previews` are the engine's contextual previews of the equipped pieces. `weaponRules` exist
 * only inside a Ninja Build: a weapon Rust calls incompatible stays visible and labelled, and
 * cannot be added or replaced by hand.
 */
export function EquipmentEditor({
  data,
  loadout,
  onChange,
  previews,
  weaponRules,
  actions,
  compact = false,
  formationRack = false,
}: {
  data: EquipmentOptions;
  loadout: EquipmentLoadout;
  onChange: (next: EquipmentLoadout) => void;
  previews?: PiecePreview[];
  weaponRules?: WeaponRule[];
  /** Toolbar shown above the editor (the standalone builder puts these in its header). */
  actions?: ReactNode;
  compact?: boolean;
  formationRack?: boolean;
}) {
  const spanish = useLocale() === "es";
  const [editing, setEditing] = useState(false);
  const options = data.pieces;
  const sets = data.sets ?? [];
  const [bySet, setBySet] = useState(true);
  const [choosing, setChoosing] = useState<string>();
  const semantic = useSemanticFilter(data.semantic, equipmentBuilderApi.filter);
  const pieces = useMemo(() => groupPieces(options), [options]);
  const filters = useMemo(
    () => [
      {
        id: "set",
        get label() {
          return t("ebFilterSet");
        },
        get allLabel() {
          return t("ebAllSets");
        },
        value: (p: PieceEntry) => p.set_name,
      },
      {
        id: "kind",
        get label() {
          return t("ebFilterKind");
        },
        get allLabel() {
          return t("ebAllKinds");
        },
        value: (p: PieceEntry) => p.kind,
      },
    ],
    [],
  );
  const ruleFor = (kind: string | null) =>
    kind ? weaponRules?.find((r) => r.kind === kind) : undefined;
  const blocked = (option: EquipmentOption) =>
    option.slot === "WEAPON" &&
    ruleFor(option.weapon_kind)?.compatibility === "INCOMPATIBLE";
  // A slot holds one piece: placing into an occupied slot replaces its content.
  const place = (slot: SlotKey, option: EquipmentOption | null) => {
    if (option && blocked(option)) return;
    onChange({ ...loadout, [slot]: option ? selectionOf(option) : null });
  };
  const equippedOption = (slot: SlotKey) =>
    options.find((o) => sameSelection(o, loadout[slot]));
  const equippedCount = Object.values(loadout).filter(Boolean).length;
  const rack = (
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
                  o.set_id === option.set_id && o.piece_id === option.piece_id,
              )
            : [];
          const rule =
            option && blocked(option) ? ruleFor(option.weapon_kind) : undefined;
          return (
            <LoadoutSlotCard
              thumbnailOnly={formationRack && editing}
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
              warning={rule?.reason ?? undefined}
              onStage={(stage) =>
                place(key, variants.find((o) => o.stage === stage) ?? null)
              }
              onRemove={() => place(key, null)}
              preview={
                option && (
                  <LoadoutPreview
                    preview={previews?.find(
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
  );
  if (compact && bySet)
    return (
      <>
        {(formationRack || actions) && (
          <div className="editor-toolbar">
            {formationRack && (
              <button
                className="primary fr-edit"
                aria-expanded={editing}
                onClick={() => setEditing(!editing)}
              >
                {editing
                  ? spanish
                    ? "Ver lo equipado"
                    : "View equipped pieces"
                  : spanish
                    ? "Equipar o cambiar piezas"
                    : "Equip or change pieces"}
              </button>
            )}
            {actions}
          </div>
        )}
        <AdvancedFiltersDrawer filter={semantic} />

        <div
          className={formationRack ? "wb-workspace fr-rack" : "wb-workspace"}
        >
          {formationRack && editing ? (
            <div className="formation-equipped-strip">{rack}</div>
          ) : (
            rack
          )}
          {(!formationRack || editing) && (
            <BuilderCatalogue
              browsePieces={() => setBySet(false)}
              options={options}
              sets={sets}
              loadout={loadout}
              onChange={onChange}
              labelSlot={slotLabel}
              blocked={blocked}
              fullWeaponAllowed={(o) =>
                !weaponRules ||
                ruleFor(o.weapon_kind)?.compatibility === "COMPATIBLE"
              }
              allows={(o) => semantic.allows(o.set_id)}
              matchStage={(stages, id) =>
                firstMatchingStage(stages, semantic.matchFor(id))
              }
              matchBadge={(o) => {
                const m = semantic.matchFor(o.set_id);
                return (
                  m && (
                    <MatchBadge
                      filter={semantic}
                      match={m}
                      title={o.set_name}
                    />
                  )
                );
              }}
              toolbar={
                <AdvancedFiltersButton
                  filter={semantic}
                  count={semantic.applied?.criteria.length ?? 0}
                />
              }
              filterSummary={(visible) => (
                <SemanticSummary filter={semantic} visible={visible} />
              )}
            />
          )}
        </div>
      </>
    );
  return (
    <>
      {actions && <div className="editor-toolbar">{actions}</div>}
      <AdvancedFiltersDrawer filter={semantic} />
      {compact && (
        <button className="wb-mode" onClick={() => setBySet(true)}>
          {t("wbBrowseSet")}
        </button>
      )}
      <CatalogueLibrary
        label={t("ebLibrary")}
        items={pieces}
        itemKey={(p) => p.key}
        searchText={(p) => `${p.title} ${slotLabel(p.slot)}`}
        searchPlaceholder={t("ebSearchPlaceholder")}
        filters={filters}
        pageSize={LIBRARY_PAGE_SIZE}
        matchedAction={(matches) => (
          <EquipSet
            loadout={loadout}
            onChange={onChange}
            options={options.filter(
              (o) =>
                o.slot !== "WEAPON" ||
                !weaponRules ||
                ruleFor(o.weapon_kind)?.compatibility === "COMPATIBLE",
            )}
            matches={matches.map((p) => p.variants[0].set_id)}
          />
        )}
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
          const equipped = p.variants.find((o) => sameSelection(o, occupied));
          const stages = p.variants.map((o) => o.stage);
          const action = t(occupied ? "libReplace" : "libAdd");
          const rule = blocked(p.variants[0])
            ? ruleFor(p.variants[0].weapon_kind)
            : undefined;
          const reasonId = `reason-${p.key}`;
          return (
            <article
              className={rule ? "library-card incompatible" : "library-card"}
            >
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
                    initialStage={firstMatchingStage(stages, match)}
                  />
                }
              >
                <Media id={p.asset_id} name={p.title} className="piece-image" />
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
                {rule && (
                  <>
                    <span className="tag warning-tag">
                      {t("nbIncompatible")}
                    </span>
                    <small id={reasonId} className="muted">
                      {rule.reason}
                    </small>
                  </>
                )}
                {match && (
                  <MatchBadge filter={semantic} match={match} title={p.title} />
                )}
                <AddToCollectionButton
                  domain="EQUIPMENT"
                  contentId={p.variants[0].set_id}
                  name={p.set_name}
                />
              </div>
              <button
                aria-label={tf("libAction", { action, title: p.title })}
                aria-describedby={rule ? reasonId : undefined}
                aria-expanded={
                  stages.length > 1 && !rule ? choosing === p.key : undefined
                }
                disabled={!!rule}
                onClick={() => {
                  if (stages.length === 1) {
                    place(p.slot, p.variants[0]);
                    setChoosing(undefined);
                  } else setChoosing(p.key);
                }}
              >
                {action}
              </button>
              {choosing === p.key && !rule && (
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
      {rack}
    </>
  );
}

/** The editor with its own Library data, for hosts that have no other use for the options. */
export function EquipmentPane(props: {
  loadout: EquipmentLoadout;
  onChange: (next: EquipmentLoadout) => void;
  previews?: PiecePreview[];
  weaponRules?: WeaponRule[];
  actions?: ReactNode;
  compact?: boolean;
}) {
  const options = useBuilderOptions(equipmentBuilderApi.options);
  if (options.error)
    return (
      <div role="alert" className="error">
        {options.error} <button onClick={options.retry}>{t("retry")}</button>
      </div>
    );
  if (!options.data) return <p role="status">{t("ebLoading")}</p>;
  return <EquipmentEditor data={options.data} {...props} />;
}

export function EquipmentBuilder({
  loadout,
  onChange,
}: {
  loadout: EquipmentLoadout;
  onChange: (next: EquipmentLoadout) => void;
}) {
  const options = useBuilderOptions(equipmentBuilderApi.options);
  const evaluation = useEvaluation(
    options.data ? loadout : undefined,
    equipmentBuilderApi.evaluate,
  );
  const error = options.error || evaluation.error;
  const result = evaluation.result;
  return (
    <PopoverProvider scope="equipment-builder">
      <section
        className="equipment-builder wb-builder"
        aria-label={t("EquipmentBuilder")}
      >
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("ebEyebrow")}</span>
            <h1>{t("EquipmentBuilder")}</h1>
            <p className="muted">{t("ebIntro")}</p>
            <CompareButton recipe={{ type: "EQUIPMENT_BUILD", loadout }} />
          </div>
          <BuilderActions
            comparison={{
              current: evaluation.pending ? undefined : result,
              evaluate: equipmentBuilderApi.evaluate,
            }}
            kind="equipment"
            api={savedEquipmentApi}
            loadout={loadout}
            onChange={onChange}
            empty={emptyLoadout}
          />
        </header>

        {error && (
          <div role="alert" className="error">
            {error}{" "}
            <button
              onClick={() => {
                if (options.error) options.retry();
                else evaluation.retry();
              }}
            >
              {t("retry")}
            </button>
          </div>
        )}
        {!options.data && !error && <p role="status">{t("ebLoading")}</p>}
        {options.data && (
          <>
            <EquipmentEditor
              compact
              data={options.data}
              loadout={loadout}
              onChange={onChange}
              previews={result?.previews}
            />
            <section
              className="builder-results"
              aria-label={t("ebResults")}
              aria-busy={evaluation.pending}
            >
              {!result && !error && <p role="status">{t("ebEvaluating")}</p>}
              {result && (
                <BuilderReadout result={result}>
                  <Results result={result} stale={evaluation.pending} />
                </BuilderReadout>
              )}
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
