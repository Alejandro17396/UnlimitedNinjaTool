import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import { PlayerComparison } from "./PlayerComparison";
import {
  summarizeScenarios,
  scenarioVerdict,
  singleScenario,
} from "./playerScenarioSummary";
import type {
  PlayerTerm,
  PlayerViews,
  PlayerRow,
  ComparisonItem,
  Differences,
} from "./comparisonApi";
import { setLocale } from "./i18n";
import { PopoverProvider } from "./PopoverProvider";
import { PlayerTableSession } from "./playerTableSettings";
import { matchesTheme, tableRows } from "./playerStatThemes";
import { layerSummary } from "./playerLayerSummary";
import type { ComponentProps } from "react";

const target = {
  side: "SELF",
  include_self: false,
  selection: "ALL",
  roles: [],
  natures: [],
  combat_types: [],
  character_ids: [],
  character_group_ids: [],
} as const;
function term(
  stat: string,
  value: number,
  side: "SELF" | "ENEMY" | "ALLY",
): PlayerTerm & { value: number } {
  return {
    stat,
    value,
    target: {
      ...target,
      side,
      include_self: side === "ALLY",
      roles: [],
      natures: [],
      combat_types: [],
      character_ids: [],
      character_group_ids: [],
    },
    operation: "ADD_PERCENT_POINTS",
    source: { description: "Talent", target_label: side },
    conditional: false,
    supported: true,
    stacking: "ADDITIVE",
    cap: null,
    qualifiers: {},
  };
}
const air = "stat:avoid_injury",
  layer = "basis:DAMAGE_AVOID_DEFENSE";
function row(
  stat: string,
  a: number,
  b: number,
  ai: number[],
  bi: number[],
  av: number[],
  bv: number[],
): PlayerRow {
  return {
    stat,
    operation: "ADD_PERCENT_POINTS",
    audience: "OWN",
    a: { value: a, unknown: false, parts: ai, natures: [] },
    b: { value: b, unknown: false, parts: bi, natures: [] },
    outcome: a === b ? "TIE" : a > b ? "A" : "B",
    component_values: [av, bv],
    dominance: null,
    context: { included: [], excluded: [], roles: [], proof_limited: false },
  };
}
const views: PlayerViews = {
  a: [term(air, 75, "SELF"), term("stat:damage_rate", -50, "ENEMY")],
  b: [term(air, 75, "SELF"), term(air, 40, "ALLY")],
  individual: [
    row(air, 75, 75, [0], [0], [75], [75]),
    { ...row(air, 0, 40, [], [1], [], [40]), audience: "ALLIES" },
  ],
  captured: [row(air, 75, 75, [0], [0], [75], [75])],
  potential: [row(air, 75, 115, [0], [0, 1], [75], [75, 40])],
  impact_captured: [row(layer, 125, 75, [0, 1], [0], [75, 50], [75])],
  impact_potential: [row(layer, 125, 115, [0, 1], [0, 1], [75, 50], [75, 40])],
};
async function showLayers(
  user: ReturnType<typeof userEvent.setup>,
  only = true,
) {
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Lectura de Acumulado" }),
    "layers",
  );
  if (only)
    await user.click(
      screen.getByRole("checkbox", { name: "Solo capas de daño" }),
    );
}

function layerFixture(): PlayerViews {
  const own = { ...views.potential[0], comparison_group: 0 };
  const enemy: PlayerRow = {
    ...row("stat:damage_rate", -50, 0, [1], [], [-50], []),
    comparison_group: 1,
    audience: "ENEMIES",
    outcome: "A",
  };
  const extra = ["stat:attack", "stat:crit_rate", "stat:speed"].map(
    (id, i) => ({
      ...row(id, 10, 10, [i + 2], [i + 2], [10], [10]),
      comparison_group: i + 2,
    }),
  );
  const projected = { ...views.impact_potential[0], comparison_group: 0 };
  const other: PlayerRow = {
    ...row(layer, 50, 0, [1], [], [50], []),
    comparison_group: 0,
    audience: "ALLIES",
  };
  const links: NonNullable<PlayerViews["potential_links"]> = [
    {
      original_group: 0,
      audience: "OWN",
      layer,
      beneficiary: "OWN",
      complete: true,
      cases: [[0, 0]],
    },
    {
      original_group: 1,
      audience: "ENEMIES",
      layer,
      beneficiary: "OWN",
      complete: true,
      cases: [[1, 0]],
    },
    {
      original_group: 1,
      audience: "ENEMIES",
      layer,
      beneficiary: "ALLIES",
      complete: true,
      cases: [[1, 1]],
    },
  ];
  return {
    ...views,
    a: [...views.a, ...extra.map((r) => term(r.stat, 10, "SELF"))],
    b: [...views.b, ...extra.map((r) => term(r.stat, 10, "SELF"))],
    potential: [own, enemy, ...extra],
    impact_potential: [projected, other],
    potential_links: links,
  };
}

