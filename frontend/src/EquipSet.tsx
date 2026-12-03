import { useState } from "react";
import type { EquipmentSelection } from "./api";
import { Modal } from "./SavedDialogs";
import { selectionOf } from "./selections";
import { t, tf } from "./i18n";

interface SetOption extends EquipmentSelection {
  slot: string;
  name: string;
  set_name: string;
  stage_label?: string;
}

export function EquipSet<K extends string>({
  options,
  matches,
  loadout,
  requiredSlots,
  disabled,
  onChange,
}: {
  options: SetOption[];
  matches: string[];
  loadout: Record<K, EquipmentSelection | null>;
  requiredSlots?: string[];
  disabled?: boolean;
  onChange: (next: Record<K, EquipmentSelection | null>) => void;
}) {
  const [open, setOpen] = useState(false);
  const [selected, setSelected] = useState("");
  const [stageChoice, setStage] = useState("");
  const [weaponChoice, setWeapon] = useState("");
  const names = new Map(options.map((o) => [o.set_id, o.set_name]));
  const ids = [...new Set(matches)].filter((id) => names.has(id));
  const setId = ids.includes(selected) ? selected : ids[0];
  const pieces = options.filter((o) => o.set_id === setId);
  const slots = requiredSlots?.map((slot) => slot.toUpperCase()) ?? [...new Set(pieces.map((o) => o.slot))];
  const stages = [...new Set(pieces.map((o) => o.stage))].filter((s) =>
    slots.every((slot) => pieces.some((o) => o.stage === s && o.slot === slot)),
  );
  const stage = stages.includes(stageChoice) ? stageChoice : stages[0];
  const variants = pieces.filter((o) => o.stage === stage);
  const weapons = variants.filter((o) => o.slot === "WEAPON");
  const currentWeapon = Object.entries<EquipmentSelection | null>(loadout).find(
    ([slot]) => slot === "weapon",
  )?.[1];
  const weapon =
    weapons.find((o) => o.piece_id === weaponChoice) ??
    weapons.find((o) => o.piece_id === currentWeapon?.piece_id) ??
    weapons[0];
  const picked = variants.filter((o) => o.slot !== "WEAPON" || o === weapon);
  // A new catalogue may introduce alternatives outside the weapon slot. Never silently pick the last one.
  const complete = picked.length > 0 && picked.length === slots.length;
  return (
    <>
      <button
        type="button"
        disabled={disabled || !ids.length}
        aria-haspopup="dialog"
        onClick={() => {
          setSelected(ids[0]);
          setStage("");
          setWeapon("");
          setOpen(true);
        }}
      >
        {t("equipSet")}
      </button>
      {open && (
        <Modal
          role="dialog"
          title={t("equipSet")}
          onCancel={() => setOpen(false)}
        >
          <label>
            {t("ebFilterSet")}{" "}
            <select
              value={setId}
              onChange={(e) => {
                setSelected(e.target.value);
                setStage("");
                setWeapon("");
              }}
            >
              {ids.map((id) => (
                <option key={id} value={id}>
                  {names.get(id)}
                </option>
              ))}
            </select>
          </label>
          <label>
            {t("libStage")}{" "}
            <select
              value={stage ?? ""}
              onChange={(e) => setStage(e.target.value)}
            >
              {stages.map((s) => (
                <option key={s} value={s}>
                  {pieces.find((o) => o.stage === s)?.stage_label ?? s}
                </option>
              ))}
            </select>
          </label>
          {weapons.length > 1 && (
            <label>
              {t("ebWeapon")}{" "}
              <select
                value={weapon?.piece_id}
                onChange={(e) => setWeapon(e.target.value)}
              >
                {weapons.map((o) => (
                  <option key={o.piece_id} value={o.piece_id}>
                    {o.name}
                  </option>
                ))}
              </select>
            </label>
          )}
          <p>
            {complete
              ? tf("equipSetCount", {
                  count: picked.length,
                  total: Object.keys(loadout).length,
                })
              : t("equipSetUnavailable")}
          </p>
          <div className="modal-actions">
            <button onClick={() => setOpen(false)}>{t("svCancel")}</button>
            <button
              className="primary"
              disabled={disabled || !complete}
              onClick={() => {
                const next = { ...loadout };
                for (const piece of picked)
                  next[piece.slot.toLowerCase() as K] = selectionOf(piece);
                onChange(next);
                setOpen(false);
              }}
            >
              {t("equipSetApply")}
            </button>
          </div>
        </Modal>
      )}
    </>
  );
}
