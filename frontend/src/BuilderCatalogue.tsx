import { useState, type ReactNode } from "react";
import type {
  AccessoryOption,
  EquipmentOption,
  EquipmentSelection,
  SetPreview,
} from "./api";
import { AddToCollectionButton } from "./AddToCollection";
import { BonusText, DetailsPopover } from "./ItemDetailsPopover";
import { Media, Modal } from "./Media";
import { bonusesFor, LibraryPreview } from "./PiecePreview";
import { sameSelection, selectionOf } from "./selections";
import { t, tf } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import "./builderWorkbench.css";

type Option = EquipmentOption | AccessoryOption;
const stageLabel = (o: Option) =>
  displayLabel("stage_label" in o ? o.stage_label : o.stage);

export function BuilderCatalogue<K extends string, O extends Option>({
  options,
  sets,
  loadout,
  onChange,
  accessory,
  labelSlot,
  allows,
  blocked,
  toolbar,
  filterSummary,
  matchStage,
  matchBadge,
  browsePieces,
  fullWeaponAllowed,
}: {
  browsePieces: () => void;
  options: O[];
  sets: SetPreview[];
  loadout: Record<K, EquipmentSelection | null>;
  onChange: (next: Record<K, EquipmentSelection | null>) => void;
  accessory?: boolean;
  labelSlot: (key: K) => string;
  allows: (o: O) => boolean;
  fullWeaponAllowed?: (o: O) => boolean;
  blocked?: (o: O) => boolean;
  toolbar: ReactNode;
  filterSummary: (visible: number) => ReactNode;
  matchStage?: (variants: string[], id: string) => string | undefined;
  matchBadge?: (option: O) => ReactNode;
}) {
  const [query, search] = useState("");
  const [chosen, choose] = useState("");
  const [chosenStage, chooseStage] = useState("");
  const [weaponId, chooseWeapon] = useState("");
  const [showBonuses, setShowBonuses] = useState(false);
  const slot = (o: O) => o.slot.toLowerCase() as K;
  const pieceLabel = (o: O) =>
    "weapon_kind" in o && o.weapon_kind
      ? displayLabel(o.name)
      : labelSlot(slot(o));
  const term = query.trim().toLocaleLowerCase();
  const matches = options.filter(
    (o) =>
      allows(o) &&
      [
        o.set_name,
        o.name,
        pieceLabel(o),
        "pair_family" in o ? displayLabel(o.pair_family) : "",
      ]
        .join(" ")
        .toLocaleLowerCase()
        .includes(term),
  );
  const names = new Map(matches.map((o) => [o.set_id, o.set_name]));
  const setId = names.has(chosen) ? chosen : matches[0]?.set_id;
  const group = options.filter((o) => o.set_id === setId);
  const stages = [...new Set(group.map((o) => o.stage))];
  const stage = stages.includes(chosenStage)
    ? chosenStage
    : (matchStage?.(stages, setId ?? "") ?? stages[0]);
  const variants = group.filter((o) => o.stage === stage);
  const visible = variants.filter((o) =>
    matches.some((m) => m.set_id === o.set_id && m.piece_id === o.piece_id),
  );
  const weapons = variants.filter(
    (o) =>
      o.slot === "WEAPON" && !blocked?.(o) && (fullWeaponAllowed?.(o) ?? true),
  );
  const weapon =
    weapons.find((o) => o.piece_id === weaponId) ??
    weapons.find((o) => sameSelection(o, loadout[slot(o)])) ??
    weapons[0];
  const picked = variants.filter(
    (o) => !blocked?.(o) && (o.slot !== "WEAPON" || o === weapon),
  );
  const complete = Object.keys(loadout).every(
    (key) => picked.filter((o) => slot(o) === key).length === 1,
  );
  const bonuses = bonusesFor(sets, setId ?? "", stage);
  return (
    <section
      className="wb-catalogue"
      aria-label={t(accessory ? "abLibrary" : "ebLibrary")}
    >
      <header>
        <h2>{t(accessory ? "abLibrary" : "ebLibrary")}</h2>
        <span className="muted">
          {names.size} {t("wbSets")}
        </span>
        <button onClick={browsePieces}>{t("wbBrowsePieces")}</button>
      </header>
      <div className="wb-search">
        <input
          type="search"
          aria-label={t(
            accessory ? "abSearchPlaceholder" : "ebSearchPlaceholder",
          )}
          placeholder={t(
            accessory ? "abSearchPlaceholder" : "ebSearchPlaceholder",
          )}
          value={query}
          onChange={(e) => search(e.target.value)}
        />
        <select
          aria-label={t("ebFilterSet")}
          value={setId ?? ""}
          onChange={(e) => {
            choose(e.target.value);
            chooseStage("");
            chooseWeapon("");
          }}
          disabled={!names.size}
        >
          {[...names].map(([id, name]) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
        {toolbar}
      </div>
      {filterSummary(
        new Set(matches.map((o) => o.set_id + "|" + o.piece_id)).size,
      )}
      {setId ? (
        <>
          <div className="wb-tools">
            <div role="group" aria-label={t("libStage")}>
              {stages.map((s) => (
                <button
                  key={s}
                  aria-pressed={s === stage}
                  onClick={() => chooseStage(s)}
                >
                  {stageLabel(group.find((o) => o.stage === s)!)}
                </button>
              ))}
            </div>
            <button onClick={() => setShowBonuses(true)}>
              {t("setAllBonuses")}
            </button>
            {weapons.length > 1 && (
              <select
                aria-label={t("ebWeapon")}
                value={weapon?.piece_id}
                onChange={(e) => chooseWeapon(e.target.value)}
              >
                {weapons.map((o) => (
                  <option key={o.piece_id} value={o.piece_id}>
                    {pieceLabel(o)}
                  </option>
                ))}
              </select>
            )}
            <button
              disabled={!complete}
              title={complete ? undefined : t("equipSetUnavailable")}
              onClick={() => {
                const next = { ...loadout };
                for (const o of picked) next[slot(o)] = selectionOf(o);
                onChange(next);
              }}
            >
              {t("equipSet")}
            </button>
          </div>
          <div className="wb-pieces">
            {visible.map((o) => {
              const current = sameSelection(o, loadout[slot(o)]);
              const title = accessory ? o.name : o.set_name + " " + o.name;
              const action = t(loadout[slot(o)] ? "libReplace" : "libAdd");
              return (
                <div
                  key={o.piece_id}
                  className={current ? "wb-piece equipped" : "wb-piece"}
                >
                  <DetailsPopover
                    label={tf("pvLibraryLabel", { title })}
                    className="preview-trigger"
                    onSelect={
                      blocked?.(o)
                        ? undefined
                        : () =>
                            onChange({ ...loadout, [slot(o)]: selectionOf(o) })
                    }
                    hoverDelayMs={180}
                    panelClassName="builder-preview"
                    content={
                      <LibraryPreview
                        key={stage}
                        title={title}
                        setName={o.set_name}
                        kindLabel={t("pvSlot")}
                        kind={pieceLabel(o)}
                        initialStage={stage}
                        variants={group
                          .filter((v) => v.piece_id === o.piece_id)
                          .map((v) => ({
                            stage: v.stage,
                            stageLabel: stageLabel(v),
                            stats: v.stats,
                          }))}
                        bonusesAt={(s) =>
                          bonusesFor(sets, o.set_id, s).filter(
                            (b) =>
                              !("pair_family" in o) ||
                              !b.family ||
                              b.family === o.pair_family,
                          )
                        }
                      />
                    }
                  >
                    <Media
                      id={o.asset_id}
                      name={title}
                      className="piece-image"
                    />
                  </DetailsPopover>
                  <button
                    aria-label={tf("libAction", { action, title })}
                    title={title}
                    disabled={blocked?.(o)}
                    onClick={() =>
                      onChange({ ...loadout, [slot(o)]: selectionOf(o) })
                    }
                  >
                    {current && "✓ "}
                    {pieceLabel(o)}
                    {blocked?.(o) && <small>{t("nbIncompatible")}</small>}
                  </button>
                  {matchBadge?.(o)}
                </div>
              );
            })}
          </div>
          <AddToCollectionButton
            domain={accessory ? "ACCESSORY" : "EQUIPMENT"}
            contentId={setId}
            name={names.get(setId)!}
          />
          {showBonuses && (
            <Modal
              title={names.get(setId) + " · " + stageLabel(variants[0])}
              onClose={() => setShowBonuses(false)}
            >
              {bonuses.length ? (
                bonuses.map((b, i) => (
                  <article key={i} className="bonus-card">
                    <h3>{displayLabel(b.label)}</h3>
                    <BonusText bonus={b.text} />
                  </article>
                ))
              ) : (
                <p>{t("ebBonusEmpty")}</p>
              )}
            </Modal>
          )}
        </>
      ) : (
        <p>{t("svNoMatches")}</p>
      )}
    </section>
  );
}
