import { displayLabel } from "./i18n/presentation";
import type {
  Comparator,
  NinjaEffectCriterion,
  NinjaFilterOptions,
  NinjaFilterTarget,
  SemanticStat,
} from "./api";
import { t, tf } from "./i18n";

/**
 * The static-effect editor works with BLOCKS, Rust with ATOMS. An atom is one `EffectCriterion`
 * (`target | stat | kind | comparator | value`), exactly what the engine evaluates. A block is a
 * set of targets of one family times a list of effect lines, and expands to the product
 * `targets x lines` (each line may take one or two atoms). The atoms stay the source of truth: a
 * block is rebuilt from them by `groupAtoms`, a deterministic function of the query alone, so the
 * editor, the chips and "remove" never depend on UI state that Rust does not know.
 *
 * Buffs and debuffs are one signed number in Rust. A line is written as direction (Increase or
 * Reduce), amount (at least, at most, exactly, any) and a non-negative value; `atomsOf`
 * translates it to the signed comparison. A contribution type whose id starts with `REDUCE_`
 * stores the reduction as a positive magnitude, so for it no sign is flipped.
 */

export type Family = "SELF" | "ALLY" | "ENEMY" | "SELF_VS" | "ALLY_VS";
export const FAMILIES: Family[] = [
  "SELF",
  "ALLY",
  "ENEMY",
  "SELF_VS",
  "ALLY_VS",
];
export type Direction = "INCREASE" | "REDUCE" | "SIGNED";
export type Amount = "ANY" | "AT_LEAST" | "AT_MOST" | "EXACTLY";

export interface EffectLine {
  stat_id: string;
  kind: string | null;
  direction: Direction;
  /** Ignored for `SIGNED`, which is a raw comparison. */
  amount: Amount;
  /** Used by `SIGNED` only. */
  comparator: Comparator;
  value: number;
}
export interface Atom {
  comparator: Comparator;
  value: number;
}

/** Which family a target belongs to: the receiver's side, or a CC-vs-enemies variant of it. */
export const familyOf = (target: {
  side: string;
  opponent?: unknown;
}): Family =>
  target.opponent
    ? target.side === "SELF"
      ? "SELF_VS"
      : "ALLY_VS"
    : (target.side as "SELF" | "ALLY" | "ENEMY");

const neg = (x: number) => (x === 0 ? 0 : -x);

/** Whether the contribution type stores a reduction as a positive magnitude. */
export const isMagnitudeKind = (kindId: string | undefined | null) =>
  !!kindId && kindId.startsWith("REDUCE_");
export function resolvedKind(
  stat: SemanticStat | undefined,
  kind: string | null,
) {
  return (
    stat?.kinds.find((k) => k.id === kind) ??
    (stat?.kinds.length === 1 ? stat.kinds[0] : undefined)
  );
}

/** The signed comparison(s) Rust receives for a line. Several atoms are always ALL-combined. */
export function atomsOf(line: EffectLine, magnitude: boolean): Atom[] {
  const x = line.value;
  if (line.direction === "SIGNED")
    return [{ comparator: line.comparator, value: x }];
  if (magnitude || line.direction === "INCREASE") {
    switch (line.amount) {
      case "ANY":
        return [{ comparator: "GT", value: 0 }];
      case "AT_LEAST":
        return [{ comparator: "GTE", value: x }];
      case "EXACTLY":
        return [{ comparator: "EQ", value: x }];
      case "AT_MOST":
        return [
          { comparator: "LTE", value: x },
          { comparator: "GT", value: 0 },
        ];
    }
  }
  switch (line.amount) {
    case "ANY":
      return [{ comparator: "LT", value: 0 }];
    case "AT_LEAST":
      return [{ comparator: "LTE", value: neg(x) }];
    case "EXACTLY":
      return [{ comparator: "EQ", value: neg(x) }];
    case "AT_MOST":
      return [
        { comparator: "GTE", value: neg(x) },
        { comparator: "LT", value: 0 },
      ];
  }
}

