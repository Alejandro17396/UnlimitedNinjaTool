import type { Bonus, NinjaBuildDraft } from "./api";
import type {
  ConcreteBuildPresentation,
  ConcreteGear,
} from "./ninjaGeneratorApi";

// Test-only read models: the frontend presents these states, never derives them from selections.
export function concretePresentation(
  build: NinjaBuildDraft,
  amount = "12",
  inactive = "",
): ConcreteBuildPresentation {
  const bonus = (label: string): Bonus => ({
    heading: label,
    stage: "BASE",
    rows: [],
    source_text: label,
    display_text: `${label} bonus`,
    editorial_notes: [],
    piece_ids: [],
  });
  const families = [
    ["FORCE", ["HEADBAND", "NECKLACE"]],
    ["CHAKRA", ["PENDANT", "AMULET"]],
    ["AGILITY", ["BANGLE", "BRACELET"]],
    ["POWER", ["GLOVES", "RING"]],
  ] as const;
  function gear(
    loadout: NinjaBuildDraft["equipment"] | NinjaBuildDraft["accessories"],
    accessories: boolean,
  ): ConcreteGear {
    const slots = Object.entries(loadout).map(([slot, s]) => ({
      slot: slot.toUpperCase(),
      slot_label: slot[0].toUpperCase() + slot.slice(1),
      issue: null,
      asset_id: s ? `asset:${s.set_id}:${s.piece_id}` : null,
      pair_family: accessories
        ? (families.find(([, slots]) =>
            slots.some((s) => s === slot.toUpperCase()),
          )?.[0] ?? null)
        : null,
      selection: s
        ? {
            ...s,
            set_name: s.set_id === "e" ? "Equipment" : "Accessories",
            piece_name:
              slot === "weapon"
                ? "Kunai"
                : slot[0].toUpperCase() + slot.slice(1),
            stage_label: s.stage,
          }
        : null,
    }));
    return {
      slots,
      previews: slots
        .filter((p) => p.selection)
        .map((p) => {
          const s = p.selection!;
          const family = families.find(([, slots]) =>
            slots.some((slot) => slot === p.slot),
          )?.[0];
          const active = family !== inactive;
          return {
            slot: p.slot,
            ...s,
            name: s.piece_name,
            contribution: [
              { label: "Static contribution", value: amount, growth: null },
            ],
            set_progress: { current: 6, required: 6 },
            bonuses: [
              {
                kind: "PAIR",
                label: `${family ?? "6-piece"} bonus`,
                threshold: null,
                current: active ? 2 : 1,
                required: 2,
                state: active ? "ACTIVE" : "INCOMPLETE",
                reason: active ? null : "Different sets",
                note: null,
                effective_stage: active ? s.stage : null,
                effective_stage_label: active ? s.stage : null,
                support: "FULL",
                active: active ? bonus(family ?? "6-piece") : null,
                potential: null,
              },
            ],
          };
        }),
    };
  }
  return {
    equipment: gear(build.equipment, false),
    accessories: gear(build.accessories, true),
    pairs: families.map(([family, slots]) => ({
      family,
      category: family,
      slots: slots.map((s) => s[0] + s.slice(1).toLowerCase()),
      state: family === inactive ? "DIFFERENT_SETS" : "ACTIVE",
      active: family !== inactive,
      reason: family === inactive ? "Different sets" : null,
      set_id: family === inactive ? null : "a",
      set_name: family === inactive ? null : "Accessories",
      stage: family === inactive ? null : "BASE",
      stage_label: family === inactive ? null : "BASE",
      support: "FULL",
      bonus: null,
    })),
  };
}
