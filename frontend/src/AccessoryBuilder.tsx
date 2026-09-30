import { useEffect, useMemo, useState } from "react";
import {
  accessoryBuilderApi,
  errorMessage,
  savedAccessoryApi,
  type AccessoryBuild,
  type AccessoryLoadout,
  type AccessoryOption,
  type AccessorySelection,
  type AccessorySlotKey,
  type BonusStatus,
  type SemanticOptions,
  type SetPreview,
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
  AccessoryFilterSummary,
  AccessoryFiltersDrawer,
  PieceMatchBadges,
  useAccessoryFilter,
} from "./AccessoryFilters";
import { AdvancedFiltersButton } from "./SemanticFilters";
import { useEvaluation } from "./useEvaluation";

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
const selectionOf = (o: AccessoryOption): AccessorySelection => ({
  set_id: o.set_id,
  piece_id: o.piece_id,
  stage: o.stage,
});
const same = (o: AccessoryOption, s: AccessorySelection | null) =>
  !!s &&
  o.set_id === s.set_id &&
  o.piece_id === s.piece_id &&
  o.stage === s.stage;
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

export function AccessoryBuilder({
  loadout,
  onChange,
}: {
  loadout: AccessoryLoadout;
  onChange: (next: AccessoryLoadout) => void;
}) {
  const [options, setOptions] = useState<AccessoryOption[]>();
  const [sets, setSets] = useState<SetPreview[]>([]);
  const [semanticOptions, setSemanticOptions] = useState<SemanticOptions>();
  const [optionsError, setOptionsError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const [choosing, setChoosing] = useState<string>();
  useEffect(() => {
    let current = true;
    setOptionsError("");
    setOptions(undefined);
    accessoryBuilderApi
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
    accessoryBuilderApi.evaluate,
  );
  const semantic = useAccessoryFilter(
    semanticOptions,
    accessoryBuilderApi.filter,
  );
  const pieces = useMemo(
    () => (options ? groupPieces(options) : []),
    [options],
  );
  // Stage texts come from Rust (an unrecorded stage is never shown as BASE).
  const stageText = useMemo(() => {
    const labels = new Map(options?.map((o) => [o.stage, o.stage_label]));
    return (stage: string) => labels.get(stage) ?? stage;
  }, [options]);
  const filters = useMemo(
    () => [
      {
        id: "set",
        label: t("ebFilterSet"),
        allLabel: t("ebAllSets"),
        value: (p: PieceEntry) => p.set_name,
      },
      {
        id: "slot",
        label: t("abFilterSlot"),
        allLabel: t("abAllSlots"),
        value: (p: PieceEntry) => slotLabel(p.slot),
      },
    ],
    [],
  );
  // A slot holds one piece: placing into an occupied slot replaces its content.
  const place = (slot: AccessorySlotKey, option: AccessoryOption | null) =>
    onChange({ ...loadout, [slot]: option ? selectionOf(option) : null });
  const equippedOption = (slot: AccessorySlotKey) =>
    options?.find((o) => same(o, loadout[slot]));
  const equippedCount = Object.values(loadout).filter(Boolean).length;
  const error = optionsError || evaluation.error;
  const result = evaluation.result;
  return (
    <PopoverProvider scope="accessory-builder">
      <section className="equipment-builder" aria-label={t("AccessoryBuilder")}>
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("abEyebrow")}</span>
            <h1>{t("AccessoryBuilder")}</h1>
            <p className="muted">{t("abIntro")}</p>
          </div>
          <div className="builder-actions">
            <SavedLoadoutsControls
              kind="accessory"
              api={savedAccessoryApi}
              loadout={loadout}
              onApply={onChange}
            />
            <button onClick={() => onChange(emptyAccessoryLoadout())}>
              {t("ebClearAll")}
            </button>
          </div>
        </header>
        <p className="notice">{t("abNotice")}</p>
        <AccessoryFiltersDrawer filter={semantic} />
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
        {!options && !error && <p role="status">{t("abLoading")}</p>}
        {options && (
          <>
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
                          kindLabel={t("pvSlot")}
                          kind={`${slotLabel(p.slot)} (${familyLabel(p.variants[0].pair_family)})`}
                          variants={p.variants.map((o) => ({
                            stage: o.stage,
                            stageLabel: o.stage_label,
                            stats: o.stats,
                          }))}
                          bonusesAt={(stage) =>
                            bonusesFor(
                              sets,
                              p.variants[0].set_id,
                              stage,
                            ).filter(
                              (b) =>
                                b.family === null ||
                                b.family === p.variants[0].pair_family,
                            )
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
                        {slotLabel(p.slot)} ·{" "}
                        {stages.map(stageText).join(" / ")}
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
            <CollapsibleSection
              className="current-loadout"
              label={t("ebLoadout")}
              summary={tf("abEquippedCount", { count: equippedCount })}
            >
              <div className="loadout-pairs">
                {families.map((family) => {
                  const status = result?.pairs.find(
                    (p) => p.family === family.code,
                  );
                  return (
                    <div
                      key={family.code}
                      role="group"
                      aria-label={tf("abPairGroup", {
                        family: t(family.label),
                      })}
                      className={
                        status?.active ? "pair-block active" : "pair-block"
                      }
                    >
                      <header className="pair-heading">
                        <h3>{t(family.label)}</h3>
                        {status && (
                          <span className="pair-status">
                            {status.active
                              ? tf("abPairActive", {
                                  set: status.set_name ?? "",
                                  stage: status.stage_label ?? "",
                                })
                              : tf("abPairInactive", {
                                  reason: status.reason ?? "",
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
                              key={key}
                              label={slotLabel(key)}
                              piece={
                                option && {
                                  title: option.name,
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
                                  variants.find((o) => o.stage === stage) ??
                                    null,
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
              {result && (
                <p
                  className={
                    result.full_set.active
                      ? "full-set-status active"
                      : "full-set-status"
                  }
                >
                  <strong>{t("abFullSetTitle")}</strong>
                  {result.full_set.active
                    ? tf("abPairActive", {
                        set: result.full_set.set_name ?? "",
                        stage: result.full_set.stage_label ?? "",
                      })
                    : tf("abPairInactive", {
                        reason: result.full_set.reason ?? "",
                      })}
                </p>
              )}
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
