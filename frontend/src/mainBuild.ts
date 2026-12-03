import talents from "../../data/reference/main-talents.json";
import type { FormationMember, ManualFormation } from "./api";
import { emptyLoadout } from "./EquipmentBuilder";
import { emptyAccessoryLoadout } from "./AccessoryBuilder";
export { talents };
export const mainName = (formation: ManualFormation) =>
  formation.main?.name?.trim() || "Main";
export const mainTalent = (id?: string | null) =>
  talents.find((t) => t.id === id);
export function mainMember(f: ManualFormation): FormationMember {
  const m = f.main;
  return {
    member_id: 0,
    build: {
      profile: {
        character_id: "main:" + (m?.talent ?? "none"),
        nature: "NONE",
        awakening_stage: "BASE",
      },
      equipment: { ...emptyLoadout(), ...m?.equipment },
      accessories: { ...emptyAccessoryLoadout(), ...m?.accessories },
      pvp: m?.pvp ?? undefined,
    },
  };
}
export function changeTalent(
  f: ManualFormation,
  talent: string | null,
): ManualFormation {
  return { ...f, main: { ...f.main, talent } };
}
