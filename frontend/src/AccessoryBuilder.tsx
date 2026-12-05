import { BuilderReadout } from "./BuilderReadout";
import { BuilderCatalogue } from "./BuilderCatalogue";
import { useMemo, useState, type ReactNode } from "react";
import {
  accessoryBuilderApi,
  savedAccessoryApi,
  type AccessoryBuild,
  type AccessoryLoadout,
  type AccessoryOption,
  type AccessoryOptions,
  type AccessorySlotKey,
  type BonusStatus,
  type PiecePreview,
} from "./api";
import { AddToCollectionButton } from "./AddToCollection";
import { BuilderActions } from "./BuilderActions";
import { BuildResultTabs } from "./BuildResults";
import { CatalogueLibrary, StagePicker } from "./CatalogueLibrary";
import { EquipSet } from "./EquipSet";
import { CollapsibleSection } from "./CollapsibleSection";
import { t, tf, useLocale, type MessageKey } from "./i18n";
import { BonusText, DetailsPopover } from "./ItemDetailsPopover";
import { LoadoutSlotCard } from "./LoadoutSlotCard";
import { Media } from "./Media";
import { LibraryPreview, LoadoutPreview, bonusesFor } from "./PiecePreview";
import { PopoverProvider } from "./PopoverProvider";
import { sameSelection, selectionOf } from "./selections";
import {
  AccessoryFilterSummary,
  AccessoryFiltersDrawer,
  PieceMatchBadges,
  useAccessoryFilter,
} from "./AccessoryFilters";
import { AdvancedFiltersButton } from "./SemanticFilters";
import { useBuilderOptions } from "./useBuilderOptions";
import { useEvaluation } from "./useEvaluation";
import { CompareButton } from "./Comparison";

/** Pieces shown per Accessory Library page (2 columns x 3 rows on desktop). */
export const ACCESSORY_PAGE_SIZE = 6;

export const emptyAccessoryLoadout = (): AccessoryLoadout => ({
  headband: null,
  necklace: null,
  pendant: null,
  amulet: null,
  bangle: null,
  bracelet: null,
  gloves: null,
  ring: null,
});
const slotLabels: Record<AccessorySlotKey, MessageKey> = {
  headband: "abSlotHeadband",
  necklace: "abSlotNecklace",
  pendant: "abSlotPendant",
  amulet: "abSlotAmulet",
  bangle: "abSlotBangle",
  bracelet: "abSlotBracelet",
  gloves: "abSlotGloves",
  ring: "abSlotRing",
};
const slotLabel = (key: AccessorySlotKey) => t(slotLabels[key]);
/** Presentation order of the four pairs; which slots form a pair is decided by Rust. */
const families: {
  code: string;
  label: MessageKey;
  slots: [AccessorySlotKey, AccessorySlotKey];
}[] = [
  { code: "FORCE", label: "abFamilyForce", slots: ["headband", "necklace"] },
  { code: "CHAKRA", label: "abFamilyChakra", slots: ["pendant", "amulet"] },
  { code: "AGILITY", label: "abFamilyAgility", slots: ["bangle", "bracelet"] },
  { code: "POWER", label: "abFamilyPower", slots: ["gloves", "ring"] },
];
const familyLabel = (code: string | null) => {
  const family = families.find((f) => f.code === code);
  return family ? t(family.label) : (code ?? "");
};

/** One real catalogue piece; its recorded stages are variants, not separate entries. */
interface PieceEntry {
  key: string;
  slot: AccessorySlotKey;
  title: string;
  set_name: string;
  asset_id: string | null;
  variants: AccessoryOption[];
}
const slotOf = (o: AccessoryOption) => o.slot.toLowerCase() as AccessorySlotKey;
// Rust supplies stages already ordered per piece; grouping preserves that order.
function groupPieces(options: AccessoryOption[]): PieceEntry[] {
  const entries = new Map<string, PieceEntry>();
  for (const o of options) {
    const key = `${o.set_id}|${o.piece_id}`;
    const entry = entries.get(key);
    if (entry) entry.variants.push(o);
    else
      entries.set(key, {
        key,
        slot: slotOf(o),
        title: o.name,
        set_name: o.set_name,
        asset_id: o.asset_id,
        variants: [o],
      });
  }
  return [...entries.values()];
}