it("retains originals when a layer is partial; the layer-only view preserves the engine scenarios", () => {
  const data = layerFixture();
  const links = data.potential_links!.map((l, i) =>
    i === 0 ? { ...l, complete: false } : l,
  );
  const mixed = layerSummary(
    data.potential,
    data.impact_potential,
    links,
    "ALL",
    false,
  );
  const main = mixed.rows.flatMap((g) => g.cases);
  expect(main).toContain(data.potential[0]);
  expect(main).toContain(data.potential[1]);
  expect(main).not.toContain(data.impact_potential[0]);
  expect(mixed.partial[0].cases).toContain(data.impact_potential[0]);
  expect(mixed.related(data.potential[0])).toEqual([data.impact_potential[0]]);
  const brief = layerSummary(
    data.potential,
    data.impact_potential,
    links,
    "ALL",
    true,
  );
  expect(brief.rows).toEqual(
    summarizeScenarios(data.impact_potential, "ALL", false).rows,
  );
  expect(
    layerSummary(data.potential, data.impact_potential, [], "ALL", false).rows,
  ).toEqual(summarizeScenarios(data.potential, "ALL", false).rows);
});

it("splits a shared original only when replacement differs between wearer and teammates", () => {
  const data = layerFixture();
  const own = { ...data.potential[0], shared_recipient_scope: true };
  const ally: PlayerRow = { ...own, audience: "ALLIES" };
  const l0 = data.potential_links![0];
  const l1 = {
    ...l0,
    audience: ally.audience,
    beneficiary: ally.audience,
    complete: false,
    cases: [[1, 1] as [number, number]],
  };
  const summary = layerSummary(
    [own, ally],
    data.impact_potential,
    [l0, l1],
    "ALL",
    false,
  );
  expect(summary.rows.map((g) => [g.cases[0].stat, g.audience])).toEqual([
    [layer, "OWN"],
    [air, "ALLIES"],
  ]);
});

it("compares differences in the selected reading when equal layers have different sources", async () => {
  const user = userEvent.setup();
  const data = layerFixture();
  data.impact_potential = [
    row(layer, 115, 115, [0, 1], [0, 1], [75, 40], [75, 40]),
  ];
  data.a[1] = term("stat:damage_rate", -40, "ENEMY");
  data.potential[1] = {
    ...data.potential[1],
    a: { ...data.potential[1].a, value: -40 },
    component_values: [[-40], []],
  };
  data.potential_links = data.potential_links!.slice(0, 2);
  render(<ComparisonUnderTest {...filterFixture()} views={data} />);
  await user.click(screen.getByRole("button", { name: "Acumulado" }));
  await user.click(screen.getByRole("button", { name: "Propio" }));
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Condiciones" }),
    "potential",
  );
  await showLayers(user, false);
  const layerRow = screen.getByRole("row", { name: /Protección DR/ });
  expect(within(layerRow).getAllByText("115 ptos. nominales")).toHaveLength(2);
  await user.click(
    within(layerRow).getByRole("button", { name: /Empate.*Procedencia/ }),
  );
  expect(
    within(screen.getByRole("dialog")).getByRole("button", {
      name: /75%.*115%.*40 pp/,
    }),
  ).toBeVisible();
  await user.keyboard("{Escape}");
  await user.click(screen.getByRole("checkbox", { name: "Solo diferencias" }));
  expect(screen.queryByRole("table")).toBeNull();
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Lectura de Acumulado" }),
    "stats",
  );
  expect(screen.getByRole("table")).toHaveTextContent("115%");
});

