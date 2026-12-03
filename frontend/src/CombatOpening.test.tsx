import { fireEvent, render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { CombatStateChoices } from "./CombatStateChoices";
import { StateStrip } from "./CombatOpening";
import { PopoverProvider } from "./PopoverProvider";
import { states, type Active, type Allocation } from "./combatScenario";
import { stateKey, type CombatRule } from "./combatRules";

it("groups applications by effect, exposes the separate rolls and keeps control and DoT in Special", () => {
  const pick = vi.fn();
  const make = (key: string, id: string, label: string, source: string): Allocation => ({
    key, effect: {id}, label, source, eligible: ["oro"], selected: [], max: 1,
    required: false, fixed: false, blocked: [],
  });
  const groups = [
    make("crit1","crit_resistance_reduction","Crit Resistance Reduction","Shikamaru"),
    make("crit2","crit_resistance_reduction","Crit Resistance Reduction","Natsu"),
    make("dmg","finalDamageDown","Final Damage ↓","Sakura"),
    make("dot","incinerate","Incinerate","Natsu"),
    make("cc","wind_bound","Wind Bound","Shikamaru"),
    { ...make("clean1","CLEANSE_DEBUFFS","Cleanse debuffs · 35% · possible hit","Orochimaru"), hitBy: "Shikamaru" },
    { ...make("clean2","CLEANSE_DEBUFFS","Cleanse debuffs · 35%","Orochimaru"), hitBy: "Natsu" },
  ];
  render(<CombatStateChoices unitKey="oro" active={[]} groups={groups} choose={pick} />);
  expect(screen.getAllByText("Crit Resistance Reduction")).toHaveLength(1);
  expect(screen.queryByText("Incinerate")).toBeNull();
  fireEvent.click(screen.getByText("Crit Resistance Reduction"));
  fireEvent.click(screen.getByRole("checkbox", { name: /Natsu/ }));
  expect(pick).toHaveBeenLastCalledWith("crit2", ["oro"]);
  fireEvent.click(screen.getByRole("button", {name: "Offensive · 1"}));
  expect(screen.getByText("Final Damage dealt ↓")).toBeVisible();
  fireEvent.click(screen.getByRole("button", {name: "Special · 3"}));
  expect(screen.getByText("Incinerate")).toBeVisible();
  expect(screen.getByText("Wind Bound")).toBeVisible();
  fireEvent.click(screen.getByText("Cleanse debuffs"));
  fireEvent.click(screen.getByRole("checkbox", {name: /possible hit.*Hit by Shikamaru/}));
  expect(pick).toHaveBeenLastCalledWith("clean1", ["oro"]);
  expect(screen.getByRole("checkbox", {name: /Hit by Natsu/})).not.toBeChecked();
});

it("renders catalogue stat changes with their directional Ward and Sakura artwork", () => {
  const items = [
    ["stat:avoid_injury:up", "avoid_injury", 30, "Avoid-Injury ↑"],
    ["stat:final_damage_reduction:up", "final_damage_reduction", 20, "Final Damage Reduction ↑"],
    ["stat:control_resistance:up", "control_resistance", 25, "CC Resistance ↑"],
    ["stat:final_damage:down", "final_damage", -25, "Final Damage ↓"],
    ["status:crit_resistance_reduction", "counter_rate", -30, "Crit Resistance Reduction"],
  ] as const;
  const active = items.map(([identity, stat, points, label]) => {
    const rule: CombatRule = { identity, key: identity, source: points > 0 ? "Ward" : "Sakura", label,
      action: "apply", phase: "hitGear", target: {side: points > 0 ? "ALLY" : "ENEMY"},
      chance: null, shared: false, turns: 2, magnitude: points, modifiers: { [stat]: points },
      removable: true, buff: points > 0, control: false, periodic: false, condition: null };
    return { id: stateKey(rule), source: rule.source, points, through: 2, rule };
  });
  render(<PopoverProvider scope="combat"><StateStrip items={active} name="Ninja" edit={() => {}} /></PopoverProvider>);
  for (const [, , , name] of items) {
    expect(screen.getByRole("img", { name })).toHaveAttribute("src", expect.stringContaining(".png"));
  }
});

it("slides the five visible states one at a time across either end", () => {
  const ids = [
    "aidDown",
    "drDown",
    "attackUp",
    "super",
    "strong",
    "armor",
    "pain",
    "wind",
  ] as const;
  const items = ids.map((id) => ({
    id,
    source: "Test",
    points: 10,
    through: 2,
  }));
  const strip = (entries: Active[]) => (
    <PopoverProvider scope="combat">
      <StateStrip items={entries} name="Kyo" edit={() => {}} />
    </PopoverProvider>
  );
  const { rerender } = render(strip(items));
  const check = (positions: number[], count: string) => {
    expect(
      screen
        .getAllByRole("button", { name: / · Test$/ })
        .map((button) => button.getAttribute("aria-label")),
    ).toEqual(positions.map((i) => states[ids[i]].name + " · Test"));
    expect(screen.getByText(count)).toBeVisible();
  };
  check([0, 1, 2, 3, 4], "8 states");
  fireEvent.click(screen.getByRole("button", { name: "Previous states" }));
  check([7, 0, 1, 2, 3], "8 states");
  const next = screen.getByRole("button", { name: "Next states" });
  fireEvent.click(next);
  fireEvent.click(next);
  check([1, 2, 3, 4, 5], "8 states");
  rerender(strip(items.slice(0, 3)));
  check([0, 1, 2], "3 states");
  expect(screen.queryByRole("button", { name: "Next states" })).toBeNull();
});
