import { useMemo, useState } from "react";
import type {
  AccessoryOption,
  EquipmentOption,
  EquipmentSelection,
  FormationMemberResult,
  NinjaBuildDraft,
  SetPreview,
  WeaponRule,
} from "./api";
import { t, useLocale } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { BonusText, DetailsPopover } from "./ItemDetailsPopover";
import { LibraryPreview, LoadoutPreview, bonusesFor } from "./PiecePreview";
import { Media } from "./Media";
import { Pager, usePaging } from "./Pager";
import { EquipSet } from "./EquipSet";
import { sameSelection, selectionOf } from "./selections";
import { permittedWeapon, searchKey } from "./combatInventoryReadings";

type Piece = AccessoryOption | EquipmentOption;
export type GearKind = "equipment" | "accessories";
const pretty = (code: string) =>
  displayLabel(code[0] + code.slice(1).toLowerCase());
const itemName = (p: Piece) =>
  p.name.toLowerCase().includes(p.set_name.toLowerCase())
    ? p.name
    : p.set_name + " " + p.name;
const stageName = (p: Piece) =>
  "stage_label" in p ? p.stage_label : pretty(p.stage);

function inventoryPages(groups: Piece[][], kind: GearKind) {
  const capacity = kind === "accessories" ? 8 : 6;
  const sets = new Map<string, Piece[][]>();
  for (const group of groups) {
    const id = group[0].set_id;
    if (!sets.has(id)) sets.set(id, []);
    sets.get(id)!.push(group);
  }
  const pages: Piece[][][] = [];
  let page: Piece[][] = [];
  for (const set of sets.values()) {
    if (page.length && page.length + set.length > capacity) {
      pages.push(page);
      page = [];
    }
    for (const group of set) {
      page.push(group);
      if (page.length === capacity) {
        pages.push(page);
        page = [];
      }
    }
  }
  if (page.length) pages.push(page);
  return pages;
}