it("mixes units once, opens original comparisons, suspends layer-only for enemies and paginates after filtering", async () => {
  const user = userEvent.setup(),
    data = layerFixture();
  render(
    <ComparisonUnderTest
      {...filterFixture()}
      views={data}
      labels={{
        [air]: "AIR",
        "stat:damage_rate": "DR",
        "stat:attack": "Attack",
        "stat:crit_rate": "Crit",
      }}
    />,
  );
  const btn = (name: string) => screen.getByRole("button", { name });
  const checkbox = (name: string) => screen.getByRole("checkbox", { name });
  await user.click(btn("Acumulado"));
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Condiciones" }),
    "potential",
  );
  await showLayers(user, false);
  await user.click(btn("Propio"));
  const table = () => within(screen.getByRole("table"));
  expect(table().getAllByRole("rowheader")).toHaveLength(2);
  expect(table().getByText("125 ptos. nominales")).toBeVisible();
  expect(table().getAllByText("10%")).toHaveLength(2);
  const breakdown = table().getByRole("button", {
    name: /Protección DR.*Procedencia/,
  });
  await user.click(breakdown);
  const panel = () => within(screen.getByRole("dialog"));
  const original = panel().getByRole("button", { name: /AIR.*75%.*115%/ });
  expect(original).toHaveTextContent(/Sesshomaru \+40 pp/);
  await user.click(original);
  expect(panel().getByText(/115%/, { selector: "strong" })).toBeVisible();
  await user.keyboard("{Escape}");
  expect(breakdown).toHaveFocus();
  await user.click(checkbox("Solo diferencias"));
  expect(table().getAllByRole("rowheader")).toHaveLength(1);
  await user.click(checkbox("Solo capas de daño"));
  await user.click(btn("Enemigos"));
  expect(checkbox("Solo capas de daño")).toBeDisabled();
  expect(table().getByText("-50%")).toBeVisible();
  await user.click(table().getByRole("button", { name: /DR.*Procedencia/ }));
  expect(
    panel().getAllByRole("button", { name: /Protección DR/ }),
  ).toHaveLength(2);
  await user.keyboard("{Escape}");
  await user.click(btn("Propio"));
  expect(checkbox("Solo capas de daño")).toBeChecked();
  await user.click(table().getByRole("button", { name: /Ocultar Protección/ }));
  expect(screen.getByRole("status")).toBeVisible();
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Lectura de Acumulado" }),
    "stats",
  );
  expect(table().getByText("115%")).toBeVisible();
  expect(
    screen.queryByRole("button", { name: /Mostrar filas ocultas/ }),
  ).toBeNull();
});
function item(name: string): ComparisonItem {
  return {
    visual_name: name,
    selection: {
      name,
      recipe: {
        type: "NINJA_BASE",
        character_id: name,
        awakening_stage: "AW1",
      },
      catalogue_recipe: null,
      captured_at: "test",
      origin: "LIBRARY",
    },
    domain: "NINJA",
    source_type: "BASE",
    equipped: 0,
    total: 14,
    issues: [],
    can_open: true,
    metadata: { nature: "NONE" },
    catalogue: { pack_id: "demo", pack_version: "1", revision: 1 },
    attributes: {},
    builder_recipe: null,
    documentary: [],
    bonus_rows: {},
    effect_rows: {},
  };
}
const differences: Differences = {
  numeric: [],
  effects: [],
  components: [],
  bonuses: [],
  immunities: [],
  documentation: [],
};
beforeEach(() => setLocale("es"));
function ComparisonUnderTest(props: ComponentProps<typeof PlayerComparison>) {
  return (
    <PopoverProvider>
      <PlayerTableSession
        a={props.a.selection}
        b={props.b.selection}
        revision={props.a.catalogue.revision}
      >
        <PlayerComparison {...props} />
      </PlayerTableSession>
    </PopoverProvider>
  );
}

