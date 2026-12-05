import catalogue from "./catalogue.json";
import { useSyncExternalStore } from "react";
import sourceBindings from "./source-bindings.json";
import passiveExclusions from "./passive-stat-exclusions.json";
import ccMechanics from "./cc-mechanics.json";
import spanishHelp from "./help-es.json";
const helpTranslations: Record<string, string> = spanishHelp;
export const statusLabel = (label: string, spanish: boolean) =>
  spanish && Object.hasOwn(helpTranslations, label)
    ? helpTranslations[label]
    : label;

export interface HelpDefinition {
  edited?: boolean;
  controlFunction?: "TURN_LOSS" | "FORCE_NORMAL" | "SELF_ATTACK";
  id: string;
  name: string;
  category: string;
  description: string;
  partialDescription?: string;
  removal: string;
  aliases: string[];
  recognition: string;
  defaultMagnitude?: number;
  icon?: string;
  iconAssetId?: string;
  iconVariants: { variant: string; file: string }[];
  evidence: string[];
}
/** Optional presentation metadata from Rust; never executes the state. */
export interface StatusReference {
  status_id: string;
  magnitude?: number | null;
  removal_policy?: string | null;
}
export interface StatusMention {
  start: number;
  end: number;
  definition: HelpDefinition;
  magnitude?: number;
  removal?: string;
  qualification?: string;
}
export let helpDefinitions: HelpDefinition[] = catalogue.definitions;
const byId = new Map(helpDefinitions.map((d) => [d.id, d]));
// Generated from the Rust mechanical catalogue. Descriptions/icons keep their help identity.
for (const [canonicalId, binding] of Object.entries(ccMechanics)) {
  const definition = byId.get(binding.help_id);
  if (definition)
    byId.set(canonicalId, {
      ...definition,
      controlFunction:
        binding.control_function as HelpDefinition["controlFunction"],
      removal:
        binding.removal_policy === "CLEANSABLE"
          ? "Can be cleansed."
          : "Cannot be cleansed.",
    });
}
// Explicit source evidence; a stat's name alone does not establish an applied state.
const passiveTexts = new Set(passiveExclusions.records.flatMap((r) => r.texts));
const passiveActions = new Set(
  passiveExclusions.records.flatMap((r) =>
    r.actions.map((a) => `${a.effectId}:${a.index}`),
  ),
);
// Aliases that are also the name of a stat (CC Resistance). The wording alone does not say whether a text names
// the stat or an applied state, so they are recognized only in state wording.
const statLabelAliases = new Set(
  passiveExclusions.statLabelAliases.map((a) => a.toLowerCase()),
);
const SEGMENT_BREAK = /[\n,;]|\.(?=\s|$)/g;
const VALUE_ONLY = /^\s*(?:by\s+)?[+-]?\s*\d+(?:\.\d+)?\s*%?\s*$/;
/**
 * True when the mention is, by itself, a segment of a bonus line: nothing before it up to the previous
 * line/comma/sentence break and, after it, nothing but its value ("CC Resistance +30%", "CC Resistance by 30%")
 * or nothing at all (the label cell of a Structured Effects row). That is a stat contribution, whatever the text
 * around it. A state wording keeps more words around the mention ("... allies CC Resistance +25% for 2 rounds").
 */
function isStatSegment(text: string, start: number, end: number): boolean {
  const before = text.slice(0, start);
  let from = 0;
  for (const m of before.matchAll(SEGMENT_BREAK)) from = m.index + 1;
  if (before.slice(from).trim() !== "") return false;
  const after = text.slice(end);
  const cut = after.search(SEGMENT_BREAK);
  const segment = cut < 0 ? after : after.slice(0, cut);
  return segment.trim() === "" || VALUE_ONLY.test(segment);
}
const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const expression = (alias: string) =>
  new RegExp(
    `(?<![a-zA-Z0-9_])${alias.split(/\s+/).map(escape).join("\\s+")}(?![a-zA-Z0-9_])`,
    "gi",
  );