/** Reads the atoms of one (target, stat, kind) back as lines; unknown shapes stay `SIGNED`. */
function decode(
  atoms: { atom: Atom; index: number }[],
  magnitude: boolean,
  base: Pick<EffectLine, "stat_id" | "kind">,
): { line: EffectLine; atoms: number[] }[] {
  const lines: { line: EffectLine; atoms: number[] }[] = [];
  const left = [...atoms];
  const make = (
    direction: Direction,
    amount: Amount,
    value: number,
    used: number[],
    comparator: Comparator = "GTE",
  ) =>
    lines.push({
      line: { ...base, direction, amount, comparator, value },
      atoms: used,
    });
  // "At most" is two atoms: the bound and the sign that excludes the opposite direction.
  for (const a of [...left]) {
    if (!left.includes(a)) continue;
    const pair = (bound: Atom["comparator"], sign: Atom["comparator"]) =>
      a.atom.comparator === bound
        ? left.find(
            (b) => b !== a && b.atom.comparator === sign && b.atom.value === 0,
          )
        : undefined;
    if (a.atom.comparator === "LTE" && a.atom.value > 0) {
      const sign = pair("LTE", "GT");
      if (sign) {
        make(magnitude ? "REDUCE" : "INCREASE", "AT_MOST", a.atom.value, [
          a.index,
          sign.index,
        ]);
        left.splice(left.indexOf(a), 1);
        left.splice(left.indexOf(sign), 1);
        continue;
      }
    }
    if (!magnitude && a.atom.comparator === "GTE" && a.atom.value < 0) {
      const sign = pair("GTE", "LT");
      if (sign) {
        make("REDUCE", "AT_MOST", neg(a.atom.value), [a.index, sign.index]);
        left.splice(left.indexOf(a), 1);
        left.splice(left.indexOf(sign), 1);
      }
    }
  }
  for (const { atom, index } of left) {
    const { comparator: c, value: v } = atom;
    if (c === "GT" && v === 0)
      make(magnitude ? "REDUCE" : "INCREASE", "ANY", 0, [index]);
    else if (c === "LT" && v === 0 && !magnitude)
      make("REDUCE", "ANY", 0, [index]);
    else if (c === "GTE" && v >= 0)
      make(magnitude ? "REDUCE" : "INCREASE", "AT_LEAST", v, [index]);
    else if (c === "EQ" && v >= 0)
      make(magnitude ? "REDUCE" : "INCREASE", "EXACTLY", v, [index]);
    else if (!magnitude && c === "LTE" && v <= 0)
      make("REDUCE", "AT_LEAST", neg(v), [index]);
    else if (!magnitude && c === "EQ" && v < 0)
      make("REDUCE", "EXACTLY", neg(v), [index]);
    else make("SIGNED", "AT_LEAST", v, [index], c);
  }
  return lines.sort((x, y) => x.atoms[0] - y.atoms[0]);
}

export const targetIdOf = (
  side: string,
  nature: string | null | undefined,
  opponent?: {
    role: string | null;
    nature: string | null;
    gender?: string | null;
  } | null,
  gender?: string | null,
) =>
  (nature ? `${side}:${nature}` : side) +
  (gender ? `:${gender}` : "") +
  (opponent
    ? `:VS:${opponent.role ?? "ANY"}:${opponent.nature ?? "ANY"}${opponent.gender ? `:${opponent.gender}` : ""}`
    : "");
const atomTarget = (c: NinjaEffectCriterion) =>
  targetIdOf(
    c.target.side,
    c.target.nature,
    c.target.opponent,
    c.target.gender,
  );

export interface Block {
  family: Family;
  /** Target ids, in the options' order. */
  targets: string[];
  lines: { line: EffectLine; atoms: number[] }[];
}

/**
 * Deterministic grouping of atoms into blocks. Atoms that say the same thing (stat, type,
 * direction, amount, value) for several targets become one line of those targets; lines that apply
 * to exactly the same targets of one family form one block. Nothing is merged that does not
 * expand back to exactly the same atoms.
 */