/** What the editor reads from an evaluation: the engine's pair states and contextual previews. */
export interface AccessoryEditorStatus {
  pairs: BonusStatus[];
  full_set: BonusStatus | null;
  previews: PiecePreview[];
}

/**
 * The Accessory editor: Advanced Filters, Library and Current Loadout (four pairs and the
 * 8-piece state) over a controlled loadout. Both the standalone builder and the Ninja Builder
 * mount it; it holds only UI state and never evaluates anything itself. `status` is the
 * engine's answer for the current loadout (pair and full-set states, contextual previews).
 */
export function AccessoryEditor({
  data,
  loadout,
  onChange,
  status,
  actions,
  compact = false,
  formationRack = false,
}: {
  data: AccessoryOptions;
  loadout: AccessoryLoadout;
  onChange: (next: AccessoryLoadout) => void;
  status?: AccessoryEditorStatus;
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
  const semantic = useAccessoryFilter(
    data.semantic,
    accessoryBuilderApi.filter,
  );
  const pieces = useMemo(() => groupPieces(options), [options]);
  // Stage texts come from Rust (an unrecorded stage is never shown as BASE).
  const stageText = useMemo(() => {
    const labels = new Map(options.map((o) => [o.stage, o.stage_label]));
    return (stage: string) => labels.get(stage) ?? stage;
  }, [options]);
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
        id: "slot",
        get label() {
          return t("abFilterSlot");
        },
        get allLabel() {
          return t("abAllSlots");
        },
        value: (p: PieceEntry) => slotLabel(p.slot),
      },
    ],
    [],
  );
  // A slot holds one piece: placing into an occupied slot replaces its content.
  const place = (slot: AccessorySlotKey, option: AccessoryOption | null) =>
    onChange({ ...loadout, [slot]: option ? selectionOf(option) : null });
  const equippedOption = (slot: AccessorySlotKey) =>
    options.find((o) => sameSelection(o, loadout[slot]));
  const equippedCount = Object.values(loadout).filter(Boolean).length;
  const rack = (
    <CollapsibleSection
      className="current-loadout"
      label={t("ebLoadout")}
      summary={tf("abEquippedCount", { count: equippedCount })}
    >
      <div className="loadout-pairs">
        {families.map((family) => {
          const pair = status?.pairs.find((p) => p.family === family.code);
          return (
            <div
              key={family.code}
              role="group"
              aria-label={tf("abPairGroup", {
                family: t(family.label),
              })}
              className={pair?.active ? "pair-block active" : "pair-block"}
            >
              <header className="pair-heading">
                <h3>{t(family.label)}</h3>
                {pair && (
                  <span className="pair-status">
                    {pair.active
                      ? tf("abPairActive", {
                          set: pair.set_name ?? "",
                          stage: pair.stage_label ?? "",
                        })
                      : tf("abPairInactive", {
                          reason: pair.reason ?? "",
                        })}
                  </span>
                )}
              </header>
              <div className="pair-slots">
                {family.slots.map((key) => {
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
                      thumbnailOnly={formationRack && editing}
                      key={key}
                      label={slotLabel(key)}
                      piece={
                        option && {
                          title:
                            formationRack &&
                            !option.name
                              .toLowerCase()
                              .includes(option.set_name.toLowerCase())
                              ? option.set_name + " · " + option.name
                              : option.name,
                          imageId: option.asset_id,
                          stage: option.stage,
                          stages: variants.map((o) => o.stage),
                          stats: option.stats,
                        }
                      }
                      formatStage={stageText}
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
                            preview={status?.previews?.find(
                              (pv) => pv.slot === key.toUpperCase(),
                            )}
                            current={{
                              piece_id: option.piece_id,
                              stage: option.stage,
                              title: option.name,
                            }}
                          />
                        )
                      }
                    />
                  );
                })}
              </div>
            </div>
          );
        })}
      </div>
      {status?.full_set && (
        <p
          className={
            status.full_set.active
              ? "full-set-status active"
              : "full-set-status"
          }
        >
          <strong>{t("abFullSetTitle")}</strong>
          {status.full_set.active
            ? tf("abPairActive", {
                set: status.full_set.set_name ?? "",
                stage: status.full_set.stage_label ?? "",
              })
            : tf("abPairInactive", {
                reason: status.full_set.reason ?? "",
              })}
        </p>
      )}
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
        <AccessoryFiltersDrawer filter={semantic} />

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
              accessory
              allows={(o) => semantic.allows(o.set_id, o.piece_id)}
              matchBadge={(o) => (
                <PieceMatchBadges
                  filter={semantic}
                  setId={o.set_id}
                  pieceId={o.piece_id}
                  title={o.name}
                />
              )}
              toolbar={
                <AdvancedFiltersButton
                  filter={semantic}
                  count={semantic.applied?.groups.length ?? 0}
                />
              }
              filterSummary={(visible) => (
                <AccessoryFilterSummary filter={semantic} visible={visible} />
              )}
            />
          )}
        </div>
      </>
    );
  return (
    <>
      {actions && <div className="editor-toolbar">{actions}</div>}
      <AccessoryFiltersDrawer filter={semantic} />
      {compact && (
        <button className="wb-mode" onClick={() => setBySet(true)}>
          {t("wbBrowseSet")}
        </button>
      )}
      <CatalogueLibrary
        label={t("abLibrary")}
        items={pieces}
        itemKey={(p) => p.key}
        searchText={(p) =>
          `${p.title} ${slotLabel(p.slot)} ${familyLabel(
            families.find((f) => f.slots.includes(p.slot))?.code ?? null,
          )}`
        }
        searchPlaceholder={t("abSearchPlaceholder")}
        filters={filters}
        pageSize={ACCESSORY_PAGE_SIZE}
        matchedAction={(matches) => (
          <EquipSet
            loadout={loadout}
            onChange={onChange}
            options={options}
            matches={matches.map((p) => p.variants[0].set_id)}
          />
        )}
        toolbarExtra={
          <AdvancedFiltersButton
            filter={semantic}
            count={semantic.applied?.groups.length ?? 0}
          />
        }
        prefilter={(p) =>
          semantic.allows(p.variants[0].set_id, p.variants[0].piece_id)
        }
        belowControls={(visible) => (
          <AccessoryFilterSummary filter={semantic} visible={visible} />
        )}
        renderItem={(p) => {
          const occupied = loadout[p.slot];
          const equipped = p.variants.find((o) => sameSelection(o, occupied));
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
                    kindLabel={t("pvSlot")}
                    kind={`${slotLabel(p.slot)} (${familyLabel(p.variants[0].pair_family)})`}
                    variants={p.variants.map((o) => ({
                      stage: o.stage,
                      stageLabel: o.stage_label,
                      stats: o.stats,
                    }))}
                    bonusesAt={(stage) =>
                      bonusesFor(sets, p.variants[0].set_id, stage).filter(
                        (b) =>
                          b.family === null ||
                          b.family === p.variants[0].pair_family,
                      )
                    }
                  />
                }
              >
                <Media id={p.asset_id} name={p.title} className="piece-image" />
              </DetailsPopover>
              <div className="library-card-body">
                <strong>{p.title}</strong>
                <span className="muted">
                  {slotLabel(p.slot)} · {stages.map(stageText).join(" / ")}
                </span>
                {equipped && (
                  <span className="tag">
                    {tf("libEquipped", {
                      stage: stageText(equipped.stage),
                    })}
                  </span>
                )}
                <PieceMatchBadges
                  filter={semantic}
                  setId={p.variants[0].set_id}
                  pieceId={p.variants[0].piece_id}
                  title={p.title}
                />
                <AddToCollectionButton
                  domain="ACCESSORY"
                  contentId={p.variants[0].set_id}
                  name={p.set_name}
                />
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
                  formatStage={stageText}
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
export function AccessoryPane(props: {
  loadout: AccessoryLoadout;
  onChange: (next: AccessoryLoadout) => void;
  status?: AccessoryEditorStatus;
  actions?: ReactNode;
  compact?: boolean;
}) {
  const options = useBuilderOptions(accessoryBuilderApi.options);
  if (options.error)
    return (
      <div role="alert" className="error">
        {options.error} <button onClick={options.retry}>{t("retry")}</button>
      </div>
    );
  if (!options.data) return <p role="status">{t("abLoading")}</p>;
  return <AccessoryEditor data={options.data} {...props} />;
}

export function AccessoryBuilder({
  loadout,
  onChange,
}: {
  loadout: AccessoryLoadout;
  onChange: (next: AccessoryLoadout) => void;
}) {
  const options = useBuilderOptions(accessoryBuilderApi.options);
  const evaluation = useEvaluation(
    options.data ? loadout : undefined,
    accessoryBuilderApi.evaluate,
  );
  const error = options.error || evaluation.error;
  const result = evaluation.result;
  return (
    <PopoverProvider scope="accessory-builder">
      <section
        className="equipment-builder wb-builder"
        aria-label={t("AccessoryBuilder")}
      >
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("abEyebrow")}</span>
            <h1>{t("AccessoryBuilder")}</h1>
            <p className="muted">{t("abIntro")}</p>
            <CompareButton recipe={{ type: "ACCESSORY_BUILD", loadout }} />
          </div>
          <BuilderActions
            comparison={{
              current: evaluation.pending ? undefined : result,
              evaluate: accessoryBuilderApi.evaluate,
            }}
            kind="accessory"
            api={savedAccessoryApi}
            loadout={loadout}
            onChange={onChange}
            empty={emptyAccessoryLoadout}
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
        {!options.data && !error && <p role="status">{t("abLoading")}</p>}
        {options.data && (
          <>
            <AccessoryEditor
              compact
              data={options.data}
              loadout={loadout}
              onChange={onChange}
              status={result}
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

function StatusRow({ title, status }: { title: string; status: BonusStatus }) {
  return (
    <li className={status.active ? "bonus-status active" : "bonus-status"}>
      <strong>{title}</strong>
      <span className="tag">
        {status.active ? t("abStatusActive") : t("abStatusInactive")}
      </span>
      <span className="muted">
        {status.active
          ? tf("abStatusDetail", {
              set: status.set_name ?? "",
              stage: status.stage_label ?? "",
            })
          : status.reason}
      </span>
    </li>
  );
}

function Results({
  result,
  stale,
}: {
  result: AccessoryBuild;
  stale: boolean;
}) {
  return (
    <div className={stale ? "results stale" : "results"}>
      <p role="status" className="tag">
        {tf("abEquippedCount", { count: result.equipped.length })} ·{" "}
        {result.complete ? t("ebComplete") : t("ebIncomplete")}
      </p>
      <BuildResultTabs
        result={result}
        bonuses={{
          count: result.active_bonuses.length,
          content: (
            <>
              <h3>{t("abStatusHeading")}</h3>
              <ul className="status-list">
                {result.pairs.map((p) => (
                  <StatusRow
                    key={p.family}
                    title={tf("abPairGroup", { family: familyLabel(p.family) })}
                    status={p}
                  />
                ))}
                <StatusRow
                  title={t("abFullSetTitle")}
                  status={result.full_set}
                />
              </ul>
              {!result.active_bonuses.length && (
                <p className="muted">{t("abBonusEmpty")}</p>
              )}
              {result.active_bonuses.map((b) => (
                <article
                  className="bonus-card"
                  key={`${b.kind}/${b.category ?? ""}`}
                >
                  <h3>
                    {b.kind === "PAIR"
                      ? tf("abBonusPairTitle", {
                          set: b.set_name,
                          family: b.category ?? "",
                        })
                      : tf("abBonusFullTitle", { set: b.set_name })}{" "}
                    <span className="tag">{b.stage_label}</span>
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
