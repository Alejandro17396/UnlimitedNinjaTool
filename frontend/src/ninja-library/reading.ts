import type { Prose } from "../api";
import type { Locale, MessageKey } from "../i18n";
import spanish from "./es-prose.json";
import summaries from "./grouped-prose.json";

const translations: Record<string, string> = spanish;
const reviewedGroups: Record<string, string[][]> = summaries;
export type AbilityKind = "Talent" | "Skill" | "Normal Attack";
export type ReadingMode = "grouped" | "source";
export interface Ability {
  kind: AbilityKind;
  title: string;
  prose: Prose;
  awakenings: Prose[];
}

function abilityTitle(p: Prose) {
  const first = p.original?.text.split(/\r?\n/, 1)[0].trim();
  // Some imports keep the action name as the first line and a field key as its title.
  return /^(talent|normal[ _]skill|special[ _]skill)$/i.test(p.name) &&
    first &&
    first.length <= 90 &&
    !/[.!?]$/.test(first)
    ? first
    : p.name;
}

// Named normal attacks stored as ordinary skills in older imports. Their intake
// evidence records NORMAL_SKILL against these exact names and catalogue IDs.
const legacyNormalNames: Record<string, string> = {
  "ninja:source_1351941918854090752": "Sword of Hell",
  "ninja:source_1351933791827922944":
    "Scorch Release: Halo Hurricane Jet Black Arrow Style Zero",
};
export function readAbilities(prose: Prose[], ninjaId: string) {
  const abilities: Ability[] = [];
  let owner: Ability | undefined;
  // ninja_prose emits each ability followed immediately by its own awakenings.
  for (const p of prose) {
    if (
      p.awakening_stage ||
      /^(Talent|Skill|Normal Attack) Awakening\b/.test(p.heading)
    ) {
      owner?.awakenings.push(p);
      continue;
    }
    const kind =
      p.heading === "Talent"
        ? "Talent"
        : p.heading === "Normal Attack" ||
            /^normal[ _]skill$/i.test(p.name) ||
            legacyNormalNames[ninjaId] === p.name
          ? "Normal Attack"
          : "Skill";
    owner = { kind, title: abilityTitle(p), prose: p, awakenings: [] };
    const original = p.original;
    if (kind === "Skill" && original) {
      // Older records can explicitly label both actions inside one original skill block.
      const special = /^Special Skill[ \t]*\r?$/im.exec(original.text);
      if (
        special &&
        /^Normal (?:Skill|Attack)[ \t]*\r?$/im.test(
          original.text.slice(0, special.index),
        )
      ) {
        const normal = original.text.slice(0, special.index).trimEnd();
        abilities.push({
          ...owner,
          kind: "Normal Attack",
          awakenings: [],
          prose: { ...p, original: { ...original, text: normal } },
        });
        owner.prose = {
          ...p,
          original: { ...original, text: original.text.slice(special.index) },
        };
      }
    }
    abilities.push(owner);
  }
  return abilities;
}

export function sourceLine(line: string, language: string, locale: Locale) {
  const trimmed = line.trim();
  if (
    locale !== "es" ||
    !/^en\b/i.test(language) ||
    !Object.hasOwn(translations, trimmed)
  )
    return { text: line, language };
  return {
    text: line.replace(trimmed, () => translations[trimmed]),
    language: "es",
  };
}

export function hasUntranslatedLines(p: Prose): boolean {
  return (
    !!p.original &&
    /^en\b/i.test(p.original.language) &&
    p.original.text
      .split(/\r?\n/)
      .some((line) => line.trim() && !Object.hasOwn(translations, line.trim()))
  );
}

const groupRules: [RegExp, MessageKey][] = [
  [/^(after being (attacked|hit)|when attacked)/i, "nrOnHit"],
  [/^(after death|upon death|once per battle.*reanimat)/i, "nrOnDeath"],
  [/^(?:for )?every .*hp loss/i, "nrHpLoss"],
  [/^(immune|ignores? \d+% enemy control|gains immunity)/i, "nrResist"],
  [/^(restores?|recovers?)\b.*fury/i, "nrFury"],
  [/^(dispels?|cleanses?|removes?)\b/i, "nrCleanse"],
  [/^(attacks?|deals?)\b/i, "nrStrike"],
  [/^heals?\b/i, "nrHealing"],
  [
    /^(increases|decreases) (?:self|her own)\b|^(born with|self enters)\b/i,
    "nrSelf",
  ],
  [/^(increases|decreases) .*?chakra (allies|enemies)'/i, "nrNature"],
  [
    /^(?:increases|decreases|makes|puts|gives) (?:all )?all(?:y|ies)\b|^(?:all )?all(?:y|ies)\b|^\d+ random all(?:y|ies)\b/i,
    "nrAllies",
  ],
  [
    /^(?:increases|decreases|makes|puts) (?:all )?enem(?:y|ies)\b|^(?:all )?enem(?:y|ies)\b|^\d+ random enem(?:y|ies)\b|^applies\b.*\b(?:enemy|enemies)\b/i,
    "nrEnemies",
  ],
];
const approvedLabels: Record<string, MessageKey> = {
  self: "nrSelf",
  allies: "nrAllies",
  enemies: "nrEnemies",
  hit: "nrOnHit",
  resist: "nrResist",
  strike: "nrStrike",
  heal: "nrHealing",
  clean: "nrCleanse",
  fury: "nrFury",
  death: "nrOnDeath",
  nature: "nrNature",
  loss: "nrHpLoss",
  note: "nrMechanics",
};
export interface ReadingLine {
  text: string;
  language: string;
  source: string;
}
export function groupedText(ability: Ability, locale: Locale) {
  const groups = new Map<MessageKey, ReadingLine[]>();
  const original = ability.prose.original;
  if (!original) return groups;
  const text = original.text.replace(/\r\n/g, "\n");
  if (/^en\b/i.test(original.language) && Object.hasOwn(reviewedGroups, text)) {
    for (const [label, en, es] of reviewedGroups[text]) {
      const key = approvedLabels[label];
      const group = groups.get(key) ?? [];
      group.push({
        text: locale === "es" ? es : en,
        language: locale,
        source: text.includes(en) ? en : text,
      });
      groups.set(key, group);
    }
    return groups;
  }
  for (const line of text.split("\n")) {
    const trimmed = line.trim();
    if (
      !trimmed ||
      trimmed === ability.title ||
      /^(normal|special) skill:?$/i.test(trimmed)
    )
      continue;
    const key =
      groupRules.find(([pattern]) => pattern.test(trimmed))?.[1] ??
      "nrMechanics";
    const group = groups.get(key) ?? [];
    group.push({
      ...sourceLine(trimmed, original.language, locale),
      source: trimmed,
    });
    groups.set(key, group);
  }
  return groups;
}