function filterFixture() {
  const stats = [
    "attack",
    "crit_rate",
    "damage_rate",
    "avoid_injury",
    "control_resistance",
    "speed",
  ].map((id) => "stat:" + id);
  const a = stats.map((stat) => term(stat, 20, "SELF"));
  const b = stats.map((stat, i) => term(stat, i === 1 ? 20 : 10, "SELF"));
  const self = stats.map((stat, i) =>
    row(stat, a[i].value, b[i].value, [i], [i], [a[i].value], [b[i].value]),
  );
  a.push(term("stat:damage_rate", -30, "ENEMY"));
  const enemy: PlayerRow = {
    ...row("stat:damage_rate", -30, 0, [6], [], [-30], []),
    audience: "ENEMIES",
  };
  const contributions = [...self, enemy];
  return {
    a: item("Naruto"),
    b: item("Sesshomaru"),
    d: differences,
    labels: Object.fromEntries(stats.map((s) => [s, s.slice(5)])),
    pageSize: 2,
    views: {
      ...views,
      a,
      b,
      individual: contributions,
      captured: contributions,
      potential: contributions,
    },
  };
}

it("shows an unspecified BASE Power next to a quantified Power in the table and breakdown", async () => {
  const user = userEvent.setup();
  const base = row("stat:power", 0, 60, [0], [0], [], [60]);
  const opening: PlayerRow = {
    ...base,
    a: { ...base.a, value: null, unknown: true },
    outcome: "UNKNOWN",
  };
  render(
    <ComparisonUnderTest
      {...filterFixture()}
      labels={{ "stat:power": "Power" }}
      views={{
        ...views,
        a: [{ ...term("stat:power", 0, "SELF"), value: null, supported: false }],
        b: [term("stat:power", 60, "SELF")],
        individual: [opening],
      }}
    />,
  );
  const table = within(screen.getByRole("table"));
  expect(table.getByText("60%")).toBeVisible();
  expect(table.getAllByText("Desconocido").length).toBeGreaterThan(0);
  await user.click(table.getByRole("button", { name: /Procedencia y desglose/ }));
  const detail = screen.getByRole("dialog");
  expect(within(detail).getByText("Desconocido")).toBeVisible();
  expect(detail).not.toHaveTextContent(/NaN|(?:^|\s)0%/);
});

it("classifies catalogue mechanics by recipient and nominal layers by purpose", () => {
  for (const [id, enemy, yes, no] of [
    ["stat:damage_rate", false, "offense", "defense"],
    ["stat:damage_rate", true, "defense", "offense"],
    [air, true, "offense", "defense"],
    ["stat:attack_reduction_resistance", false, "offense", "control"],
    ["stat:control_resistance", false, "control", "offense"],
    ["stat:speed", false, "utility", "offense"],
    [layer, false, "defense", "offense"],
    ["basis:FINAL_DAMAGE_OFFENSE", false, "offense", "defense"],
  ] as const) {
    expect(matchesTheme(id, enemy, yes)).toBe(true);
    expect(matchesTheme(id, enemy, no)).toBe(false);
  }
  expect(matchesTheme("stat:force", false, "defense")).toBe(true);
  expect(matchesTheme("stat:force", false, "offense")).toBe(true);
  expect(matchesTheme("stat:healing_rate", false, "utility")).toBe(true);
  expect(matchesTheme("stat:healing_rate", false, "defense")).toBe(true);
  for (const theme of [
    "offense",
    "defense",
    "control",
    "utility",
    "all",
  ] as const)
    expect(matchesTheme("stat:unclassified", false, theme)).toBe(
      theme === "all",
    );
});

it("keeps distinct source actions identifiable after reordering and exchanging sides", () => {
  const terms = [1, 2].map((i) => ({
    ...term(air, 20, "SELF"),
    source: { effect_id: "same-effect", action_index: i },
  }));
  const data = { ...views, a: terms, b: [] };
  const rs = terms.map((_, i) => row(air, 20, 0, [i], [], [20], []));
  const ids = tableRows(rs.map(singleScenario), data, ["first", "second"]).map(
    (r) => r.id,
  );
  expect(new Set(ids).size).toBe(2);
  const swapped = [...rs].reverse().map((r) =>
    singleScenario({
      ...r,
      a: r.b,
      b: r.a,
      component_values: [[], [20]],
      outcome: "B",
    }),
  );
  expect(
    tableRows(swapped, { ...data, a: [], b: terms }, ["second", "first"]).map(
      (r) => r.id,
    ),
  ).toEqual([...ids].reverse());
});

