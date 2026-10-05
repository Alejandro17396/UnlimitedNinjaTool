/**
 * A stand-in for the Rust Formation commands, for the React tests. It answers what Rust answers
 * (composition outcomes with reasons and replacement candidates, a whole-Formation evaluation with
 * source and recipient, saved Formations) with the same shapes, so that these tests exercise the
 * React side of the contract: what is asked, when, and how the answer is presented. The real rules
 * are tested in Rust.
 */
import type {
  AccessoryLoadout,
  ChangeOutcome,
  EquipmentLoadout,
  FormationEvaluation,
  FormationIssue,
  FormationMemberResult,
  ManualFormation,
  MemberSource,
  NinjaBuildDraft,
  NinjaOptions,
  SavedFormation,
  Summary,
} from "./api";

const cap = (s: string) => s[0].toUpperCase() + s.slice(1).toLowerCase();
export const stageLabel = (stage: string) =>
  stage === "BASE" ? "No awakening" : `Awakening ${stage.slice(2)}`;

type Role = "SUPPORT" | "ASSAULTER" | "VANGUARD";
const ninja = (
  id: string,
  name: string,
  role: Role,
  combat: "GENJUTSU" | "TAIJUTSU" | "NINJUTSU",
): Summary => ({
  id: `ninja:${id}`,
  name,
  role: cap(role),
  role_code: role,
  combat_type: cap(combat),
  combat_type_code: combat,
  rating: "SSR",
  awakening_stages: ["BASE", "AW1", "AW2"],
  portrait_id: null,
});
export const ninjas: Summary[] = [
  ninja("natsu", "Natsu Dragneel", "SUPPORT", "GENJUTSU"),
  ninja("nezuko", "Kamado Nezuko", "SUPPORT", "GENJUTSU"),
  ninja("sakura", "Sakura Haruno", "SUPPORT", "GENJUTSU"),
  ninja("hinata", "Hinata Hyuga", "SUPPORT", "TAIJUTSU"),
  ninja("shodai", "Shodai Hokage", "ASSAULTER", "TAIJUTSU"),
  ninja("jigen", "Otsutsuki Jigen", "ASSAULTER", "TAIJUTSU"),
  ninja("gaara", "Gaara", "VANGUARD", "NINJUTSU"),
  ninja("onoki", "Onoki", "VANGUARD", "NINJUTSU"),
];
export const byId = (id: string) => ninjas.find((n) => n.id === id)!;
export const roleOf = (id: string) => byId(id)?.role_code as Role | undefined;

export const optionsOf = (id: string): NinjaOptions => {
  const n = byId(id);
  return {
    character_id: id,
    name: n.name,
    portrait_id: null,
    role: { code: n.role_code!, label: n.role! },
    combat_type: { code: n.combat_type_code!, label: n.combat_type! },
    rating: n.rating ?? null,
    attributes: [
      {
        code: "FORCE",
        label: "Force",
        stat_id: "stat:force",
        value: 44000,
        growth: 44,
      },
      {
        code: "CHAKRA",
        label: "Chakra",
        stat_id: "stat:chakra",
        value: 22000,
        growth: 22,
      },
      {
        code: "AGILITY",
        label: "Agility",
        stat_id: "stat:agility",
        value: 42000,
        growth: 42,
      },
      {
        code: "POWER",
        label: "Power",
        stat_id: "stat:power",
        value: 400000,
        growth: 40,
      },
    ],
    awakening_stages: n.awakening_stages!.map((stage) => ({
      stage,
      label: stageLabel(stage),
    })),
    natures: ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"].map(
      (code) => ({
        code,
        label: cap(code),
      }),
    ),
    weapon_rules: [],
  };
};