let aliases = helpDefinitions.flatMap((definition) =>
  definition.aliases.map((alias) => ({
    definition,
    pattern: expression(alias),
  })),
);
const builtinDefinitions = [...helpDefinitions];
const builtinById = new Map(byId);
let version = 0;
const listeners = new Set<() => void>();
export function setCustomHelpDefinitions(definitions: HelpDefinition[]) {
  const bindings = ccMechanics as Record<string, { help_id: string }>;
  const overrides = new Map(
    definitions.map((d) => [bindings[d.id]?.help_id ?? d.id, d]),
  );
  const originals = new Set(builtinDefinitions.map((d) => d.id));
  helpDefinitions = [
    ...builtinDefinitions.map((base) => {
      const override = overrides.get(base.id);
      return override
        ? {
            ...base,
            ...override,
            id: base.id,
            recognition: base.recognition,
            defaultMagnitude:
              override.defaultMagnitude ?? base.defaultMagnitude,
            partialDescription:
              override.description === base.description
                ? base.partialDescription
                : undefined,
          }
        : base;
    }),
    ...definitions.filter(
      (d) => !originals.has(bindings[d.id]?.help_id ?? d.id),
    ),
  ];
  byId.clear();
  const resolved = new Map(helpDefinitions.map((d) => [d.id, d]));
  for (const [id, d] of builtinById)
    byId.set(id, {
      ...(resolved.get(d.id) ?? d),
      controlFunction: d.controlFunction,
    });
  for (const d of definitions)
    byId.set(d.id, {
      ...(resolved.get(bindings[d.id]?.help_id ?? d.id) ?? d),
      controlFunction: byId.get(d.id)?.controlFunction ?? d.controlFunction,
    });
  aliases = helpDefinitions.flatMap((definition) =>
    definition.aliases.map((alias) => ({
      definition,
      pattern: expression(alias),
    })),
  );
  rebuildScoped();
  version++;
  listeners.forEach((listener) => listener());
}
export const getHelpDefinition = (id: string) => byId.get(id);
export function useStatusHelpVersion() {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    () => version,
    () => 0,
  );
}
let scoped: Map<string, { definition: HelpDefinition; pattern: RegExp }[]>;
function rebuildScoped() {
  scoped = new Map(
    sourceBindings.map((b) => [
      b.text,
      b.bindings.flatMap(({ alias, id }) => {
        const definition = byId.get(id);
        return definition ? [{ definition, pattern: expression(alias) }] : [];
      }),
    ]),
  );
}
rebuildScoped();

function parameters(text: string, mention: StatusMention): StatusMention {
  const left = text.slice(Math.max(0, mention.start - 220), mention.start);
  const right = text.slice(mention.end);
  // Only immediately adjacent strength: a preceding proc chance is not a magnitude.
  const after = right.match(
    /^\s*(?:state\b\s*)?(?:\(\s*([+-]?\d+(?:\.\d+)?)\s*%\s*\)|([+-]?\d+(?:\.\d+)?)\s*%)/i,
  );
  const before = left.match(
    /(?:\(\s*([+-]?\d+(?:\.\d+)?)\s*%\s*\)|([+-]?\d+(?:\.\d+)?)\s*%)\s*$/,
  );
  const strength = after?.[1] ?? after?.[2] ?? before?.[1] ?? before?.[2];
  if (strength !== undefined) mention.magnitude = Number(strength);
  const clauseLeft = left.slice(left.lastIndexOf("\n") + 1);
  const clauseRight = right.split(/[\n.!]/, 1)[0];
  if (
    /cannot be (?:dispelled|cleansed)|can['’]t be dispelled|non-removable/i.test(
      clauseRight,
    )
  )
    mention.removal = "Cannot be removed in this source.";
  const spelling = text.slice(mention.start, mention.end);
  if (/immune weaken state/i.test(spelling)) {
    mention.qualification =
      "This source grants resistance only to skill-applied Weakened. Passive and on-hit applications are outside that protection.";
    // The number is resistance to application, not the strength of Weakened itself.
    mention.magnitude = undefined;
  } else if (/immune to|immunity to/i.test(clauseLeft)) {
    mention.qualification = [
      "status:super_dodge",
      "status:s_super_dodge",
    ].includes(mention.definition.id)
      ? "This mention describes an attacking bypass of the enemy's protection; it does not grant the protective buff."
      : "This mention describes immunity to this state, rather than applying the state.";
  }
  return mention;
}

export function recognizeStatuses(
  text: string,
  options: {
    heading?: string;
    reference?: StatusReference;
    effectRowId?: string;
  } = {},
): StatusMention[] {
  const typed =
    options.reference &&
    (byId.get(options.reference.status_id) ?? {
      id: options.reference.status_id,
      name: text,
      category: "Status",
      description: "The effect of this status has not been documented yet.",
      removal: "Removal rules have not been confirmed.",
      aliases: [],
      recognition: "named",
      iconVariants: [],
      evidence: [],
    });
  if (typed && text) {
    return [
      {
        start: 0,
        end: text.length,
        definition: typed,
        magnitude: options.reference?.magnitude ?? undefined,
        removal: options.reference?.removal_policy
          ? options.reference.removal_policy === "CLEANSABLE"
            ? "Can be cleansed in this source."
            : options.reference.removal_policy === "SPECIAL"
              ? "Special removal rules apply in this source."
              : "Cannot be removed in this source."
          : undefined,
      },
    ];
  }
  let first = 0;
  if (
    options.heading &&
    text.split("\n", 1)[0].trim() === options.heading.trim()
  ) {
    // Some awakening headings are the complete effect itself, not an ability name.
    if (
      !/^talent awakening\s*\d+\s*:\s*(?:immune|increases?|decreases?|grants?|applies?)\b/i.test(
        options.heading,
      )
    )
      first = text.indexOf("\n") < 0 ? text.length : text.indexOf("\n") + 1;
  }
  const candidates: StatusMention[] = [];
  const passive =
    passiveTexts.has(text) ||
    (options.effectRowId !== undefined &&
      passiveActions.has(
        options.effectRowId.slice(options.effectRowId.lastIndexOf("/") + 1),
      ));
  const general = new Set<unknown>(aliases);
  for (const entry of [...aliases, ...(scoped.get(text) ?? [])]) {
    const { definition, pattern } = entry;
    if (passive && definition.id === passiveExclusions.helpId) continue;
    for (const match of text.matchAll(pattern)) {
      if (
        general.has(entry) &&
        statLabelAliases.has(match[0].toLowerCase().replace(/\s+/g, " ")) &&
        isStatSegment(text, match.index, match.index + match[0].length)
      )
        continue;
      if (match.index >= first)
        candidates.push({
          start: match.index,
          end: match.index + match[0].length,
          definition,
        });
    }
  }
  candidates.sort(
    (a, b) => a.start - b.start || b.end - b.start - (a.end - a.start),
  );
  const result: StatusMention[] = [];
  for (const candidate of candidates) {
    if (candidate.start < (result.at(-1)?.end ?? 0)) continue;
    const mention = parameters(text, candidate);
    if (/^Immunity\s*·/i.test(text))
      mention.qualification = [
        "status:super_dodge",
        "status:s_super_dodge",
      ].includes(mention.definition.id)
        ? "This mention describes an attacking bypass of the enemy's protection; it does not grant the protective buff."
        : "This mention describes immunity to this state, rather than applying the state.";
    result.push(mention);
  }
  return result;
}

