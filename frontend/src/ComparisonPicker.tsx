import { useMemo, useState } from "react";
import {
  api,
  ninjaBuilderApi,
  savedEquipmentApi,
  savedAccessoryApi,
  savedNinjaApi,
  savedFormationApi,
  type EquipmentLoadout,
  type AccessoryLoadout,
  type NinjaBuildDraft,
  type ManualFormation,
  type Category,
} from "./api";
import {
  recipeSource,
  comparisonApi,
  type ComparisonSource,
  type ComparisonDomain,
  type Recipe,
} from "./comparisonApi";
import { type Picker } from "./ComparisonActions";
import { Modal } from "./SavedDialogs";
import { useEvaluation } from "./useEvaluation";
import { SearchableCombobox } from "./SearchableCombobox";
import { Media } from "./Media";
import { t, tf } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { sideLabel } from "./comparisonPresentation";
export interface Drafts {
  equipment: EquipmentLoadout;
  accessories: AccessoryLoadout;
  ninja?: NinjaBuildDraft;
  formation?: ManualFormation;
  formationName?: string | null;
}
export const categoryOf: Record<
  Exclude<ComparisonDomain, "FORMATION">,
  Category
> = {
  NINJA: "Ninjas",
  EQUIPMENT: "Equipment",
  ACCESSORY: "Accessories",
};
export function ComparisonPicker({
  picker,
  drafts,
  currentDomain,
  busy,
  error,
  onCancel,
  onCapture,
}: {
  picker: Picker;
  drafts: Drafts;
  currentDomain?: ComparisonDomain;
  busy: boolean;
  error: string;
  onCancel: () => void;
  onCapture: (s: ComparisonSource) => void;
}) {
  const [domain, setDomain] = useState<ComparisonDomain>(
    picker.domain ?? currentDomain ?? "NINJA",
  );
  const [source, setSource] = useState<"library" | "draft" | "saved">(
    (picker.domain ?? currentDomain) === "FORMATION" ? "draft" : "library",
  );
  const [id, setId] = useState(picker.id ?? "");
  const [stage, setStage] = useState(picker.stage ?? "");
  const [weapon, setWeapon] = useState("");
  const [pieceId, setPieceId] = useState("");
  const [singlePiece, setSinglePiece] = useState(false);
  const [choices, setChoices] = useState<Record<string, string>>({});
  const catalogue = useEvaluation(
    source === "library" && domain !== "FORMATION" ? domain : undefined,
    (d) => api.list(categoryOf[d]),
  );
  const saved = useEvaluation(
    source === "saved" ? domain : undefined,
    async (d) =>
      d === "FORMATION"
        ? savedFormationApi.list()
        : d === "NINJA"
          ? savedNinjaApi.list()
          : d === "EQUIPMENT"
            ? savedEquipmentApi.list()
            : savedAccessoryApi.list(),
  );
  const list = source === "saved" ? saved : catalogue;
  // Library ids are not a useful presentation order. Saved lists deliberately use recent edits.
  const rows = list.pending ? undefined : list.result;
  const items = useMemo(
    () => new Map((rows ?? []).map((row) => [String(row.id), row])),
    [rows],
  );
  const itemOptions = useMemo(() => {
    const options = Array.from(items, ([value, row]) => ({
      value,
      label: row.name,
    }));
    if (source === "library") {
      const collator = new Intl.Collator(undefined, {
        sensitivity: "base",
        numeric: true,
      });
      options.sort((a, b) => collator.compare(a.label, b.label));
    }
    return options;
  }, [items, source]);
  const validItem =
    !list.pending && !list.error && itemOptions.some((row) => row.value === id);
  const gear = useEvaluation(
    domain === "EQUIPMENT" || domain === "ACCESSORY" ? domain : undefined,
    comparisonApi.pieces,
  );
  const bySet = useMemo(() => {
    const groups = new Map<
      string,
      Array<NonNullable<typeof gear.result>[number]>
    >();
    for (const piece of gear.pending ? [] : (gear.result ?? [])) {
      const group = groups.get(piece.set_id) ?? [];
      group.push(piece);
      groups.set(piece.set_id, group);
    }
    return groups;
  }, [gear.pending, gear.result]);
  const listedStages =
    source === "library" && domain === "NINJA" && validItem
      ? catalogue.result?.find((row) => row.id === id)?.awakening_stages
      : undefined;
  const options = useEvaluation(
    domain === "NINJA"
      ? source === "draft"
        ? drafts.ninja?.profile.character_id
        : source === "library" && validItem && !listedStages?.length
          ? id
          : undefined
      : undefined,
    (id) => ninjaBuilderApi.options(id),
  );
  const pieces = bySet.get(id) ?? [];
  const stages =
    domain === "NINJA"
      ? listedStages?.length
        ? listedStages
        : (options.result?.awakening_stages.map((s) => s.stage) ?? [])
      : [...new Set(pieces.map((p) => p.stage))];
  const effectiveStage = stages.includes(stage) ? stage : (stages[0] ?? "");
  const weapons = pieces.filter(
    (w) => w.slot === "WEAPON" && w.stage === effectiveStage,
  );
  const effectiveWeapon = weapons.some((w) => w.piece_id === weapon)
    ? weapon
    : weapons.length === 1
      ? weapons[0].piece_id
      : "";
  const stagePieces = pieces.filter((p) => p.stage === effectiveStage);
  const draftGear =
    domain === "EQUIPMENT" ? drafts.equipment : drafts.accessories;
  const draftPieces = Object.values(draftGear).flatMap((sel) =>
    sel
      ? [
          {
            sel,
            piece: bySet
              .get(sel.set_id)
              ?.find(
                (p) => p.stage === sel.stage && p.piece_id === sel.piece_id,
              ),
          },
        ]
      : [],
  );
  const selectedPiece = stagePieces.find((p) => p.piece_id === pieceId);
  const individual =
    source === "library" && domain === "EQUIPMENT" && singlePiece;
  const alternativeSlots = [...new Set(stagePieces.map((p) => p.slot))]
    .filter((slot) => slot !== "WEAPON")
    .map((slot) => ({
      slot,
      pieces: stagePieces.filter((p) => p.slot === slot),
    }))
    .filter((s) => s.pieces.length > 1);
  const ready =
    source === "draft"
      ? domain === "FORMATION"
        ? !!drafts.formation
        : domain !== "NINJA" || !!drafts.ninja
      : source === "saved"
        ? validItem
        : validItem &&
          !!effectiveStage &&
          !options.pending &&
          (individual
            ? !!selectedPiece
            : domain !== "EQUIPMENT" ||
              (!!effectiveWeapon &&
                alternativeSlots.every((slot) =>
                  slot.pieces.some((p) => p.piece_id === choices[slot.slot]),
                )));
  const capture = () => {
    if (busy || !ready) return;
    if (source === "saved")
      return onCapture({ kind: "SAVED", domain, id: Number(id) });
    let recipe: Recipe;
    if (source === "draft")
      recipe =
        domain === "FORMATION"
          ? { type: "FORMATION_BUILD", formation: drafts.formation! }
          : domain === "NINJA"
            ? { type: "NINJA_BUILD", build: drafts.ninja! }
            : domain === "EQUIPMENT"
              ? { type: "EQUIPMENT_BUILD", loadout: drafts.equipment }
              : { type: "ACCESSORY_BUILD", loadout: drafts.accessories };
    else if (individual && selectedPiece)
      recipe = {
        type: "EQUIPMENT_PIECE",
        selection: {
          set_id: id,
          piece_id: selectedPiece.piece_id,
          stage: effectiveStage,
        },
      };
    else
      recipe =
        domain === "NINJA"
          ? {
              type: "NINJA_BASE",
              character_id: id,
              awakening_stage: effectiveStage,
            }
          : domain === "EQUIPMENT"
            ? {
                type: "EQUIPMENT_SET",
                set_id: id,
                stage: effectiveStage,
                weapon: effectiveWeapon,
                ...(Object.keys(choices).length ? { choices } : {}),
              }
            : { type: "ACCESSORY_SET", set_id: id, stage: effectiveStage };
    onCapture(
      recipeSource(
        recipe,
        domain === "FORMATION" && source === "draft"
          ? (drafts.formationName ?? t("fbUntitled"))
          : null,
        source === "draft" ? "BUILDER" : "LIBRARY",
      ),
    );
  };
  return (
    <Modal
      title={`${t("Compare")}${picker.side ? ` · ${t("cmpReplace")} ${sideLabel(picker.side)}` : ""}`}
      role="dialog"
      onCancel={onCancel}
    >
      <p>{t("cmpCaptureHint")}</p>
      <div className="comparison-picker">
        <label>
          {t("cmpDomain")}
          <select
            value={domain}
            disabled={!!picker.domain || !!currentDomain}
            onChange={(e) => {
              setDomain(e.target.value as ComparisonDomain);
              if (e.target.value === "FORMATION") setSource("draft");
              setId("");
              setStage("");
              setWeapon("");
              setPieceId("");
              setChoices({});
            }}
          >
            <option value="FORMATION">{t("fcFormations")}</option>
            {Object.entries(categoryOf).map(([d, c]) => (
              <option key={d} value={d}>
                {t(c)}
              </option>
            ))}
          </select>
        </label>
        <label>
          {t("cmpSource")}
          <select
            value={source}
            onChange={(e) => {
              setSource(e.target.value as typeof source);
              setId("");
              setStage("");
              setWeapon("");
              setPieceId("");
              setChoices({});
            }}
          >
            {domain !== "FORMATION" && (
              <option value="library">{t("cmpLibrary")}</option>
            )}
            <option value="draft">{t("cmpDraft")}</option>
            <option value="saved">{t("cmpSaved")}</option>
          </select>
        </label>
        {source === "draft" && domain === "FORMATION" && drafts.formation && (
          <div className="cmp-draft-preview">
            <b>{drafts.formationName ?? t("fbUntitled")}</b>{" "}
            {drafts.formation.members.filter(Boolean).length}/4 ·{" "}
            {t("fcMembersConfigured")}
          </div>
        )}
        {source === "draft" && domain !== "FORMATION" && (
          <div className="cmp-draft-preview">
            {domain === "NINJA" ? (
              drafts.ninja &&
              !options.pending && (
                <>
                  <Media
                    id={options.result?.portrait_id}
                    name={
                      options.result?.name ?? drafts.ninja.profile.character_id
                    }
                    className="cmp-pick-portrait"
                  />
                  <b>
                    {options.result?.name ?? drafts.ninja.profile.character_id}
                  </b>{" "}
                  · {drafts.ninja.profile.awakening_stage}
                </>
              )
            ) : (
              <>
                <b>
                  {draftPieces.length}/{Object.keys(draftGear).length}
                </b>
                {draftPieces.map(({ sel, piece }) => (
                  <span key={sel.piece_id}>
                    <Media
                      id={piece?.asset_id}
                      name={piece?.name ?? sel.piece_id}
                      className="piece-image"
                    />
                    {[piece?.set_name, piece?.name ?? sel.piece_id, sel.stage]
                      .filter(Boolean)
                      .join(" · ")}
                  </span>
                ))}
              </>
            )}
          </div>
        )}
        {source !== "draft" && (
          <SearchableCombobox
            key={`${domain}/${source}`}
            renderPreview={
              domain === "FORMATION"
                ? undefined
                : (value) => {
                    const row = items.get(value);
                    if (!row) return null;
                    if (domain === "NINJA") {
                      const portrait =
                        "ninja" in row
                          ? row.ninja.portrait_id
                          : "portrait_id" in row
                            ? row.portrait_id
                            : null;
                      return (
                        <Media
                          id={portrait}
                          name={row.name}
                          className="cmp-pick-portrait"
                        />
                      );
                    }
                    const library = bySet.get(value) ?? [];
                    const previewStage =
                      value === id ? effectiveStage : library[0]?.stage;
                    const representative =
                      "slots" in row
                        ? row.slots
                            .flatMap((slot) => {
                              const sel = slot.selection;
                              return sel
                                ? (bySet
                                    .get(sel.set_id)
                                    ?.filter(
                                      (p) =>
                                        p.piece_id === sel.piece_id &&
                                        p.stage === sel.stage,
                                    ) ?? [])
                                : [];
                            })
                            .find((p) => p.asset_id)
                        : library.find(
                            (p) =>
                              p.stage === previewStage &&
                              p.asset_id &&
                              (value !== id ||
                                p.slot !== "WEAPON" ||
                                !effectiveWeapon ||
                                p.piece_id === effectiveWeapon),
                          );
                    return (
                      <Media
                        id={representative?.asset_id}
                        name={row.name}
                        className="cmp-pick-portrait"
                      />
                    );
                  }
            }
            label={t("cmpItem")}
            placeholder={t("cmpSearchItem")}
            options={itemOptions}
            value={id}
            disabled={busy || list.pending}
            onChange={(value) => {
              setId(value);
              setStage("");
              setWeapon("");
              setPieceId("");
              setChoices({});
            }}
          />
        )}
        {source === "library" && validItem && (
          <>
            <label>
              {t("cmpStage")}
              <select
                value={effectiveStage}
                onChange={(e) => {
                  setStage(e.target.value);
                  setWeapon("");
                  setPieceId("");
                  setChoices({});
                }}
              >
                {stages.map((s) => (
                  <option key={s} value={s}>
                    {s}
                  </option>
                ))}
              </select>
            </label>
            {domain === "EQUIPMENT" && (
              <label className="cmp-piece-mode">
                <input
                  type="checkbox"
                  checked={singlePiece}
                  onChange={(e) => setSinglePiece(e.target.checked)}
                />
                {t("cmpSinglePiece")}
              </label>
            )}
            {individual && (
              <div
                className="cmp-piece-options"
                role="group"
                aria-label={t("cmpSinglePiece")}
              >
                {stagePieces.map((p) => (
                  <button
                    key={p.piece_id}
                    type="button"
                    aria-pressed={p.piece_id === pieceId}
                    onClick={() => setPieceId(p.piece_id)}
                  >
                    <Media
                      id={p.asset_id}
                      name={p.name}
                      className="piece-image"
                    />
                    {p.name}
                  </button>
                ))}
              </div>
            )}
            {domain === "EQUIPMENT" && !individual && (
              <label>
                {t("cmpWeapon")}
                <select
                  value={effectiveWeapon}
                  onChange={(e) => setWeapon(e.target.value)}
                >
                  <option value="">{t("cmpChooseWeapon")}</option>
                  {weapons.map((w) => (
                    <option key={w.piece_id} value={w.piece_id}>
                      {w.name}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {domain === "EQUIPMENT" &&
              !individual &&
              alternativeSlots.map((slot) => (
                <label key={slot.slot}>
                  {tf("cmpPieceAlternative", { slot: displayLabel(slot.slot) })}
                  <select
                    value={choices[slot.slot] ?? ""}
                    onChange={(e) =>
                      setChoices((c) => ({ ...c, [slot.slot]: e.target.value }))
                    }
                  >
                    <option value="">{t("cmpChooseItem")}</option>
                    {slot.pieces.map((p) => (
                      <option key={p.piece_id} value={p.piece_id}>
                        {p.name}
                      </option>
                    ))}
                  </select>
                </label>
              ))}
          </>
        )}
      </div>
      {source === "draft" && domain === "NINJA" && !drafts.ninja && (
        <p>{t("cmpNoDraft")}</p>
      )}
      {(error ||
        options.error ||
        catalogue.error ||
        saved.error ||
        gear.error) && (
        <p role="alert" className="error">
          {error ||
            options.error ||
            catalogue.error ||
            saved.error ||
            gear.error}{" "}
          {[options, catalogue, saved, gear]
            .filter((q) => q.error)
            .map((q, i) => (
              <button key={i} onClick={q.retry}>
                {t("retry")}
              </button>
            ))}
        </p>
      )}
      {(options.pending ||
        catalogue.pending ||
        saved.pending ||
        gear.pending) && <p role="status">{t("loading")}</p>}
      <div className="modal-actions">
        <button onClick={onCancel}>{t("svCancel")}</button>
        <button className="primary" disabled={busy || !ready} onClick={capture}>
          {t("cmpConfirmCapture")}
        </button>
      </div>
    </Modal>
  );
}