export const blankEquipment = (): EquipmentLoadout => ({
  weapon: null,
  armor: null,
  headband: null,
  cloak: null,
  boots: null,
  belt: null,
});
export const blankAccessories = (): AccessoryLoadout => ({
  headband: null,
  necklace: null,
  pendant: null,
  amulet: null,
  bangle: null,
  bracelet: null,
  gloves: null,
  ring: null,
});
export const startingBuild = (characterId: string): NinjaBuildDraft => ({
  profile: {
    character_id: characterId,
    nature: "NONE",
    awakening_stage: "BASE",
  },
  equipment: blankEquipment(),
  accessories: blankAccessories(),
});
export const equipmentOptions = ["BASE", "R2"].flatMap((stage) =>
  ["armor", "headband"].map((kind) => ({
    set_id: "equipment_set:yin_yang",
    set_name: "Yin-Yang",
    piece_id: `equipment_piece:yin_yang_${kind}`,
    stage,
    slot: kind.toUpperCase(),
    weapon_kind: null,
    name: cap(kind),
    stats: [{ label: "Recorded stat", value: "82000", growth: null }],
    asset_id: null,
  })),
);
export const equipmentSelection = (kind: string, stage = "R2") => ({
  set_id: "equipment_set:yin_yang",
  piece_id: `equipment_piece:yin_yang_${kind}`,
  stage,
});

export const count = (l: object) => Object.values(l).filter(Boolean).length;
const members = (f: ManualFormation) => f.members.flatMap((m) => m ?? []);

/** The composition rules, as Rust applies them: capacities, one character once, final state. */
const capacity: Record<Role, number> = {
  SUPPORT: 3,
  ASSAULTER: 2,
  VANGUARD: 1,
};
export function composition(
  entries: { member_id: number; character_id: string }[],
  names: (id: string) => string,
): FormationIssue[] {
  const issues: FormationIssue[] = [];
  const issue = (code: string, message: string, ids: number[]) =>
    issues.push({
      scope: "FORMATION",
      member_id: null,
      position: null,
      member_ids: ids,
      slot: null,
      code,
      message,
      blocking: true,
    });
  if (entries.length > 4)
    issue(
      "TOO_MANY_MEMBERS",
      `A Formation has 4 editable positions and this would be ${entries.length} members`,
      [],
    );
  for (const role of ["SUPPORT", "ASSAULTER", "VANGUARD"] as Role[]) {
    const holders = entries.filter((e) => roleOf(e.character_id) === role);
    if (holders.length > capacity[role])
      issue(
        "ROLE_CAPACITY_EXCEEDED",
        `${cap(role)} allows ${capacity[role]} in a Formation and this would be ${holders.length}: ${holders.map((h) => names(h.character_id)).join(", ")}`,
        holders.map((h) => h.member_id),
      );
  }
  for (const e of entries) {
    const same = entries.filter((o) => o.character_id === e.character_id);
    if (same.length > 1 && e === same[0])
      issue(
        "DUPLICATE_CHARACTER",
        `${names(e.character_id)} is in the Formation more than once`,
        same.map((s) => s.member_id),
      );
  }
  return issues;
}