/** Annotate a reading of a catalogue passage using the states and strengths recorded in its source. */
export function projectStatusMentions(
  text: string,
  source: string,
  mentions: StatusMention[],
): StatusMention[] {
  if (text === source) return mentions;
  const candidates: StatusMention[] = [];
  const seen = new Set<string>();
  for (const mention of mentions) {
    const spelling = source.slice(mention.start, mention.end);
    for (const alias of [
      spelling,
      mention.definition.name,
      ...mention.definition.aliases,
    ]) {
      const key = mention.definition.id + "/" + alias.toLowerCase();
      if (!alias || seen.has(key)) continue;
      seen.add(key);
      for (const match of text.matchAll(expression(alias))) {
        candidates.push({
          ...mention,
          start: match.index,
          end: match.index + match[0].length,
        });
      }
    }
  }
  candidates.sort((a, b) => a.start - b.start || b.end - a.end);
  const result: StatusMention[] = [];
  for (const candidate of candidates) {
    if (candidate.start >= (result.at(-1)?.end ?? 0)) result.push(candidate);
  }
  return result;
}

export function explainStatus(mention: StatusMention, spanish = false) {
  const d = mention.definition;
  const value =
    mention.magnitude ??
    d.defaultMagnitude ??
    (d.edited ? builtinById.get(d.id)?.defaultMagnitude : undefined);
  const localized = spanish && Object.hasOwn(helpTranslations, d.description);
  let description = statusLabel(d.description, spanish);
  let magnitudeNote: string | undefined;
  if (d.partialDescription && value !== undefined && value < 100) {
    description = statusLabel(d.partialDescription, spanish).replaceAll(
      "{value}",
      String(value),
    );
  } else if (description.includes("{value}")) {
    if (value !== undefined) {
      description = description.replaceAll("{value}", String(value));
      magnitudeNote =
        mention.magnitude === undefined
          ? spanish
            ? `Intensidad predeterminada de ${value}${d.description.includes("percentage points") ? " puntos porcentuales" : " %"}.`
            : `If no strength is specified: ${value}${description.includes("percentage points") ? " percentage points" : "%"}.`
          : statusLabel("Uses the strength specified by this source.", spanish);
    } else {
      const points = description.includes("{value} percentage points");
      if (localized)
        description = description.replace(
          /(?:un |en )?\{value\} (?:%|puntos porcentuales)/g,
          "en la cantidad indicada por la fuente",
        );
      description = description
        .replaceAll(
          "{value} percentage points",
          "the amount specified by the applying source",
        )
        .replaceAll(
          "{value}%",
          "the percentage specified by the applying source",
        )
        .replaceAll("{value}", "the amount specified by the applying source");
      if (d.defaultMagnitude !== undefined)
        magnitudeNote = `If no strength is specified: ${d.defaultMagnitude}${points ? " percentage points" : "%"}.`;
    }
  }
  if (
    (d.id.startsWith("status:custom_") || d.edited) &&
    value !== undefined &&
    !magnitudeNote
  ) {
    magnitudeNote =
      mention.magnitude === undefined
        ? spanish
          ? `Intensidad predeterminada de ${value} %.`
          : `If no strength is specified: ${value}%.`
        : spanish
          ? `Esta fuente indica una intensidad del ${value} %.`
          : `Strength specified by this source: ${value}%.`;
  }
  return {
    description,
    magnitudeNote,
    removal: statusLabel(mention.removal ?? d.removal, spanish),
    qualification:
      mention.qualification && statusLabel(mention.qualification, spanish),
  };
}