it("applies themes, differences and hiding before pagination and restores keyboard focus", async () => {
  const user = userEvent.setup(),
    props = filterFixture();
  render(<ComparisonUnderTest {...props} />);
  const theme = screen.getByRole("combobox", { name: "Tema" });
  const hide = () => screen.getAllByRole("button", { name: /^Ocultar / });
  await user.selectOptions(theme, "offense");
  expect(hide()).toHaveLength(2);
  await user.click(screen.getByRole("button", { name: "Siguiente" }));
  expect(hide()).toHaveLength(1);
  await user.click(hide()[0]);
  expect(hide()).toHaveLength(2);
  expect(hide()[0]).toHaveFocus();
  expect(screen.queryByRole("button", { name: "Siguiente" })).toBeNull();
  await user.click(screen.getByRole("checkbox", { name: "Solo diferencias" }));
  expect(hide()).toHaveLength(1);
  await user.click(hide()[0]);
  expect(screen.getByRole("status")).toHaveTextContent("No hay filas visibles");
  const restore = screen.getByRole("button", {
    name: "Mostrar filas ocultas (2)",
  });
  expect(restore).toHaveFocus();
  await user.keyboard("{Enter}");
  expect(theme).toHaveFocus();
  expect(hide()).toHaveLength(2);
  await user.click(screen.getByRole("button", { name: "Enemigos" }));
  expect(screen.queryByRole("table")).toBeNull();
  await user.selectOptions(theme, "defense");
  expect(screen.getByRole("table")).toHaveTextContent("-30%");
  await user.click(screen.getByRole("button", { name: "Restablecer filtros" }));
  expect(theme).toHaveValue("all");
  expect(screen.getByRole("button", { name: "Todos" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  expect(screen.getByRole("checkbox")).not.toBeChecked();
  await user.click(hide()[0]);
  expect(hide()).toHaveLength(2);
});

it("keeps hides local to mode and condition, follows a swap and resets on a new selection", async () => {
  const user = userEvent.setup(),
    props = filterFixture();
  const { rerender } = render(<ComparisonUnderTest {...props} />);
  const button = (name: string) => screen.getByRole("button", { name });
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Tema" }),
    "offense",
  );
  await user.click(screen.getByRole("button", { name: /^Ocultar attack/ }));
  await user.click(button("Acumulado"));
  expect(screen.getByRole("button", { name: /^Ocultar attack/ })).toBeVisible();
  await user.click(screen.getByRole("button", { name: /^Ocultar attack/ }));
  const conditions = screen.getByRole("combobox", { name: "Condiciones" });
  await user.selectOptions(conditions, "potential");
  expect(screen.getByRole("button", { name: /^Ocultar attack/ })).toBeVisible();
  await user.selectOptions(conditions, "captured");
  expect(button("Mostrar filas ocultas (1)")).toBeVisible();
  await showLayers(user);
  expect(screen.getByRole("status")).toBeVisible();
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Tema" }),
    "defense",
  );
  expect(
    screen.getByRole("button", { name: /^Ocultar Protección DR/ }),
  ).toBeVisible();
  await user.click(button("Individual"));
  const swap = (r: PlayerRow): PlayerRow => ({
    ...r,
    a: r.b,
    b: r.a,
    component_values: [r.component_values[1], r.component_values[0]],
    outcome: r.outcome === "A" ? "B" : r.outcome === "B" ? "A" : r.outcome,
  });
  rerender(
    <ComparisonUnderTest
      {...props}
      a={props.b}
      b={props.a}
      views={{
        ...props.views,
        a: props.views.b,
        b: props.views.a,
        individual: props.views.individual.map(swap),
      }}
    />,
  );
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Tema" }),
    "offense",
  );
  expect(screen.queryByRole("button", { name: /^Ocultar attack/ })).toBeNull();
  expect(button("Mostrar filas ocultas (1)")).toBeVisible();
  rerender(<ComparisonUnderTest {...props} a={item("Nueva selección")} />);
  expect(screen.getByRole("combobox", { name: "Tema" })).toHaveValue("all");
  expect(
    screen.queryByRole("button", { name: /Mostrar filas ocultas/ }),
  ).toBeNull();
  expect(screen.getByRole("button", { name: /^Ocultar attack/ })).toBeVisible();
});