export function addMember(
  f: ManualFormation,
  source: MemberSource,
): ChangeOutcome {
  const build =
    source.kind === "CATALOGUE"
      ? startingBuild(source.character_id)
      : source.build;
  const next = structuredClone(f);
  const id = next.next_member_id++;
  const entries = [
    ...members(f).map((m) => ({
      member_id: m.member_id,
      character_id: m.build.profile.character_id,
    })),
    { member_id: id, character_id: build.profile.character_id },
  ];
  const names = (cid: string) => byId(cid)?.name ?? cid;
  const issues = composition(entries, names);
  const free = f.members.findIndex((m) => m === null);
  if (!issues.length && free >= 0) {
    next.members[free] = { member_id: id, build };
    return {
      status: "ACCEPTED",
      formation: next,
      member_id: id,
      issues: [],
      replace_candidates: [],
    };
  }
  const candidates = members(f)
    .filter(
      (m) =>
        !composition(
          [
            ...members(f)
              .filter((o) => o.member_id !== m.member_id)
              .map((o) => ({
                member_id: o.member_id,
                character_id: o.build.profile.character_id,
              })),
            { member_id: id, character_id: build.profile.character_id },
          ],
          names,
        ).length,
    )
    .map((m) => ({
      member_id: m.member_id,
      position: f.members.findIndex((o) => o?.member_id === m.member_id),
      character_id: m.build.profile.character_id,
      name: names(m.build.profile.character_id),
      portrait_id: null,
      role: {
        code: roleOf(m.build.profile.character_id)!,
        label: cap(roleOf(m.build.profile.character_id)!),
      },
    }));
  return {
    status: "REJECTED",
    formation: null,
    member_id: null,
    issues,
    replace_candidates: candidates,
  };
}
export function replaceMember(
  f: ManualFormation,
  memberId: number,
  source: MemberSource,
): ChangeOutcome {
  const build =
    source.kind === "CATALOGUE"
      ? startingBuild(source.character_id)
      : source.build;
  const position = f.members.findIndex((m) => m?.member_id === memberId);
  if (position < 0)
    throw {
      code: "MEMBER_NOT_FOUND",
      message: `The Formation has no member ${memberId}`,
    };
  if (JSON.stringify(f.members[position]!.build) === JSON.stringify(build))
    return {
      status: "UNCHANGED",
      formation: f,
      member_id: memberId,
      issues: [],
      replace_candidates: [],
    };
  const next = structuredClone(f);
  const id = next.next_member_id++;
  const entries = [
    ...members(f)
      .filter((m) => m.member_id !== memberId)
      .map((m) => ({
        member_id: m.member_id,
        character_id: m.build.profile.character_id,
      })),
    { member_id: id, character_id: build.profile.character_id },
  ];
  const issues = composition(entries, (cid) => byId(cid)?.name ?? cid);
  if (issues.length)
    return {
      status: "REJECTED",
      formation: null,
      member_id: null,
      issues,
      replace_candidates: [],
    };
  next.members[position] = { member_id: id, build };
  return {
    status: "ACCEPTED",
    formation: next,
    member_id: id,
    issues: [],
    replace_candidates: [],
  };
}
export function removeMember(
  f: ManualFormation,
  memberId: number,
): ChangeOutcome {
  const next = structuredClone(f);
  const position = next.members.findIndex((m) => m?.member_id === memberId);
  next.members[position] = null;
  return {
    status: "ACCEPTED",
    formation: next,
    member_id: memberId,
    issues: [],
    replace_candidates: [],
  };
}
export function moveMember(
  f: ManualFormation,
  memberId: number,
  to: number,
): ChangeOutcome {
  const next = structuredClone(f);
  const from = next.members.findIndex((m) => m?.member_id === memberId);
  [next.members[from], next.members[to]] = [
    next.members[to],
    next.members[from],
  ];
  return {
    status: "ACCEPTED",
    formation: next,
    member_id: memberId,
    issues: [],
    replace_candidates: [],
  };
}

