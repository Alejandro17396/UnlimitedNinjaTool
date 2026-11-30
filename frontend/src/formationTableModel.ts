import type {
  ComparisonItem,
  CoverageTerms,
  NumericKey,
  FormationMemberProfile,
  FormationVisualMember,
  PackageQuery,
  SourceOccurrence,
  StatDirections,
  FormationDifferences,
} from "./comparisonApi";
import { stableKey, compareStatKeys } from "./formationComparisonPresentation";
import { matchesTheme, type StatTheme } from "./playerStatThemes";

export type Origin = "exclusive" | "aura" | "teammates" | "enemy" | "allies";
export type Facet = Origin | "all";
export interface TableOptions {
  individual: boolean;
  layers: boolean;
  layersOnly: boolean;
  facet: Facet;
  theme: StatTheme;
  profile?: { nature: string; role: string; opponentRole: string };
}
type Term = SourceOccurrence["terms"][number];
export interface Contribution {
  ref: string;
  provider: string;
  origin: Origin;
  signature: string;
  value: number;
  source: Record<string, unknown>;
  reasons: string[];
}
interface Entry {
  id: string;
  key: NumericKey;
  parts: Contribution[];
  pending: Contribution[];
  value: number;
}
export interface Witness {
  allies: PackageQuery[];
  enemies: PackageQuery[];
}
export interface Case {
  a?: Entry;
  b?: Entry;
  witnesses: Witness[];
  partial: boolean;
  opponentMismatch?: boolean;
  missing?: { a: boolean; b: boolean };
}
export interface RosterGroup {
  value: number | null;
  entry?: Entry;
  members: FormationVisualMember[];
  incomplete: boolean;
}
export interface BoardRow {
  id: string;
  key: NumericKey;
  cases: Case[];
  different: boolean;
  roster?: { a: RosterGroup[]; b: RosterGroup[]; differentOpponents: boolean };
}

function registry(item: ComparisonItem) {
  const members = item.metadata.members as FormationVisualMember[];
  const index = new Map<
    string,
    { o: SourceOccurrence; term: Term; name: string }
  >();
  for (const o of item.formation!.source_registry) {
    const name =
      members.find((m) => m.member_id === o.source_member_id)?.name ??
      o.source_actor.character_id;
    for (const term of o.terms)
      index.set(term.contribution_ref, { o, term, name });
  }
  return index;
}

function readEntries(
  index: ReturnType<typeof registry>,
  terms: CoverageTerms,
  options: TableOptions,
  member?: number,
) {
  const entries = new Map<string, Entry>();
  const reasons = new Map(
    terms.pending.map((t) => [t.contribution_ref, t.restrictions]),
  );
  for (const ref of new Set([...terms.confirmed, ...reasons.keys()])) {
    const record = index.get(ref);
    if (!record) continue;
    const { o, term, name } = record;
    const {
      type,
      stat_id,
      operation,
      value,
      stacking_rule,
      cap_policy,
      ...qualifiers
    } = term.raw_action;
    if (type !== "MODIFY_STAT" || typeof value !== "number") continue;
    const target = o.effect.target as { side: string };
    const enemy = target.side === "ENEMY";
    const origin: Origin = enemy
      ? "enemy"
      : member === undefined
        ? "allies"
        : o.source_member_id !== member
          ? "teammates"
          : target.side === "SELF"
            ? "exclusive"
            : "aura";
    if (options.facet !== "all" && options.facet !== origin) continue;
    const projection = term.projection;
    const basis =
      projection?.basis_id ?? (reasons.has(ref) ? term.related_basis : null);
    const layer =
      !options.individual &&
      options.layers &&
      basis &&
      [
        "DAMAGE_AVOID_OFFENSE",
        "DAMAGE_AVOID_DEFENSE",
        "FINAL_DAMAGE_OFFENSE",
        "FINAL_DAMAGE_DEFENSE",
      ].includes(String(basis));
    if (!options.individual && options.layers && options.layersOnly && !layer)
      continue;
    const stat = layer
      ? "basis:" + basis
      : String(term.canonical_stat ?? stat_id);
    if (!matchesTheme(stat, !layer && enemy, options.theme)) continue;
    const factor = operation === "MULTIPLY_CURRENT";
    const key: NumericKey = {
      stat_id: stat,
      operation:
        layer || operation === "REDUCE_PERCENT_POINTS"
          ? "ADD_PERCENT_POINTS"
          : String(operation),
      stacking_rule: String(
        layer
          ? "ADDITIVE"
          : (stacking_rule ?? (factor ? "MULTIPLY_CURRENT" : "ADDITIVE")),
      ),
      cap_policy: cap_policy == null ? null : String(cap_policy),
      qualifiers: layer
        ? {
            channel: projection?.channel ?? "DIRECT",
            unit: projection?.unit ?? "NOMINAL_PERCENTAGE_POINTS",
          }
        : qualifiers,
      recipient: layer
        ? "layer"
        : enemy
          ? "enemy"
          : member === undefined
            ? "allies"
            : "received",
    };
    const occurrence = [
      o.source_actor.character_id,
      o.ability,
      o.effect.id,
      ref.split("/").at(-1),
    ];
    // Factors have no additive zero. Keep each individual factor, including in accumulated mode.
    const id = stableKey([
      key,
      options.individual || factor ? occurrence : null,
    ]);
    const part: Contribution = {
      ref,
      provider: name,
      origin,
      signature: stableKey([
        o.source_actor.character_id,
        o.ability,
        origin,
        target,
        term.raw_action,
        o.effect.trigger,
        o.effect.conditions,
        o.effect.lifetime,
        o.effect.chance,
        projection,
      ]),
      value:
        layer && projection
          ? Number(projection.signed_nominal_points)
          : operation === "REDUCE_PERCENT_POINTS"
            ? -value
            : value,
      source: {
        ninja_id: o.source_actor.character_id,
        source_member_id: o.source_member_id,
        occurrence_ref: o.occurrence_ref,
        contribution_ref: ref,
        ability: o.ability,
        original_action: term.raw_action,
        target,
        projection,
        comparison_basis: projection?.mechanism ?? "RAW",
        effect_id: o.effect.id,
      },
      reasons: reasons.get(ref) ?? [],
    };
    const entry = entries.get(id) ?? {
      id,
      key,
      parts: [],
      pending: [],
      value: 0,
    };
    if (reasons.has(ref)) entry.pending.push(part);
    else {
      entry.parts.push(part);
      entry.value += part.value;
    }
    entries.set(id, entry);
  }
  return entries;
}