it.each(["es", "en"] as const)(
  "opens and dismisses localized mode and condition help by keyboard (%s)",
  async (lang) => {
    setLocale(lang);
    const user = userEvent.setup();
    render(<ComparisonUnderTest {...filterFixture()} />);
    await user.tab();
    const help = screen.getByRole("button", {
      name: lang === "es" ? /Ayuda sobre modos/ : /Help with comparison/,
    });
    expect(help).toHaveFocus();
    await user.keyboard("{Enter}");
    const panel = screen.getByRole("region", {
      name: help.getAttribute("aria-label")!,
    });
    for (const word of lang === "es"
      ? [
          "Individual",
          "Acumulado",
          "Capas de daño",
          "Tal como está",
          "Con requisitos cumplidos",
        ]
      : [
          "Individual",
          "Accumulated",
          "Damage layers",
          "As configured",
          "With requirements met",
        ])
      expect(within(panel).getByText(word)).toBeVisible();
    await user.keyboard("{Escape}");
    expect(
      screen.queryByRole("region", { name: help.getAttribute("aria-label")! }),
    ).toBeNull();
    expect(help).toHaveFocus();
  },
);

it.each(["EQUIPMENT", "ACCESSORY"] as const)(
  "filters and restores a %s wearer's rows with the shared controls",
  async (domain) => {
    const props = filterFixture(),
      user = userEvent.setup();
    const gear = (name: string): ComparisonItem => {
      const i = item(name);
      return {
        ...i,
        domain,
        selection: {
          ...i.selection,
          recipe:
            domain === "EQUIPMENT"
              ? {
                  type: "EQUIPMENT_SET",
                  set_id: name,
                  stage: "BASE",
                  weapon: null,
                }
              : { type: "ACCESSORY_SET", set_id: name, stage: "BASE" },
        },
      };
    };
    render(<ComparisonUnderTest {...props} a={gear("A")} b={gear("B")} />);
    await user.click(screen.getByRole("button", { name: "Acumulado" }));
    await user.click(screen.getByRole("button", { name: "Portador" }));
    expect(screen.queryByRole("combobox", { name: "Condiciones" })).toBeNull();
    await user.selectOptions(
      screen.getByRole("combobox", { name: "Tema" }),
      "control",
    );
    await user.click(
      screen.getByRole("button", { name: /^Ocultar control_resistance/ }),
    );
    expect(screen.getByRole("status")).toBeVisible();
    await user.click(
      screen.getByRole("button", { name: "Restablecer filtros" }),
    );
    expect(screen.getByRole("table")).toBeVisible();
    expect(
      screen.queryByRole("button", { name: /Mostrar filas ocultas/ }),
    ).toBeNull();
  },
);