const row = (id: number, stat: string, value: string, source: string) => ({
  id: String(id),
  stat,
  value,
  operation: "Add Percent Points",
  cap: "Not specified",
  stacking: "Additive",
  source,
});
/** Every member gives +20% Attack to every other member and +30% to itself, from its Ninja. */
export function evaluateFormation(f: ManualFormation): FormationEvaluation {
  const all = members(f);
  const results: FormationMemberResult[] = all.map((m) => {
    const n = byId(m.build.profile.character_id);
    const eq = count(m.build.equipment);
    const ac = count(m.build.accessories);
    const mine = all.map((s) => ({ s, own: s.member_id === m.member_id }));
    const ledger = mine.map(({ s, own }, i) => ({
      ...row(
        i,
        "Attack",
        own ? "+30%" : "+20%",
        `${byId(s.build.profile.character_id).name} · Talent`,
      ),
      origin: "NINJA" as const,
      provenance: { origin: "NINJA" as const },
      source_member_id: s.member_id,
      source_member_name: byId(s.build.profile.character_id).name,
      recipient_member_id: m.member_id,
      scope: own ? ("OWN" as const) : ("FORMATION" as const),
      flagged: false,
    }));
    const total = ledger.reduce(
      (sum, c) => sum + Number(c.value.replace(/[+%]/g, "")),
      0,
    );
    return {
      member_id: m.member_id,
      position: f.members.findIndex((o) => o?.member_id === m.member_id),
      status: "VALID",
      issues: [],
      ninja: {
        character_id: n.id,
        name: n.name,
        portrait_id: null,
        role: { code: n.role_code!, label: n.role! },
        combat_type: { code: n.combat_type_code!, label: n.combat_type! },
        rating: "SSR",
        nature: {
          code: m.build.profile.nature,
          label: cap(m.build.profile.nature),
        },
        awakening: {
          stage: m.build.profile.awakening_stage,
          label: stageLabel(m.build.profile.awakening_stage),
        },
        awakening_available: true,
        attributes: optionsOf(n.id).attributes,
        evaluated: true,
        nature_selector_effects: 0,
        static_contributions: 1,
      },
      equipment: {
        equipped: eq,
        total: 6,
        complete: eq === 6,
        evaluated: true,
        slots: [],
        summary: [],
        active_bonuses: [],
        previews: [],
      },
      accessories: {
        equipped: ac,
        total: 8,
        complete: ac === 8,
        evaluated: true,
        slots: [],
        summary: [],
        pairs: [],
        full_set: null,
        active_bonuses: [],
        previews: [],
      },
      summary: [
        {
          ...row(0, "Attack", `+${total}%`, `${ledger.length} contributions`),
          ledger_indices: ledger.map((_, i) => i),
          groups: mine.map(({ s, own }, i) => ({
            source_member_id: s.member_id,
            source_member_name: byId(s.build.profile.character_id).name,
            own,
            origin: "NINJA" as const,
            value: own ? "+30%" : "+20%",
            ledger_indices: [i],
          })),
        },
      ],
      ledger,
      immunities: [],
      own_pending: [m.member_id * 10],
      ally_pending: all
        .filter((o) => o.member_id !== m.member_id)
        .map((o) => o.member_id * 10),
      unresolved_stats: [],
      warnings: [],
    };
  });
  return {
    status: "VALID",
    issues: [],
    members: results,
    pending: all.map((m) => ({
      id: m.member_id * 10,
      source_member_id: m.member_id,
      source_member_name: byId(m.build.profile.character_id).name,
      origin: "NINJA" as const,
      provenance: { origin: "NINJA" as const },
      source: `${byId(m.build.profile.character_id).name} · Talent`,
      support: "FULL",
      timing: "IMMEDIATE",
      reasons: [
        {
          code: "RANKING_SELECTOR",
          category: "SELECTION",
          explanation: "Targets are chosen by ranking.",
        },
      ],
      rows: [],
    })),
    warnings: [],
  };
}

let savedIds = 0;
export const resetSavedFormations = () => {
  savedIds = 0;
};
export const savedFormationRow = (
  name: string,
  formation: ManualFormation,
  extra: Partial<SavedFormation> = {},
): SavedFormation => ({
  id: extra.id ?? ++savedIds,
  kind: "formation",
  name,
  created_at: "2026-10-05T10:00:00Z",
  updated_at: "2026-10-05T10:00:00Z",
  status: "READY",
  can_apply: true,
  issue_count: 0,
  issues: [],
  member_count: members(formation).length,
  members: members(formation).map((m) => {
    const n = byId(m.build.profile.character_id);
    return {
      member_id: m.member_id,
      position: formation.members.findIndex(
        (o) => o?.member_id === m.member_id,
      ),
      ninja: {
        character_id: n.id,
        name: n.name,
        portrait_id: null,
        role: { code: n.role_code!, label: n.role! },
        combat_type: { code: n.combat_type_code!, label: n.combat_type! },
        nature: {
          code: m.build.profile.nature,
          label: cap(m.build.profile.nature),
        },
        awakening_stage: m.build.profile.awakening_stage,
        awakening_label: stageLabel(m.build.profile.awakening_stage),
      },
      equipment: {
        equipped: count(m.build.equipment),
        total: 6,
        complete: false,
        slots: [],
        summary: [],
      },
      accessories: {
        equipped: count(m.build.accessories),
        total: 8,
        complete: false,
        slots: [],
        summary: [],
      },
    };
  }),
  ...extra,
});