export function groupAtoms(
  options: NinjaFilterOptions,
  effects: NinjaEffectCriterion[],
): Block[] {
  const order = new Map(options.targets.map((x, i) => [x.id, i]));
  const bucket = new Map<
    string,
    {
      target: string;
      family: Family;
      atoms: { atom: Atom; index: number }[];
      base: EffectLine;
    }
  >();
  effects.forEach((c, index) => {
    const target = atomTarget(c);
    const key = `${target}|${c.stat_id}|${c.kind ?? ""}`;
    const entry = bucket.get(key) ?? {
      target,
      family: familyOf(c.target),
      atoms: [],
      base: {
        stat_id: c.stat_id,
        kind: c.kind,
        direction: "SIGNED" as Direction,
        amount: "AT_LEAST" as Amount,
        comparator: "GTE" as Comparator,
        value: 0,
      },
    };
    entry.atoms.push({
      atom: { comparator: c.comparator, value: c.value },
      index,
    });
    bucket.set(key, entry);
  });
  const lineMap = new Map<
    string,
    {
      line: EffectLine;
      family: Family;
      targets: Map<string, number[]>;
      first: number;
    }
  >();
  for (const entry of bucket.values()) {
    const stat = options.stats.find((s) => s.stat_id === entry.base.stat_id);
    const magnitude = isMagnitudeKind(resolvedKind(stat, entry.base.kind)?.id);
    for (const d of decode(entry.atoms, magnitude, entry.base)) {
      const l = d.line;
      const key = [
        entry.family,
        l.stat_id,
        l.kind ?? "",
        l.direction,
        l.amount,
        l.direction === "SIGNED" ? l.comparator : "",
        l.value,
      ].join("|");
      const slot = lineMap.get(key) ?? {
        line: l,
        family: entry.family,
        targets: new Map<string, number[]>(),
        first: d.atoms[0],
      };
      slot.targets.set(entry.target, [
        ...(slot.targets.get(entry.target) ?? []),
        ...d.atoms,
      ]);
      slot.first = Math.min(slot.first, ...d.atoms);
      lineMap.set(key, slot);
    }
  }
  const blocks = new Map<string, Block & { first: number }>();
  for (const slot of [...lineMap.values()].sort((a, b) => a.first - b.first)) {
    const targets = [...slot.targets.keys()].sort(
      (a, b) =>
        (order.get(a) ?? 1e9) - (order.get(b) ?? 1e9) || a.localeCompare(b),
    );
    const key = `${slot.family}|${targets.join(",")}`;
    const block = blocks.get(key) ?? {
      family: slot.family,
      targets,
      lines: [],
      first: slot.first,
    };
    // Atoms of the line, over every target, in query order.
    block.lines.push({
      line: slot.line,
      atoms: [...slot.targets.values()].flat().sort((a, b) => a - b),
    });
    blocks.set(key, block);
  }
  return [...blocks.values()].map(({ first: _first, ...block }) => block);
}

/** The criteria Rust receives for a block (every target x every line), in a stable order. */
export function expandBlock(
  options: NinjaFilterOptions,
  block: Pick<Block, "targets"> & { lines: { line: EffectLine }[] },
): NinjaEffectCriterion[] {
  const out: NinjaEffectCriterion[] = [];
  for (const id of block.targets) {
    const target = options.targets.find((x) => x.id === id);
    if (!target) continue;
    for (const { line } of block.lines) {
      const stat = options.stats.find((s) => s.stat_id === line.stat_id);
      const magnitude = isMagnitudeKind(resolvedKind(stat, line.kind)?.id);
      for (const atom of atomsOf(line, magnitude))
        out.push({
          target: {
            side: target.side,
            nature: target.nature ?? null,
            ...(target.opponent ? { opponent: target.opponent } : {}),
            ...(target.gender ? { gender: target.gender } : {}),
          },
          stat_id: line.stat_id,
          kind: line.kind,
          comparator: atom.comparator,
          value: atom.value,
        });
    }
  }
  return out;
}

export const targetsOfFamily = (
  options: NinjaFilterOptions,
  family: Family,
): NinjaFilterTarget[] => options.targets.filter((x) => familyOf(x) === family);
/** Stats that EVERY selected target receives. */
export const commonStats = (options: NinjaFilterOptions, ids: string[]) =>
  ids.length
    ? options.stats.filter((s) =>
        ids.every((id) =>
          options.targets
            .find((x) => x.id === id)
            ?.stat_ids.includes(s.stat_id),
        ),
      )
    : [];

/** `Allies · Earth, Water, Thunder` from `Allies · Earth`, `Allies · Water`, ... */
export function targetsText(options: NinjaFilterOptions, ids: string[]) {
  const labels = ids.map((id) =>
    displayLabel(options.targets.find((x) => x.id === id)?.label ?? id),
  );
  const parts = labels.map((l) => l.split(" · "));
  const head = parts[0]?.[0];
  if (labels.length > 1 && parts.every((p) => p.length === 2 && p[0] === head))
    return `${head} · ${parts.map((p) => p[1]).join(", ")}`;
  return labels.join(", ");
}

/** `Reduce Attack by at least 30%`, or `Attack >= -5%` for a raw signed comparison. */
export function lineText(
  options: NinjaFilterOptions,
  line: EffectLine,
  symbols: Record<Comparator, string>,
) {
  const stat = options.stats.find((s) => s.stat_id === line.stat_id);
  const label = displayLabel(stat?.label ?? line.stat_id);
  const unit = resolvedKind(stat, line.kind)?.unit ?? "";
  if (line.direction === "SIGNED")
    return `${label} ${symbols[line.comparator]} ${line.value}${unit}`;
  const verb = t(line.direction === "INCREASE" ? "nfIncrease" : "nfReduce");
  if (line.amount === "ANY") return tf("nfSentenceAny", { verb, stat: label });
  return tf("nfSentence", {
    verb,
    stat: label,
    amount: t(
      line.amount === "AT_LEAST"
        ? "nfAtLeast"
        : line.amount === "AT_MOST"
          ? "nfAtMost"
          : "nfExactly",
    ),
    value: `${line.value}${unit}`,
  });
}
