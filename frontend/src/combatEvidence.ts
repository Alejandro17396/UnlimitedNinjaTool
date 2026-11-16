// Read-only interpretation of a bonus. No defaults from the battle engine are applied here.
export type Data = Record<string, unknown>;
export const record = (x: unknown): Data =>
  x && typeof x === "object" && !Array.isArray(x) ? (x as Data) : {};
const text = (x: unknown) =>
  typeof x === "string" && x.trim() ? x.trim() : undefined;
const number = (...xs: unknown[]) =>
  xs.find((x): x is number => typeof x === "number" && Number.isFinite(x));
const list = (x: unknown) => (Array.isArray(x) ? x : x == null ? [] : [x]);
export const nameOf = (x: unknown) =>
  (text(x) ?? "")
    .replace(/^(stat|status):/, "")
    .replace(/_/g, " ")
    .toLowerCase()
    .replace(/\b\w/g, (c) => c.toUpperCase())
    .replace(/\bHp\b/g, "HP")
    .replace(/\bCc\b/g, "CC");
function triggerOf(raw: unknown) {
  const s = text(raw)?.toUpperCase().replace(/[ -]/g, "_");
  if (!s) return undefined;
  if (s.includes("SKILL") && /^(AFTER|ON)_/.test(s)) return "ON_SKILL";
  if (
    s === "ON_ATTACKED" ||
    /^AFTER_.*(ATTACKED|RECEIVED_ATTACK|ATTACK_RECEIVED)$/.test(s)
  )
    return "ON_ATTACKED";
  if (s === "AFTER_ATTACK") return "ON_ATTACK";
  return s;
}
function sideOf(x: unknown) {
  const s = String(x ?? "").toUpperCase();
  if (/ATTACKER/.test(s)) return "ATTACKER";
  if (/ENEM/.test(s)) return "ENEMY";
  if (/ALL(Y|I)/.test(s)) return "ALLY";
  if (/SELF|WEARER|CARRIER/.test(s)) return "SELF";
  return undefined;
}
function rolesOf(x: unknown) {
  const values = list(x)
    .map((v) =>
      String(v)
        .toUpperCase()
        .replace(/^SUPPORTERS?$/, "SUPPORT")
        .replace(/^ASSAULT(?:ERS?)?$/, "ASSAULTER"),
    )
    .sort();
  return values.length ? values.join(", ") : undefined;
}
function selector(x: Data) {
  const target = record(x.target),
    norm = record(x.normalized_selector);
  const code = text(x.target) ?? "";
  const side =
    sideOf(target.side ?? norm.team ?? target.pool ?? x.target_team ?? code) ??
    sideOf(target.kind) ??
    sideOf(x.target_raw);
  const kind =
    text(target.selection ?? target.selector ?? target.kind ?? norm.kind) ??
    (code.startsWith("RANDOM")
      ? "RANDOM"
      : code.includes("LOWEST")
        ? "LOWEST"
        : undefined);
  return {
    side,
    selection: kind?.replace(/^(ALL_VALID|ALL_ELIGIBLE_ROLES|WEARER)$/, "ALL"),
    count: number(
      target.quantity,
      target.count,
      norm.requested_count,
      x.count,
      x.target_count,
    ),
    roles: rolesOf(
      target.roles ??
        target.roles_raw ??
        target.role ??
        (code.includes("ASSAULTER") ? "ASSAULTER" : undefined),
    ),
    natures: rolesOf(target.natures ?? target.chakra_natures ?? target.nature),
    sex: text(target.sex ?? norm.sex),
    valueMode: text(target.value_mode ?? norm.value_mode),
    includeSelf:
      side === "ALLY"
        ? (target.include_self ??
          target.include_wearer ??
          target.self_eligible_if_matching ??
          target.self_eligible ??
          x.include_self ??
          norm.include_self)
        : undefined,
    rank: text(target.ranking_key ?? norm.ranking_key),
    direction: text(target.ranking_direction ?? norm.ranking_direction),
  };
}
export interface Outcome {
  kind: string;
  id?: string;
  value?: number;
  basis?: string;
  label: string;
  operation?: string;
  damageType?: string;
  removal?: string;
}
export interface Evidence {
  outcomes: Outcome[];
  trigger?: string;
  target: ReturnType<typeof selector>;
  targetText?: string;
  chance?: number;
  chanceScope?: string;
  publishedPercentage?: {
    value: number;
    semantics: "CC_PERCENTAGE_UNRESOLVED";
  };
  rounds?: number;
  clause: string;
  data: Data;
  locator?: string;
}
function base(x: Data, clause: string): Omit<Evidence, "outcomes"> {
  return {
    trigger: triggerOf(x.trigger ?? x.normalized_trigger ?? x.trigger_raw),
    target: selector(x),
    targetText: text(x.target_raw ?? x.target),
    chance: number(x.chance_percent, x.chance),
    chanceScope: text(x.chance_scope ?? x.roll_scope),
    rounds: number(
      x.duration_rounds,
      x.rounds,
      record(x.lifetime).duration_rounds,
    ),
    clause,
    data: x,
  };
}
function outcomes(x: Data): Outcome[] {
  const kind = text(x.type ?? x.kind);
  const status = text(
    x.canonical_status_id ??
      x.status_id ??
      x.canonical_status_name ??
      x.raw_status_name ??
      x.normalized_status ??
      x.status_raw ??
      x.status,
  );
  const dmg = record(x.normalized_damage);
  const stats = list(
    x.normalized_stat_modifiers ??
      x.normalized_stat_modifiers_per_threshold ??
      x.stat_ids ??
      x.stats ??
      x.stat_id ??
      x.normalized_effect_stat,
  );
  const intensity = number(
    x.magnitude,
    x.magnitude_percent,
    x.strength_percent,
    record(x.intensity).value,
  );
  if (status && (!kind || ["APPLY_STATUS", "APPLY_DOT"].includes(kind))) {
    return [
      {
        kind: kind ?? "APPLY_STATUS",
        id: status,
        value: intensity ?? number(x.coefficient_percent),
        label: nameOf(status),
        removal: text(x.removal_policy),
      },
    ];
  }
  if (stats.length)
    return stats.map((s) => {
      const stat = record(s),
        id = text(stat.stat_id ?? stat.stat ?? s);
      return {
        kind: kind ?? "MODIFY_STAT",
        id,
        value: number(
          stat.value,
          stat.increment_percent_points,
          x.value,
          x.strength_percent,
          x.increment_percent_points,
          x.observed_increment_percent,
        ),
        label: nameOf(id) || nameOf(kind),
        operation:
          x.operation === "ADD" && /PERCENT/.test(String(x.unit))
            ? "ADD_PERCENT_POINTS"
            : text(x.operation)?.replace("PERCENTAGE_POINTS", "PERCENT_POINTS"),
      };
    });
  const heal = record(x.heal_basis),
    basis =
      text(
        x.basis ??
          x.damage_basis ??
          x.damage_base ??
          dmg.basis ??
          heal.type ??
          text(x.heal_basis) ??
          x.percent_basis,
      ) ?? (x.strategy_attack_percent != null ? "STRATEGY_ATTACK" : undefined);
  const action =
    kind ??
    text(x.normalized_action) ??
    (basis || Object.keys(dmg).length ? "DEAL_DAMAGE" : undefined);
  const display = text(
    record(x.damage_resistance_per_threshold).canonical_concept ??
      x.effect_raw ??
      x.action_raw ??
      x.effect,
  );
  return [
    {
      kind: action === "DAMAGE" ? "DEAL_DAMAGE" : (action ?? "DOCUMENTED"),
      damageType: text(x.damage_type),
      value: number(
        x.coefficient_percent,
        dmg.coefficient_percent,
        x.strategy_attack_percent,
        x.coefficient,
        x.heal_percent,
        x.percent,
        x.value,
        x.observed_increment_percent,
        intensity,
      ),
      basis: basis?.replace(/^(SOURCE_|WEARER_ACTUAL_)/, ""),
      label:
        (display && !display.match(/\d+%/) ? display : undefined) ??
        nameOf(dmg.damage_type ?? x.damage_type ?? action),
    },
  ];
}
export function ruleEvidence(rule: Data, action: Data): Evidence {
  return {
    ...base(rule, ""),
    data: { ...rule, ...action },
    rounds: number(
      action.duration_rounds,
      record(rule.lifetime).duration_rounds,
    ),
    outcomes: outcomes(action),
  };
}
export function documents(raw: unknown): {
  entries: Evidence[];
  malformed: boolean;
} {
  if (raw == null) return { entries: [], malformed: false };
  try {
    const d = record(typeof raw === "string" ? JSON.parse(raw) : raw);
    const rows = ["effects", "mechanics", "conditional_plan"].flatMap((key) =>
      list(d[key]).map((value, i) => ({
        x: record(value),
        locator: `${key}[${i}]`,
      })),
    );
    if (d.mechanic) rows.push({ x: record(d.mechanic), locator: "mechanic" });
    if (d.normalized_trigger || d.trigger) rows.push({ x: d, locator: "$" });
    return {
      entries: rows
        .filter(
          ({ x }) =>
            (x.trigger !== "ALWAYS" || list(x.conditions).length > 0) &&
            Object.keys(x).length,
        )
        .map(({ x, locator }) => ({
          ...base(
            x,
            text(x.raw_text ?? x.raw_source_clause ?? x.source_clause_raw) ??
              "",
          ),
          outcomes: outcomes(x),
          locator,
        })),
      malformed: false,
    };
  } catch {
    return { entries: [], malformed: true };
  }
}
// D-015: the Intake field is named chance_percent, but the player could
// confirm only the printed percentage for this Charm. Keep the source intact.
export function interpretSetPercentage(
  e: Evidence,
  setId: unknown,
  pieces: unknown,
): Evidence {
  if (
    setId === "equipment_set:arcane" &&
    pieces === 6 &&
    e.chance != null &&
    e.outcomes.some(
      (o) => o.kind === "APPLY_STATUS" && nameOf(o.id) === "Charm",
    )
  ) {
    return {
      ...e,
      publishedPercentage: {
        value: e.chance,
        semantics: "CC_PERCENTAGE_UNRESOLVED",
      },
      chance: undefined,
      chanceScope: undefined,
    };
  }
  return e;
}
function agrees(a: unknown, b: unknown) {
  return a == null || b == null || a === b;
}
export function sameAction(doc: Evidence, a: Outcome, rule: Evidence) {
  const b = rule.outcomes[0];
  if (
    !a.kind ||
    a.kind === "DOCUMENTED" ||
    doc.publishedPercentage != null ||
    a.kind !== b.kind ||
    a.id !== b.id ||
    !doc.trigger ||
    doc.trigger !== rule.trigger ||
    !doc.target.side ||
    doc.target.side !== rule.target.side
  )
    return false;
  return (
    (Object.keys(doc.target) as (keyof Evidence["target"])[]).every((k) =>
      agrees(doc.target[k], rule.target[k]),
    ) &&
    (doc.chance == null || doc.chance === rule.chance) &&
    agrees(doc.chanceScope, rule.chanceScope) &&
    agrees(doc.rounds, rule.rounds) &&
    agrees(a.value, b.value) &&
    agrees(a.basis, b.basis) &&
    agrees(a.operation, b.operation) &&
    agrees(a.damageType, b.damageType) &&
    agrees(a.removal, b.removal) &&
    agrees(
      triggerOf(
        doc.data.timing === "IMMEDIATE" ? doc.trigger : doc.data.timing,
      ),
      triggerOf(rule.data.resolution_timing),
    ) &&
    JSON.stringify(doc.data.conditions ?? []) ===
      JSON.stringify(rule.data.conditions ?? [])
  );
}

