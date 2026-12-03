import type {
  CardBonuses,
  EquipmentOption,
  FormationMember,
  ManualFormation,
  NinjaBuildDraft,
  PvpStats,
  WeaponRule,
} from "./api";
import { sameSelection, selectionOf } from "./selections";

export type ReadingAnchor = {
  readings?: PvpStats;
  bonuses: CardBonuses;
  fixed?: boolean;
};
export type Anchors = Record<number, ReadingAnchor>;

export function projectReadings(
  anchor: ReadingAnchor,
  bonuses: CardBonuses,
): PvpStats | undefined {
  if (!anchor.readings || anchor.fixed) return anchor.readings;
  const readings = { ...anchor.readings };
  const keys = new Set([
    ...Object.keys(anchor.bonuses),
    ...Object.keys(bonuses),
  ] as (keyof CardBonuses)[]);
  for (const key of keys) {
    const start = anchor.readings[key];
    if (start == null) continue;
    const [oldBase, oldExtra] = anchor.bonuses[key] ?? [0, 0];
    const [newBase, newExtra] = bonuses[key] ?? [0, 0];
    let ordinary = newBase - oldBase;
    if (
      (key === "crit_rate_bps" || key === "counter_rate_bps") &&
      ordinary > 0
    ) {
      ordinary = Math.min(ordinary, Math.max(0, 9000 - (start - oldExtra)));
    }
    readings[key] = Math.max(0, start + ordinary + newExtra - oldExtra);
  }
  return readings;
}

export function updateBuild(
  team: ManualFormation,
  id: number,
  build: NinjaBuildDraft,
): ManualFormation {
  if (id === 0)
    return {
      ...team,
      main: {
        ...team.main,
        pvp: build.pvp,
        equipment: build.equipment,
        accessories: build.accessories,
      },
    };
  return {
    ...team,
    members: team.members.map((m) =>
      m?.member_id === id ? { ...m, build } : m,
    ),
  };
}

export const searchKey = (name: string) =>
  name.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();
export const isMember = (m: FormationMember | null): m is FormationMember =>
  m !== null;
export function permittedWeapon(piece: EquipmentOption, rules?: WeaponRule[]) {
  return (
    !piece.weapon_kind ||
    !rules?.some(
      (r) => r.kind === piece.weapon_kind && r.compatibility === "INCOMPATIBLE",
    )
  );
}
export function adaptWeapon(
  build: NinjaBuildDraft,
  pieces: EquipmentOption[],
  rules: WeaponRule[],
) {
  const weapon = pieces.find((p) => sameSelection(p, build.equipment.weapon));
  if (!weapon || permittedWeapon(weapon, rules)) return build;
  const replacement = pieces.find(
    (p) =>
      p.slot === "WEAPON" &&
      p.set_id === weapon.set_id &&
      p.stage === weapon.stage &&
      permittedWeapon(p, rules),
  );
  return {
    ...build,
    equipment: {
      ...build.equipment,
      weapon: replacement ? selectionOf(replacement) : null,
    },
  };
}