function memberTerms(
  profile: FormationMemberProfile,
  includeEnemyPolicy = false,
) {
  const confirmed = new Set<string>();
  let incomplete = !profile.complete;
  for (const row of profile.facts.numeric)
    for (const p of row.parts) {
      if (typeof p.source.contribution_ref === "string")
        confirmed.add(p.source.contribution_ref);
      else incomplete = true; // unbound ledger evidence remains accessible in Applied
    }
  const pending = profile.qualified_terms.filter((t) => {
    if (
      t.key?.recipient !== "ENEMY_POLICY" ||
      t.restrictions.length !== 1 ||
      t.restrictions[0] !== "raw enemy target; no certified allied basis"
    )
      return true;
    if (includeEnemyPolicy) confirmed.add(t.contribution_ref);
    return false;
  });
  return { confirmed: [...confirmed], pending, incomplete };
}
type Entries = ReturnType<typeof readEntries>;
function merge(left: Entries, right: Entries) {
  const map = new Map(left);
  for (const [id, r] of right) {
    const l = map.get(id);
    map.set(
      id,
      l
        ? {
            ...l,
            value: l.value + r.value,
            parts: l.parts.concat(r.parts),
            pending: l.pending.concat(r.pending),
          }
        : r,
    );
  }
  return map;
}
function signature(entry?: Entry) {
  return entry
    ? stableKey([
        entry.parts.map((p) => p.signature).sort(),
        entry.pending.map((p) => [p.signature, p.reasons]).sort(),
      ])
    : "";
}
const emptyAxis: Witness = { allies: [], enemies: [] };
function configuredRows(
  a: ComparisonItem,
  b: ComparisonItem,
  options: TableOptions,
): BoardRow[] {
  const keys = new Map<string, NumericKey>();
  const opponentDependent = new Set<string>();
  const receivers = (item: ComparisonItem) => {
    const index = registry(item);
    for (const [ref, { o, term }] of index) {
      const target = o.effect.target as Record<string, unknown>;
      if (target.side === "SELF") index.delete(ref);
      if (
        target.side === "ENEMY" &&
        [
          "roles",
          "natures",
          "genders",
          "combat_types",
          "character_ids",
          "character_group_ids",
        ].some((k) => Array.isArray(target[k]) && target[k].length)
      ) {
        opponentDependent.add(
          String(term.canonical_stat ?? term.raw_action.stat_id),
        );
        opponentDependent.add(
          "basis:" + (term.projection?.basis_id ?? term.related_basis),
        );
      }
    }
    return (item.metadata.members as FormationVisualMember[]).map((member) => {
      const applied = item.formation!.applied.find(
        (m) => m.member_id === member.member_id,
      );
      const terms = applied
        ? memberTerms(applied, true)
        : { confirmed: [], pending: [], incomplete: true };
      const entries = readEntries(index, terms, options);
      for (const [id, entry] of entries) keys.set(id, entry.key);
      return {
        member,
        entries,
        incomplete: terms.incomplete || !item.formation!.complete,
      };
    });
  };
  const left = receivers(a),
    right = receivers(b);
  const scopes = new Set(
    [...left, ...right].map(({ member }) => {
      const opponent = member.profile.opponent;
      return stableKey([opponent?.role, opponent?.nature, opponent?.gender]);
    }),
  );
  const group = (members: typeof left, id: string, key: NumericKey) => {
    const groups = new Map<string, RosterGroup>();
    for (const { member, entries, incomplete } of members) {
      const entry = entries.get(id);
      const identity = stableKey([
        incomplete,
        entry?.parts.map((p) => p.ref),
        entry?.pending.map((p) => [p.ref, p.reasons]),
      ]);
      const current = groups.get(identity);
      if (current) current.members.push(member);
      else
        groups.set(identity, {
          entry,
          members: [member],
          incomplete,
          value: entryValue(entry, incomplete, key),
        });
    }
    return [...groups.values()];
  };
  return [...keys]
    .map(([id, key]) => {
      const differentOpponents =
        key.recipient !== "allies" &&
        opponentDependent.has(key.stat_id) &&
        scopes.size > 1;
      const roster = {
        a: group(left, id, key),
        b: group(right, id, key),
        differentOpponents,
      };
      const mechanical = (r: (typeof left)[number]) =>
        stableKey([signature(r.entries.get(id)), r.incomplete]);
      const different =
        differentOpponents ||
        stableKey(left.map(mechanical).sort()) !==
          stableKey(right.map(mechanical).sort()) ||
        left.some((l) =>
          right.some(
            (r) =>
              r.member.character_id === l.member.character_id &&
              mechanical(l) !== mechanical(r),
          ),
        );
      return { id, key, roster, different, cases: [] };
    })
    .sort((a, b) => compareStatKeys(a.key, b.key) || a.id.localeCompare(b.id));
}
export function formationRows(
  a: ComparisonItem,
  b: ComparisonItem,
  data: FormationDifferences,
  options: TableOptions,
  members?: { a: number; b: number },
): BoardRow[] {
  if (!members && !options.profile) return configuredRows(a, b, options);
  const left = registry(a),
    right = registry(b);
  const missing = { a: !a.formation!.complete, b: !b.formation!.complete };
  const scenarios: { a: Entries; b: Entries; witness: Witness }[] = [];
  const opponentStats = new Set<string>();
  if (members) {
    const ma = a.formation!.applied.find((m) => m.member_id === members.a);
    const mb = b.formation!.applied.find((m) => m.member_id === members.b);
    if (!ma || !mb) return [];
    const la = memberTerms(ma),
      lb = memberTerms(mb);
    missing.a ||= la.incomplete;
    missing.b ||= lb.incomplete;
    const opponent = (item: ComparisonItem, id: number) =>
      (item.metadata.members as FormationVisualMember[]).find(
        (m) => m.member_id === id,
      )?.profile.opponent;
    const scope = (item: ComparisonItem, id: number) => {
      const p = opponent(item, id);
      return [p?.role ?? null, p?.nature ?? null, p?.gender ?? null];
    };
    if (
      (options.facet === "all" || options.facet === "enemy") &&
      stableKey(scope(a, members.a)) !== stableKey(scope(b, members.b))
    ) {
      // A restricted enemy effect can be absent precisely because a different opponent was captured.
      for (const index of [left, right])
        for (const { o, term } of index.values()) {
          const target = o.effect.target as Record<string, unknown>;
          if (
            target.side !== "ENEMY" ||
            ![
              "natures",
              "roles",
              "genders",
              "combat_types",
              "character_ids",
              "character_group_ids",
            ].some((k) => Array.isArray(target[k]) && target[k].length > 0)
          )
            continue;
          opponentStats.add(
            String(term.canonical_stat ?? term.raw_action.stat_id),
          );
          if (term.related_basis || term.projection)
            opponentStats.add(
              "basis:" +
                String(term.related_basis ?? term.projection?.basis_id),
            );
        }
    }
    scenarios.push({
      a: readEntries(left, la, options, members.a),
      b: readEntries(right, lb, options, members.b),
      witness: emptyAxis,
    });
  } else if (data.coverage) {
    const compatible = (
      wanted: string | undefined,
      actual: string | undefined,
    ) => !wanted || !actual || wanted === actual;
    const read = (groups: typeof data.coverage.allies, enemy: boolean) =>
      groups
        .map((g) => ({
          a: readEntries(left, g.a, options),
          b: readEntries(right, g.b, options),
          profiles: g.profiles.filter((p) =>
            enemy
              ? compatible(options.profile?.opponentRole, p.opponent?.role)
              : compatible(options.profile?.nature, p.nature) &&
                compatible(options.profile?.role, p.role),
          ),
        }))
        .filter((g) => g.profiles.length > 0);
    const allies = read(data.coverage.allies, false),
      enemies = read(data.coverage.enemies, true);
    for (const ally of allies)
      for (const enemy of enemies) {
        scenarios.push({
          a: merge(ally.a, enemy.a),
          b: merge(ally.b, enemy.b),
          witness: { allies: ally.profiles, enemies: enemy.profiles },
        });
      }
  }
  const keys = new Map<string, NumericKey>();
  for (const s of scenarios)
    for (const m of [s.a, s.b]) for (const [id, r] of m) keys.set(id, r.key);
  return [...keys]
    .map(([id, key]) => {
      const cases = new Map<string, Case>();
      let different = false;
      for (const s of scenarios) {
        const a = s.a.get(id),
          b = s.b.get(id);
        const limitedOpponent =
          (key.recipient === "enemy" || key.recipient === "layer") &&
          opponentStats.has(key.stat_id);
        const partial = Boolean(
          missing.a ||
          missing.b ||
          a?.pending.length ||
          b?.pending.length ||
          limitedOpponent,
        );
        different ||= limitedOpponent || signature(a) !== signature(b);
        const refs = (entry?: Entry) => [
          entry?.parts.map((x) => x.ref),
          entry?.pending.map((x) => [x.ref, x.reasons]),
        ];
        const identity = stableKey([refs(a), refs(b), partial]);
        const c = cases.get(identity) ?? {
          a,
          b,
          partial,
          opponentMismatch: limitedOpponent,
          missing,
          witnesses: [],
        };
        // Raw stats concern one target. Layers can require both sides of a matchup.
        const witness =
          key.recipient === "allies"
            ? { allies: s.witness.allies, enemies: emptyAxis.enemies }
            : key.recipient === "enemy"
              ? { allies: emptyAxis.allies, enemies: s.witness.enemies }
              : s.witness;
        if (
          !c.witnesses.some(
            (w) => w.allies === witness.allies && w.enemies === witness.enemies,
          )
        )
          c.witnesses.push(witness);
        cases.set(identity, c);
      }
      return { id, key, cases: [...cases.values()], different };
    })
    .sort((a, b) => compareStatKeys(a.key, b.key) || a.id.localeCompare(b.id));
}
export function caseValue(
  c: Case,
  side: "a" | "b",
  key: NumericKey,
): number | null {
  return entryValue(c[side], !!c.missing?.[side], key);
}
function entryValue(
  cell: Entry | undefined,
  incomplete: boolean,
  key: NumericKey,
) {
  if (
    !cell?.parts.length &&
    (cell?.pending.length || incomplete || key.operation === "MULTIPLY_CURRENT")
  )
    return null;
  return cell?.value ?? 0;
}
export function outcome(row: BoardRow, directions?: StatDirections) {
  if (row.cases.some((c) => c.partial)) return "partial";
  const signs = new Set<number>();
  for (const c of row.cases) {
    const a = caseValue(c, "a", row.key),
      b = caseValue(c, "b", row.key);
    if (a === null || b === null) return "quantity";
    signs.add(Math.abs(a - b) < 1e-9 ? 0 : Math.sign(a - b));
  }
  if (signs.size === 1 && signs.has(0)) return "tie";
  const dir =
    row.key.recipient === "layer"
      ? "BENEFIT"
      : directions?.[row.key.stat_id]?.[
          row.key.recipient === "enemy" ? "enemy" : "friendly"
        ];
  if (!dir || row.key.operation === "MULTIPLY_CURRENT") return "quantity";
  if (signs.has(-1) && signs.has(1)) return "varies";
  const winner = signs.has(1) === (dir === "BENEFIT") ? "a" : "b";
  return signs.has(0) ? winner + "OrTie" : winner;
}