// The original may wrap mid-sentence. Only a clause beginning with an event (or a
// damage clause ending with one) is evidence; "Bonus damage after attack" is a stat.
export function sourceEvents(original: string): Evidence[] {
  const start =
    /(?:^|[\n.,;]\s*)\s*((?:after\s+(?:(?:be(?:en)?|being)\s+attacked|getting hit|attacked|attack\b|(?:using|releas\w*)?\s*(?:a\s+|the\s+)?skill)|when\s+(?:attacked|hit)|(?:for\s+)?every\s+\d+%?\s+HP\s+loss|deals?\b(?=[^\n.]*after\b)))/gim;
  const matches = [...original.matchAll(start)];
  return matches.flatMap((m, i) => {
    const begin = m.index! + m[0].indexOf(m[1]);
    const clause = original
      .slice(begin, matches[i + 1]?.index)
      .split(/\n\s*\n/)[0]
      .trim();
    const flat = clause.replace(/\s+/g, " ");
    // Preserve a second action/recipient introduced under the first trigger.
    const parts = flat.split(
      /(?:,\s*|\s+and\s+)(?=(?:(?:ha(?:s|ve)\s+(?:a\s+)?)?\d+(?:\.\d+)?%\s+chances?\s+to\s+|(?:makes?|puts?|gives?|recovers?|heals?|dispels?|cleanses?|deals?)[ \t]+))/i,
    );
    if (
      parts.length > 1 &&
      !/\b(state|rounds?|buffs?|debuffs?|damage|HP|crit|rate|defen[cs]e)\b/i.test(
        parts[0].replace(m[1], ""),
      )
    )
      parts[0] += ", " + parts.splice(1, 1)[0];
    return parts.map((flat) => {
      const status = flat
        .match(/(?:enter(?:s)?|into)\s+([\w -]+?)\s+state\b/i)?.[1]
        ?.trim();
      const target =
        flat.match(
          /(ally with the (?:highest|lowest) [\w ]+?)\s+enter/i,
        )?.[1] ??
        flat.match(
          /\b((?:\d+\s+random\s+|all\s+)?(?:allies|ally|enemies|enemy|self))\b/i,
        )?.[1];
      const event = /^deals?/i.test(m[1])
        ? (clause.match(/\bafter\b[^.\n]*/i)?.[0] ?? "")
        : m[1];
      const x: Data = {
        trigger: /skill/i.test(event)
          ? "ON_SKILL"
          : /loss/i.test(event)
            ? "HP_LOSS_THRESHOLD"
            : /attacked|hit/i.test(event)
              ? "ON_ATTACKED"
              : /attack/i.test(event)
                ? "ON_ATTACK"
                : undefined,
        target_raw: target,
        status,
        raw_text: clause,
      };
      const count = target?.match(/^(\d+) random/i);
      if (count) x.target = { selection: "RANDOM", count: Number(count[1]) };
      const pct = flat.match(/(\d+(?:\.\d+)?)%\s*chance/i),
        duration = flat.match(/(\d+)\s+rounds?\b/i),
        magnitude = flat.match(/state\s*\(\s*(\d+(?:\.\d+)?)%\s*\)/i);
      if (pct) x.chance_percent = Number(pct[1]);
      if (duration) x.duration_rounds = Number(duration[1]);
      if (magnitude) x.magnitude_percent = Number(magnitude[1]);
      return {
        ...base(x, parts.length === 1 ? clause : flat),
        outcomes: outcomes(x),
      };
    });
  });
}