function region(a: number, b: number, included: boolean): PlayerRow {
  const predicate = {
    opponent: false,
    target: { ...views.b[1].target, natures: ["WATER"] },
  };
  return {
    ...row(layer, a, b, a ? [1] : [], b ? [1] : [], a ? [a] : [], b ? [b] : []),
    audience: "ALLIES",
    comparison_group: 0,
    context: {
      included: included ? [predicate] : [],
      excluded: included ? [] : [predicate],
      roles: [],
      proof_limited: false,
    },
  };
}
it("suppresses only proven empty cases and keeps their original coverage", () => {
  const empty = region(0, 0, false),
    active = region(0, 40, true);
  const total = (pool: PlayerRow[]) => summarizeScenarios(pool, "ALL", false);
  expect(total([empty, active]).rows[0]).toMatchObject({
    cases: [active],
    coverage: [empty, active],
  });
  expect(total([empty])).toEqual({ rows: [], empty: [empty] });
  for (const r of [
    region(30, 30, true),
    region(60, 60, true),
    {
      ...empty,
      a: { ...empty.a, parts: [0, 1] },
      component_values: [[10, -10], []] as [number[], number[]],
    },
    {
      ...empty,
      a: { ...empty.a, parts: [0] },
      component_values: [[0], []] as [number[], number[]],
    },
    { ...empty, outcome: "UNKNOWN" as const, a: { ...empty.a, unknown: true } },
    { ...empty, b: { ...empty.b, value: null } },
    { ...empty, context: { ...empty.context, proof_limited: true } },
  ]) {
    expect(total([r]).rows[0].cases).toEqual([r]);
  }
});
it("compares joint cases, including ties, crossings, unknowns, and swapping options", () => {
  const verdict = (rs: PlayerRow[], only = false) =>
    scenarioVerdict(summarizeScenarios(rs, "ALL", only).rows[0]);
  expect(verdict([region(50, 0, false), region(50, 40, true)])).toBe("A");
  expect(verdict([region(0, 50, false), region(40, 50, true)])).toBe("B");
  expect(verdict([region(50, 10, false), region(20, 40, true)])).toBe(
    "CROSSED",
  );
  expect(verdict([region(10, 50, false), region(40, 20, true)])).toBe(
    "CROSSED",
  );
  expect(verdict([region(30, 30, false), region(40, 30, true)], true)).toBe(
    "A_OR_TIE",
  );
  expect(
    verdict([
      region(40, 30, false),
      {
        ...region(40, 0, true),
        b: { value: null, unknown: true, parts: [], natures: [] },
        outcome: "UNKNOWN",
      },
    ]),
  ).toBe("UNKNOWN");
  expect(
    verdict([
      region(40, 30, false),
      { ...region(40, 0, true), outcome: "QUANTITY" },
    ]),
  ).toBe("QUANTITY");
});
it("merges wearer and teammates only for the same all-team calculation and sources", () => {
  const own = {
    ...row(layer, 35, 0, [0], [], [35], []),
    comparison_group: 0,
    shared_recipient_scope: true,
  };
  const ally: PlayerRow = { ...own, audience: "ALLIES" };
  const all = (r: PlayerRow) => summarizeScenarios([own, r], "ALL", false).rows;
  expect(all(ally)).toEqual([
    { audience: "TEAM", cases: [own, ally], coverage: [own, ally] },
  ]);
  for (const scope of ["OWN", "ALLIES"] as const)
    expect(
      summarizeScenarios([own, ally], scope, false).rows[0].cases,
    ).toHaveLength(1);
  for (const different of [
    { ...ally, shared_recipient_scope: false },
    { ...ally, comparison_group: 1 },
    { ...ally, operation: "ADD_FLAT" },
    { ...ally, context: region(35, 0, true).context },
    { ...ally, a: { ...ally.a, parts: [1] } },
    { ...ally, a: { ...ally.a, value: 40 } },
    { ...ally, b: { ...ally.b, unknown: true }, outcome: "UNKNOWN" as const },
  ])
    expect(all(different)).toHaveLength(2);
  expect(
    summarizeScenarios(
      [
        { ...own, comparison_group: undefined },
        { ...ally, comparison_group: undefined },
      ],
      "ALL",
      false,
    ).rows,
  ).toHaveLength(2);
});
it("shows one conditional conclusion with both differences and retains empty AIR coverage in the drawer", async () => {
  const user = userEvent.setup();
  const [outside, inside] = [region(50, 0, false), region(50, 40, true)];
  const captured = [region(0, 0, false), region(0, 40, true)].map((r) => ({
    ...r,
    stat: air,
  }));
  const data = {
    ...views,
    captured,
    impact_captured: [outside, inside],
    impact_potential: [views.impact_potential[0], outside, inside],
  };
  render(
    <ComparisonUnderTest
      views={data}
      a={item("Mitsuki")}
      b={item("Susano")}
      d={differences}
      labels={{ [air]: "Avoid Injury Rate", "stat:damage_rate": "Damage Rate" }}
    />,
  );
  await user.click(screen.getByRole("button", { name: "Acumulado" }));
  const table = within(screen.getByRole("table"));
  expect(table.getAllByRole("row")).toHaveLength(2);
  expect(table.getByRole("rowheader")).toHaveTextContent(/Agua/);
  expect(table.queryByText(/Excepto/)).toBeNull();
  await user.click(
    table.getByRole("button", { name: /Procedencia y desglose/ }),
  );
  const panel = () => within(screen.getByRole("dialog"));
  const empty = panel().getByRole("button", {
    name: /Excepto.*0%.*0%.*Empate/,
  });
  await user.click(empty);
  expect(panel().getAllByText("Sin aportación")).toHaveLength(2);
  await user.keyboard("{Escape}");
  await showLayers(user);
  expect(screen.getByText(/La captura fija la naturaleza/)).toBeVisible();
  expect(table.getAllByRole("row")).toHaveLength(2);
  expect(table.getByText("0 o 40 ptos. nominales")).toBeVisible();
  await user.click(
    table.getByRole("button", {
      name: /Mitsuki aporta más en todos los casos/,
    }),
  );
  expect(
    panel().getByRole("button", { name: /Excepto.*Mitsuki \+50/ }),
  ).toBeVisible();
  await user.click(panel().getByRole("button", { name: /Agua.*Mitsuki \+10/ }));
  expect(
    panel().getByText(/40 ptos. nominales/, { selector: "b" }),
  ).toBeVisible();
  await user.keyboard("{Escape}");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Condiciones" }),
    "potential",
  );
  expect(table.getAllByRole("row")).toHaveLength(3);
  await user.click(screen.getByRole("button", { name: "Propio" }));
  expect(table.getByText("115 ptos. nominales")).toBeVisible();
});
it("keeps documentary ranked HP outside the general aura and displays its report separately", async () => {
  const user = userEvent.setup();
  const grant = {
    stat: "stat:hp",
    rank_stat: air,
    highest: true,
    value: 30,
    text: "Increases the highest avoid injury ally’s hp by 30%.",
  };
  render(
    <ComparisonUnderTest
      views={views}
      a={item("Mitsuki")}
      b={item("Susano")}
      d={differences}
      labels={{ [air]: "Avoid Injury Rate", "stat:hp": "HP" }}
      grants={[[], [grant]]}
    />,
  );
  const table = screen.getByRole("table");
  const grantRow = within(table).getByRole("row", { name: /Aliado con mayor/ });
  expect(within(grantRow).getByText("Sin registro equivalente")).toBeVisible();
  await user.click(
    within(grantRow).getByRole("button", { name: /Documentado/ }),
  );
  expect(
    within(screen.getByRole("dialog")).getByText(grant.text),
  ).toBeVisible();
  await user.keyboard("{Escape}");
  await user.click(screen.getByRole("button", { name: "Acumulado" }));
  expect(within(table).queryByText(/Aliado con mayor/)).toBeNull();
  expect(screen.getByText(/Susano · HP.*30%/)).toBeVisible();
});
it("starts with individual sources, switches coherent policies and opens composition outside the table", async () => {
  const user = userEvent.setup();
  render(
    <ComparisonUnderTest
      views={views}
      a={item("Mitsuki")}
      b={item("Susano")}
      d={differences}
      labels={{ [air]: "Avoid Injury Rate", "stat:damage_rate": "Damage Rate" }}
    />,
  );
  const button = (name: string) => screen.getByRole("button", { name });
  expect(button("Individual")).toHaveAttribute("aria-pressed", "true");
  expect(button("Todos")).toHaveAttribute("aria-pressed", "true");
  expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(3);
  await user.click(button("Aliados"));
  expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(2);
  await user.click(button("Todos"));
  await user.click(button("Acumulado"));
  expect(within(screen.getByRole("table")).getAllByText("75%")).toHaveLength(2);
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Condiciones" }),
    "potential",
  );
  expect(within(screen.getByRole("table")).getByText("115%")).toBeVisible();
  await showLayers(user);
  const table = screen.getByRole("table");
  expect(within(table).getAllByRole("row")).toHaveLength(2);
  const opener = within(table).getByRole("button", {
    name: /Mitsuki \+10 ptos/,
  });
  await user.click(opener);
  const dialog = screen.getByRole("dialog");
  expect(table).not.toContainElement(dialog);
  expect(within(dialog).getByText("50 ptos. nominales")).toBeVisible();
  expect(within(dialog).getByText(/-50%/)).toBeVisible();
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(opener).toHaveFocus();
});
