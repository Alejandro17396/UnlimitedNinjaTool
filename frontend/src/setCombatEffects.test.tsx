import { render, within, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { CombatNotes } from "./ComparisonOverview";
import {
  documents,
  ruleEvidence,
  sameAction,
  sourceEvents,
} from "./combatEvidence";
import { setCombatEffects } from "./setCombatEffects";
import { setLocale } from "./i18n";
import type {
  ComparisonItem,
  Differences,
  SemanticDifference,
  SemanticFact,
} from "./comparisonApi";

const clause =
  "After releasing skill, puts 2 random allies into Strong state (20%) for 2 rounds";
const target = { side: "ALLY", selection: "RANDOM", count: 2 };
const effect = {
  type: "APPLY_STATUS",
  status_id: "status:strong",
  magnitude_percent: 20,
  duration_rounds: 2,
};
const doc = {
  ...effect,
  trigger: "AFTER_SKILL",
  chance_percent: 40,
  target,
  raw_text: clause,
};
const fact = (
  semantics: Record<string, unknown>,
  lineage = "pair",
): SemanticFact => ({
  lineage,
  label: "Chakra pair",
  semantics,
  source: {},
  reasons: [],
});
const left = (a: SemanticFact): SemanticDifference => ({
  a,
  b: null,
  change: "REMOVED",
  changed_fields: [],
});
const item = (name: string) =>
  ({
    domain: "ACCESSORY",
    selection: { name },
    effect_rows: {},
    visual_name: name,
  }) as ComparisonItem;
const a = item("Left set"),
  b = item("Right set");
function comparison(
  raw: unknown,
  source: string,
  actions: SemanticFact[] = [],
): Differences {
  const set_id = "accessory_set:test";
  return {
    effects: actions.map(left),
    bonuses: [
      left(
        fact({
          state: "ACTIVE",
          set_id,
          stage: "R1",
          category: "CHAKRA",
          active: { documented_mechanics_json: raw },
        }),
      ),
    ],
    documentation: [
      left({
        ...fact({ source_text: source }),
        source: {
          build_source: { set_id, threshold: 2, stage: "R1", pair: "CHAKRA" },
        },
      }),
    ],
    numeric: [],
    immunities: [],
    components: [],
  } as Differences;
}

it("requires a compatible action, recipient and parameters before linking a rule", () => {
  const rule = ruleEvidence(
    { trigger: "ON_SKILL", target, chance: 40, chance_scope: "PER_TARGET" },
    effect,
  );
  const match = (overrides: Record<string, unknown>) => {
    const [d] = documents({ effects: [{ ...doc, ...overrides }] }).entries;
    return sameAction(d, d.outcomes[0], rule);
  };
  expect(match({})).toBe(true);
  for (const different of [
    { target: { ...target, count: 1 } },
    { target: { ...target, side: "ENEMY" } },
    { chance_percent: 30 },
    { magnitude_percent: 10 },
    { duration_rounds: 3 },
    { status_id: "status:bond" },
    { chance_scope: "PER_ACTIVATION" },
    { conditions: [{ type: "REQUIRES_STATUS" }] },
  ])
    expect(match(different)).toBe(false);
});

it("keeps ambiguous candidates, separate stages and a second recipient", () => {
  const shared = { trigger: "ON_SKILL", actions: [effect], chance: 40, target };
  const rule = (id: string, stage: string) => ({
    ...fact(shared, id),
    source: {
      build_source: {
        set_id: "accessory_set:test",
        stage,
        threshold: 2,
        pair: "CHAKRA",
      },
    },
  });
  const docs = { effects: [doc, { ...doc, target: { ...target, count: 1 } }] };
  const notes = (rules: SemanticFact[]) =>
    setCombatEffects(comparison(docs, clause, rules), "a", a);
  expect(notes([rule("effect:a", "R1")]).map((n) => n.evidence)).toEqual([
    "ceRule",
    "cmpRecordedOnly",
  ]);
  expect(notes([rule("effect:a", "BASE")])).toHaveLength(3);
  expect(notes([rule("effect:a", "R1"), rule("effect:b", "R1")])).toHaveLength(
    4,
  );
});

it("reads a composite original without guessing a missing chance or confusing stat names with triggers", () => {
  const text =
    "After releasing skill, puts self into Strong state (20%) for 2 rounds and has a 35% chance to put 2 random allies into Strong state (10%) for 1 round";
  const notes = setCombatEffects(comparison("invalid-json", text), "a", a);
  expect(notes).toHaveLength(2);
  expect(notes[0].gaps).toContain("Chance");
  expect(notes[1].context).toMatch(/2 random allies.*35%.*1 round/i);
  expect(notes[1].text).toMatch(/Intensity 10%/);
  expect(notes.every((n) => n.source?.includes(text))).toBe(true);
  expect(sourceEvents("Bonus damage after attack +20%")).toEqual([]);
  expect(sourceEvents("Deals damage after being attacked")[0].trigger).toBe(
    "ON_ATTACKED",
  );
});

it("retains a second outcome when a documentary record quotes the whole sentence", () => {
  const sentence =
    "After releasing skill, puts self into Strong state (20%) for 2 rounds and heals 2 random allies";
  const one = {
    ...doc,
    raw_text: sentence,
    chance_percent: null,
    target: { side: "SELF" },
  };
  const entries = setCombatEffects(
    comparison({ effects: [one] }, sentence),
    "a",
    a,
  );
  expect(entries).toHaveLength(2);
  expect(entries[0].text).toContain("Strong");
  expect(entries[1].text).toContain("heals 2 random allies");
  expect(entries[1].source).toContain(sentence);
});

it("displays the published Charm percentage even for older prose-only captures in both languages", () => {
  const raw =
    "After released a skill, has 50% chance to make 1 random enemy enter Charm State for 2 rounds";
  const d = comparison(undefined, raw);
  d.documentation[0].a!.source.build_source = {
    set_id: "equipment_set:arcane",
    threshold: 6,
    stage: "BASE",
  };
  try {
    for (const [locale, published] of [
      ["en", "50% published · interpretation pending"],
      ["es", "50% publicado · interpretación pendiente"],
    ] as const) {
      setLocale(locale);
      const notes = setCombatEffects(d, "a", a);
      expect(notes).toHaveLength(1);
      expect(notes[0].context).toContain(published);
      expect(notes[0].source).toContain(raw);
      expect(notes[0].context).not.toMatch(/chance|probabilidad|tasa/i);
    }
  } finally {
    setLocale("en");
  }
});

it("renders the same evidence in Summary and Effects & Actions, with access to the original", async () => {
  const onMore = vi.fn();
  const d = comparison(
    {
      effects: [
        doc,
        { ...doc, status_id: "status:bond" },
        { ...doc, status_id: "status:upwind" },
      ],
    },
    clause,
  );
  const { rerender } = render(
    <CombatNotes d={d} a={a} b={b} onMore={onMore} />,
  );
  const section = within(
    screen.getByRole("heading", { name: "Left set" }).closest("section")!,
  );
  expect(section.getAllByRole("listitem")).toHaveLength(2);
  expect(section.getByText("+1 more")).toBeVisible();
  await userEvent.click(
    screen.getByRole("button", { name: /See all effects/ }),
  );
  expect(onMore).toHaveBeenCalledOnce();
  rerender(<CombatNotes full d={d} a={a} b={b} />);
  const entries = section.getAllByRole("listitem");
  expect(entries).toHaveLength(3);
  const strong = within(entries[0]);
  expect(strong.getByText(/Strong · Intensity 20%/)).toBeVisible();
  expect(strong.getByText(/Chance 40%/)).toBeVisible();
  expect(strong.getByText(/Documented · not evaluated/)).toBeVisible();
  expect(strong.getByText(/Chakra pair.*2\/2.*R1/)).toBeVisible();
  await userEvent.click(strong.getByText("Parameters and original source"));
  expect(strong.getByText(clause)).toBeVisible();
  expect(
    screen.getByText("No conditional action in this result."),
  ).toBeVisible();
});