export function CombatInventoryGear({
  kind,
  disabled,
  build,
  result,
  pieces,
  sets,
  rules,
  portrait,
  name,
  onLoadoutChange,
}: {
  kind: GearKind;
  disabled: boolean;
  build: NinjaBuildDraft;
  result?: FormationMemberResult;
  pieces: Piece[];
  sets: SetPreview[];
  rules?: WeaponRule[];
  portrait?: string | null;
  name: string;
  onLoadoutChange: (loadout: Record<string, EquipmentSelection | null>) => void;
}) {
  const es = useLocale() === "es";
  const [query, search] = useState(""),
    [filter, setFilter] = useState("");
  const [choice, choose] = useState<string>(),
    [tier, setTier] = useState<string>(),
    [equippedSlot, selectSlot] = useState("");
  const loadout: Record<string, EquipmentSelection | null> = build[kind];
  const slots = Object.keys(loadout);
  const groups = useMemo(() => {
    const map = new Map<string, Piece[]>();
    for (const piece of pieces) {
      if ("weapon_kind" in piece && !permittedWeapon(piece, rules)) continue;
      const variants = map.get(piece.piece_id);
      if (variants) variants.push(piece);
      else map.set(piece.piece_id, [piece]);
    }
    return [...map.values()];
  }, [pieces, rules]);
  const filtered = groups.filter(
    ([p]) =>
      (!filter || p.slot.toLowerCase() === filter) &&
      searchKey(itemName(p) + " " + pretty(p.slot)).includes(searchKey(query)),
  );
  const pager = usePaging(inventoryPages(filtered, kind), 1, query + "|" + filter);
  const visible = pager.slice[0] ?? [];
  const variants = groups.find((g) => g[0].piece_id === choice);
  const selected = variants?.find((p) => p.stage === tier) ?? variants?.[0];
  const bonus = result?.[kind].active_bonuses ?? [];
  function rack(slot: string) {
    const p = pieces.find((p) => sameSelection(p, loadout[slot]));
    const preview = result?.[kind].previews.find(
      (r) => r.slot.toLowerCase() === slot,
    );
    const pickSlot = () => {
      selectSlot(slot);
      setFilter(slot);
      choose(undefined);
    };
    return (
      <div key={slot} className="ci-tile" data-popover-anchor data-selected={slot === equippedSlot}>
        {p ? (
          <DetailsPopover
            onSelect={pickSlot}
            label={itemName(p)}
            className="ci-icon"
            panelClassName="builder-preview ci-popover"
            content={
              <LoadoutPreview
                preview={preview}
                current={{
                  piece_id: p.piece_id,
                  stage: p.stage,
                  title: itemName(p),
                }}
              />
            }
          >
            <Media id={p.asset_id} name={itemName(p)} />
          </DetailsPopover>
        ) : (
          <span className="ci-empty">·</span>
        )}
        <button
          className="ci-label"
          aria-pressed={slot === equippedSlot}
          onClick={pickSlot}
        >
          <small>{pretty(slot.toUpperCase())}</small>
          {p ? p.set_name + " · " + stageName(p) : es ? "Vacío" : "Empty"}
        </button>
      </div>
    );
  }
  return (
    <div className="ci-work">
      <section className="ci-well">
        <h3>
          {t(kind === "equipment" ? "Equipment" : "Accessories")}{" "}
          <small>
            {Object.values(loadout).filter(Boolean).length}/{slots.length}
          </small>
        </h3>
        <div className="ci-rack">
          <div>{slots.slice(0, slots.length / 2).map(rack)}</div>
          <Media id={portrait} name={name} className="ci-portrait" />
          <div>{slots.slice(slots.length / 2).map(rack)}</div>
        </div>
        {equippedSlot && loadout[equippedSlot] && (
          <button
            disabled={disabled}
            onClick={() => onLoadoutChange({ ...loadout, [equippedSlot]: null })}
          >
            {es ? "Quitar pieza" : "Remove piece"} ·{" "}
            {pretty(equippedSlot.toUpperCase())}
          </button>
        )}
        <details className="ci-bonuses">
          <summary>
            {t("battleActiveSet")} ({bonus.length})
          </summary>
          {bonus.map((b) => (
            <div
              key={
                b.set_id +
                ("threshold" in b ? b.threshold : (b.category ?? b.kind))
              }
            >
              <b>
                {b.set_name} ·{" "}
                {"threshold" in b
                  ? b.threshold + " " + (es ? "piezas" : "pieces")
                  : pretty(b.category ?? b.kind)}
              </b>
              <BonusText bonus={b.text} />
            </div>
          ))}
        </details>
      </section>
      <section className="ci-well">
        <div className="ci-inventory-heading">
          <h3>{es ? "Inventario" : "Inventory"}</h3>
          <EquipSet
            options={groups.flat()}
            matches={[...(selected ? [selected.set_id] : []), ...visible.map(([p]) => p.set_id)]}
            loadout={loadout}
            requiredSlots={slots}
            disabled={disabled}
            onChange={onLoadoutChange}
          />
        </div>
        <div className="ci-filters">
          <input
            type="search"
            aria-label={es ? "Buscar piezas" : "Search pieces"}
            placeholder={
              es ? "Buscar por pieza o conjunto…" : "Search piece or set…"
            }
            value={query}
            onChange={(e) => {
              search(e.target.value);
              choose(undefined);
            }}
          />
          <select
            aria-label={es ? "Filtrar por hueco" : "Filter by slot"}
            value={filter}
            onChange={(e) => {
              setFilter(e.target.value);
              choose(undefined);
            }}
          >
            <option value="">{es ? "Todos los huecos" : "All slots"}</option>
            {slots.map((s) => (
              <option key={s} value={s}>
                {pretty(s.toUpperCase())}
              </option>
            ))}
          </select>
        </div>
        <div className="ci-bag">
          {visible.map((group) => {
            const p = group[0];
            const pick = () => {
              choose(p.piece_id);
              setTier(p.stage);
            };
            return (
              <div
                key={p.piece_id}
                className="ci-tile" data-popover-anchor
                data-selected={choice === p.piece_id}
              >
                <DetailsPopover
                  onSelect={pick}
                  label={itemName(p)}
                  className="ci-icon"
                  panelClassName="builder-preview ci-popover"
                  content={
                    <LibraryPreview
                      title={itemName(p)}
                      setName={p.set_name}
                      kindLabel={es ? "Hueco" : "Slot"}
                      kind={pretty(p.slot)}
                      variants={group.map((v) => ({
                        stage: v.stage,
                        stageLabel: stageName(v),
                        stats: v.stats,
                      }))}
                      initialStage={choice === p.piece_id ? tier : p.stage}
                      bonusesAt={(s) => bonusesFor(sets, p.set_id, s)}
                    />
                  }
                >
                  <Media id={p.asset_id} name={itemName(p)} />
                </DetailsPopover>
                <button
                  className="ci-label"
                  aria-pressed={choice === p.piece_id}
                  onClick={pick}
                >
                  {itemName(p)}
                  <small>{pretty(p.slot)}</small>
                </button>
              </div>
            );
          })}
        </div>
        {!filtered.length && <p>{es ? "Sin coincidencias" : "No matches"}</p>}
        <Pager
          {...pager}
          onPage={(page) => { choose(undefined); pager.setPage(page); }}
          label={es ? "Inventario" : "Inventory"}
        />
        {selected && variants && (
          <div className="ci-actions">
            <strong>{itemName(selected)}</strong>
            <select
              aria-label={es ? "Etapa" : "Stage"}
              value={selected.stage}
              onChange={(e) => setTier(e.target.value)}
            >
              {variants.map((v) => (
                <option key={v.stage} value={v.stage}>
                  {stageName(v)}
                </option>
              ))}
            </select>
            <button
              className="apply"
              disabled={
                disabled ||
                sameSelection(selected, loadout[selected.slot.toLowerCase()])
              }
              onClick={() =>
                onLoadoutChange({ ...loadout, [selected.slot.toLowerCase()]: selectionOf(selected) })
              }
            >
              {es ? "Equipar" : "Equip"}
            </button>
          </div>
        )}
      </section>
    </div>
  );
}
