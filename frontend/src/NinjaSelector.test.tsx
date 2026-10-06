import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { NinjaSelector } from "./NinjaSelector";
import { chipTexts, matchReasons } from "./NinjaFilters";
import type {
  NinjaFilterOptions,
  NinjaFilterResult,
  NinjaMatch,
  NinjaQuery,
  Summary,
} from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

// M7: the Advanced Filters of the Ninja selector. Rust decides every match; these tests check what
// is asked (the typed query), when, and how the answer is presented and combined with the simple
// filters. The rules themselves are tested in Rust.

const ninja = (
  id: string,
  name: string,
  role = "SUPPORT",
  combat = "GENJUTSU",
): Summary => ({
  id: `ninja:${id}`,
  name,
  role: role[0] + role.slice(1).toLowerCase(),
  role_code: role,
  combat_type: combat[0] + combat.slice(1).toLowerCase(),
  combat_type_code: combat,
  rating: "SR",
  awakening_stages: ["BASE", "AW1", "AW2"],
  portrait_id: null,
});
const ninjas: Summary[] = [
  ninja("natsu", "Natsu Dragneel"),
  ninja("nezuko", "Kamado Nezuko"),
  ninja("shodai", "Shodai Hokage", "ASSAULTER", "TAIJUTSU"),
  ninja("jigen", "Otsutsuki Jigen", "ASSAULTER", "TAIJUTSU"),
  ...Array.from({ length: 26 }, (_, i) =>
    ninja(
      `filler_${i}`,
      `Filler Ninja ${String(i).padStart(2, "0")}`,
      "VANGUARD",
      "NINJUTSU",
    ),
  ),
];
const kind = {
  id: "ADD_PERCENT_POINTS|ADDITIVE",
  label: "Percentage points",
  unit: "%",
};
const options: NinjaFilterOptions = {
  attributes: [
    { code: "FORCE", label: "Force" },
    { code: "CHAKRA", label: "Chakra" },
    { code: "AGILITY", label: "Agility" },
    { code: "POWER", label: "Power" },
  ],
  targets: [
    {
      id: "SELF",
      side: "SELF",
      nature: null,
      label: "Self",
      stat_ids: ["stat:attack", "stat:control_resistance"],
    },
    {
      id: "ALLY",
      side: "ALLY",
      nature: null,
      label: "All allies",
      stat_ids: ["stat:control_resistance", "stat:defense"],
    },
    {
      id: "ALLY:FIRE",
      side: "ALLY",
      nature: "FIRE",
      label: "Allies · Fire",
      stat_ids: ["stat:defense"],
    },
    {
      id: "ENEMY",
      side: "ENEMY",
      nature: null,
      label: "All enemies",
      stat_ids: ["stat:attack"],
    },
  ],
  stages: [
    { stage: "BASE", label: "No awakening" },
    { stage: "AW1", label: "Awakening 1" },
    { stage: "AW2", label: "Awakening 2" },
  ],
  stats: [
    { stat_id: "stat:attack", label: "Attack", kinds: [kind] },
    {
      stat_id: "stat:control_resistance",
      label: "Control Resistance",
      kinds: [kind],
    },
    { stat_id: "stat:defense", label: "Defense", kinds: [kind] },
  ],
};
const effectMatch = (
  id: string,
  name: string,
  effects: [string, string, string][],
  stages: [string, string][] = [["BASE", "No awakening"]],
): NinjaMatch => ({
  ninja_id: `ninja:${id}`,
  ninja_name: name,
  attributes: [],
  stages: stages.map(([stage, stage_label]) => ({
    stage,
    stage_label,
    unexpressed_effects: 0,
    effects: effects.map(([target_label, stat_label, calculated_text]) => ({
      target_id: "SELF",
      target_label,
      stat_id: "stat:x",
      stat_label,
      kind_id: kind.id,
      kind_label: kind.label,
      comparator: "GTE",
      comparator_symbol: ">=",
      required_text: "1%",
      calculated_text,
      matched: true,
      contributions: [],
    })),
  })),
});
const result = (matches: NinjaMatch[], unevaluable = 0): NinjaFilterResult => ({
  evaluated_ninjas: ninjas.length,
  unevaluable_ninjas: unevaluable,
  matches,
});

let respond: (
  query: NinjaQuery,
) => Promise<NinjaFilterResult> | NinjaFilterResult;
const calls = (name: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === name);
const lastQuery = () =>
  (calls("filter_ninjas").at(-1)?.[1] as { query: NinjaQuery }).query;

beforeEach(() => {
  respond = () => result([]);
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    switch (command) {
      case "list_ninjas":
        return ninjas;
      case "get_ninja_filter_options":
        return options;
      case "filter_ninjas":
        return respond((args as { query: NinjaQuery }).query);
    }
    throw new Error(String(command));
  });
});

type User = ReturnType<typeof userEvent.setup>;
async function open(onSelect = vi.fn()) {
  const user = userEvent.setup();
  render(
    <NinjaSelector
      current={null}
      trigger={{ current: null }}
      onSelect={onSelect}
      onClose={vi.fn()}
    />,
  );
  const drawer = await screen.findByRole("dialog", { name: "Select a Ninja" });
  await within(drawer).findByRole("button", { name: "Select Natsu Dragneel" });
  return { user, drawer, onSelect };
}
async function expand(user: User, drawer: HTMLElement) {
  await user.click(within(drawer).getByText("Advanced filters"));
  await within(drawer).findByRole("button", { name: "Add static effect" });
}
const visible = (drawer: HTMLElement) =>
  within(drawer)
    .queryAllByRole("button", { name: /^Select / })
    .map((b) => b.getAttribute("aria-label")!.replace("Select ", ""));

describe("the collapsible section", () => {
  it("submits categorical immunities as structured criteria and can remove the chip", async () => {
    vi.mocked(invoke).mockImplementation(async (command, args) => {
      if (command === "list_ninjas") return ninjas;
      if (command === "get_ninja_filter_options")
        return {
          ...options,
          immunities: [{ code: "mechanic:charm", label: "Charm" }],
        };
      if (command === "filter_ninjas")
        return respond((args as { query: NinjaQuery }).query);
      throw new Error(String(command));
    });
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(within(drawer).getByRole("checkbox", { name: "Charm" }));
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() =>
      expect(lastQuery().immunities).toEqual(["mechanic:charm"]),
    );
    expect(lastQuery().effects).toEqual([]);
    const chip = within(drawer).getByText("Immune to Charm").closest("li")!;
    await user.click(within(chip).getByRole("button"));
    expect(
      within(drawer).queryByText("Immune to Charm"),
    ).not.toBeInTheDocument();
  });
  it("is collapsed, costs nothing until opened and keeps the simple filters", async () => {
    const { user, drawer } = await open();
    expect(calls("get_ninja_filter_options")).toHaveLength(0);
    expect(within(drawer).getByText("Advanced filters")).toBeInTheDocument();
    expect(within(drawer).getByRole("searchbox")).toBeInTheDocument();
    expect(within(drawer).getByLabelText("Role")).toBeInTheDocument();
    expect(within(drawer).getByLabelText("Combat type")).toBeInTheDocument();
    await expand(user, drawer);
    expect(calls("get_ninja_filter_options")).toHaveLength(1);
    // Nothing is applied yet: every Ninja is still listed and nothing was asked of Rust.
    expect(within(drawer).getByText("30 results")).toBeInTheDocument();
    expect(calls("filter_ninjas")).toHaveLength(0);
    // Closing and reopening the section does not ask again.
    await user.click(within(drawer).getByText("Advanced filters"));
    await user.click(within(drawer).getByText("Advanced filters"));
    expect(calls("get_ninja_filter_options")).toHaveLength(1);
  });

  it("reports options that cannot be read and offers a retry", async () => {
    let fail = true;
    vi.mocked(invoke).mockImplementation(async (command) => {
      if (command === "list_ninjas") return ninjas;
      if (command === "get_ninja_filter_options") {
        if (fail) throw { code: "DATABASE_UNAVAILABLE", message: "down" };
        return options;
      }
      throw new Error(String(command));
    });
    const { user, drawer } = await open();
    await user.click(within(drawer).getByText("Advanced filters"));
    const alert = await within(drawer).findByRole("alert");
    fail = false;
    await user.click(within(alert).getByRole("button", { name: "Retry" }));
    expect(
      await within(drawer).findByRole("button", { name: "Add static effect" }),
    ).toBeInTheDocument();
  });
});

describe("static effects are target-aware", () => {
  it("asks Rust for target + stat + comparator + value and lists the matches", async () => {
    respond = () =>
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [
          ["Self", "Control Resistance", "+55%"],
        ]),
        effectMatch("shodai", "Shodai Hokage", [
          ["Self", "Control Resistance", "+55%"],
        ]),
      ]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    // The target comes first; the stats are those Self really receives.
    await user.selectOptions(within(drawer).getByLabelText("Target 1"), "SELF");
    await user.selectOptions(
      within(drawer).getByLabelText("Stat 1"),
      "stat:control_resistance",
    );
    // Increase / at least is the default: GTE for Rust.
    await user.type(within(drawer).getByLabelText("Value 1"), "50");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    expect(lastQuery()).toEqual({
      stage: null,
      match_mode: "ALL",
      attributes: [],
      effects: [
        {
          target: { side: "SELF", nature: null },
          stat_id: "stat:control_resistance",
          kind: null,
          comparator: "GTE",
          value: 50,
        },
      ],
    });
    await waitFor(() =>
      expect(visible(drawer)).toEqual(["Shodai Hokage", "Otsutsuki Jigen"]),
    );
    expect(within(drawer).getByText("2 results")).toBeInTheDocument();
    // The reason a Ninja is listed is what Rust computed.
    expect(
      within(drawer).getByRole("button", { name: "Select Otsutsuki Jigen" }),
    ).toHaveTextContent("No awakening: Self · Control Resistance +55%");
    // The applied filter is a chip and a count, visible with the section closed.
    const summary = within(drawer).getByRole("region", {
      name: "Applied advanced filters",
    });
    expect(
      within(summary).getByText(
        "Self · Increase Control Resistance by at least 50%",
      ),
    ).toBeInTheDocument();
    expect(
      within(summary).getByText("2 Ninjas match the advanced filters"),
    ).toBeInTheDocument();
  });

  it("offers a Nature-restricted ally target with a Nature in the query", async () => {
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.selectOptions(within(drawer).getByLabelText("Target 1"), "ALLY");
    // The receiver Nature is chosen among the allies' own variants.
    await user.click(
      within(drawer).getByRole("checkbox", { name: "Allies · Fire" }),
    );
    await user.click(
      within(drawer).getByRole("checkbox", { name: "All allies" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "20");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    expect(lastQuery().effects[0].target).toEqual({
      side: "ALLY",
      nature: "FIRE",
    });
    expect(lastQuery().effects[0].stat_id).toBe("stat:defense");
  });

  it("only offers the stats the chosen target receives and never keeps a stale one", async () => {
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    const stats = () =>
      within(within(drawer).getByLabelText("Stat 1"))
        .getAllByRole("option")
        .map((o) => o.textContent);
    expect(stats()).toEqual(["Attack", "Control Resistance"]); // Self
    await user.selectOptions(
      within(drawer).getByLabelText("Stat 1"),
      "stat:control_resistance",
    );
    await user.selectOptions(within(drawer).getByLabelText("Target 1"), "ALLY");
    expect(stats()).toEqual(["Control Resistance", "Defense"]); // kept: allies receive it
    expect(within(drawer).getByLabelText("Stat 1")).toHaveValue(
      "stat:control_resistance",
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Target 1"),
      "ENEMY",
    );
    expect(stats()).toEqual(["Attack"]); // enemies never receive it: the stat changes
    expect(within(drawer).getByLabelText("Stat 1")).toHaveValue("stat:attack");
  });

  it("shows the unit of the contribution type", async () => {
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    const row = within(drawer).getByRole("group", { name: "Static effect 1" });
    expect(within(row).getByText("%")).toBeInTheDocument();
  });
});

describe("own stats", () => {
  it("compares a registered attribute or its growth", async () => {
    respond = () =>
      result([
        {
          ninja_id: "ninja:shodai",
          ninja_name: "Shodai Hokage",
          attributes: [
            {
              attribute: "POWER",
              attribute_label: "Power",
              measure: "VALUE",
              measure_label: "Registered",
              comparator: "GTE",
              comparator_symbol: ">=",
              required_text: "450000",
              recorded_text: "500000",
              matched: true,
            },
          ],
          stages: [],
        },
      ]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add own stat" }),
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Attribute 1"),
      "POWER",
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Measure 1"),
      "VALUE",
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "450000");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    expect(lastQuery()).toEqual({
      stage: null,
      match_mode: "ALL",
      attributes: [
        {
          attribute: "POWER",
          measure: "VALUE",
          comparator: "GTE",
          value: 450000,
        },
      ],
      effects: [],
    });
    await waitFor(() => expect(visible(drawer)).toEqual(["Shodai Hokage"]));
    expect(
      within(drawer).getByRole("button", { name: "Select Shodai Hokage" }),
    ).toHaveTextContent("Power 500000");
    expect(
      within(
        within(drawer).getByRole("region", {
          name: "Applied advanced filters",
        }),
      ).getByText("Power (Registered) >= 450000"),
    ).toBeInTheDocument();
  });
});

describe("combining criteria and filters", () => {
  it("sends every criterion, the awakening and ANY/ALL together", async () => {
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add own stat" }),
    );
    const own = within(drawer).getByRole("group", { name: "Own stat 1" });
    await user.type(within(own).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    const effect = within(drawer).getByRole("group", {
      name: "Static effect 1",
    });
    await user.selectOptions(
      within(effect).getByLabelText("Target 1"),
      "ENEMY",
    );
    // Enemies are reduced by default: "Reduce Attack by at least 15%" is LTE -15.
    expect(within(effect).getByLabelText("Direction 1")).toHaveValue("REDUCE");
    await user.type(within(effect).getByLabelText("Value 1"), "15");
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    const second = within(drawer).getByRole("group", {
      name: "Static effect 2",
    });
    await user.selectOptions(within(second).getByLabelText("Target 2"), "ALLY");
    await user.type(within(second).getByLabelText("Value 2"), "20");
    await user.selectOptions(within(drawer).getByLabelText("Awakening"), "AW2");
    await user.selectOptions(within(drawer).getByLabelText("Match"), "ANY");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    const q = lastQuery();
    expect(q.stage).toBe("AW2");
    expect(q.match_mode).toBe("ANY");
    expect(q.attributes).toHaveLength(1);
    expect(
      q.effects.map((e) => [e.target.side, e.stat_id, e.comparator, e.value]),
    ).toEqual([
      ["ENEMY", "stat:attack", "LTE", -15],
      ["ALLY", "stat:control_resistance", "GTE", 20],
    ]);
  });

  it("ANDs the advanced answer with name, Role and Combat type", async () => {
    respond = () =>
      result([
        effectMatch("nezuko", "Kamado Nezuko", [["Self", "Attack", "+1%"]]),
        effectMatch("natsu", "Natsu Dragneel", [["Self", "Attack", "+1%"]]),
        effectMatch("shodai", "Shodai Hokage", [["Self", "Attack", "+1%"]]),
      ]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(visible(drawer)).toHaveLength(3));
    await user.selectOptions(within(drawer).getByLabelText("Role"), "SUPPORT");
    expect(visible(drawer)).toEqual(["Natsu Dragneel", "Kamado Nezuko"]);
    await user.selectOptions(within(drawer).getByLabelText("Role"), "");
    await user.selectOptions(
      within(drawer).getByLabelText("Combat type"),
      "TAIJUTSU",
    );
    expect(visible(drawer)).toEqual(["Shodai Hokage"]);
    await user.selectOptions(within(drawer).getByLabelText("Combat type"), "");
    await user.type(within(drawer).getByRole("searchbox"), "natsu");
    expect(visible(drawer)).toEqual(["Natsu Dragneel"]);
    // The simple filters never ask Rust again.
    expect(calls("filter_ninjas")).toHaveLength(1);
    // A Ninja the query does not list stays out even when the simple filters allow it.
    await user.clear(within(drawer).getByRole("searchbox"));
    await user.type(within(drawer).getByRole("searchbox"), "filler");
    expect(
      within(drawer).getByText("No Ninja matches your search."),
    ).toBeInTheDocument();
  });

  it("pages the filtered list and returns to page 1 when the query changes", async () => {
    const many = ninjas.slice(4, 22); // eighteen Ninjas
    respond = () =>
      result(
        many.map((n) =>
          effectMatch(n.id.slice(6), n.name, [["Self", "Attack", "+1%"]]),
        ),
      );
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await within(drawer).findByText("18 results");
    expect(within(drawer).getByText("Page 1 of 3")).toBeInTheDocument();
    await user.click(within(drawer).getByRole("button", { name: "Next" }));
    await user.click(within(drawer).getByRole("button", { name: "Next" }));
    expect(within(drawer).getByText("Page 3 of 3")).toBeInTheDocument();
    expect(visible(drawer)).toHaveLength(2);
    respond = () =>
      result(
        many
          .slice(0, 3)
          .map((n) =>
            effectMatch(n.id.slice(6), n.name, [["Self", "Attack", "+1%"]]),
          ),
      );
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await within(drawer).findByText("3 results");
    expect(within(drawer).getByText("Page 1 of 1")).toBeInTheDocument();
  });

  it("selects a Ninja from the filtered list", async () => {
    respond = () =>
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]]),
      ]);
    const { user, drawer, onSelect } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await user.click(
      await within(drawer).findByRole("button", {
        name: "Select Otsutsuki Jigen",
      }),
    );
    expect(onSelect).toHaveBeenCalledWith(
      expect.objectContaining({ id: "ninja:jigen" }),
    );
  });
});

describe("applied state", () => {
  it("removing a chip re-asks Rust with the remaining criteria and the last one clears", async () => {
    respond = () =>
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]]),
      ]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add own stat" }),
    );
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    // Two criteria need two values.
    const [ownValue, effectValue] = within(drawer).getAllByRole("spinbutton");
    await user.type(ownValue, "1");
    await user.type(effectValue, "5");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    const summary = () =>
      within(drawer).getByRole("region", { name: "Applied advanced filters" });
    await user.click(
      within(summary()).getByRole("button", { name: /^Remove filter Force/ }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(2));
    expect(lastQuery().attributes).toEqual([]);
    expect(lastQuery().effects).toHaveLength(1);
    await user.click(
      within(summary()).getByRole("button", { name: /^Remove filter Self/ }),
    );
    await waitFor(() =>
      expect(
        within(drawer).queryByRole("region", {
          name: "Applied advanced filters",
        }),
      ).toBeNull(),
    );
    expect(within(drawer).getByText("30 results")).toBeInTheDocument();
    expect(calls("filter_ninjas")).toHaveLength(2);
  });

  it("Clear filters removes the query and the list returns to every Ninja", async () => {
    respond = () =>
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]]),
      ]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(visible(drawer)).toEqual(["Otsutsuki Jigen"]));
    await user.click(
      within(drawer).getByRole("button", { name: "Clear filters" }),
    );
    expect(within(drawer).getByText("30 results")).toBeInTheDocument();
    expect(
      within(drawer).queryByRole("region", {
        name: "Applied advanced filters",
      }),
    ).toBeNull();
    expect(within(drawer).queryAllByLabelText(/^Target /)).toHaveLength(0);
  });

  it("collapses the editor when applied and Edit filters reopens it with the same draft", async () => {
    respond = () =>
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]]),
      ]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    const section = () =>
      drawer.querySelector("details.ninja-advanced") as HTMLDetailsElement;
    expect(section().open).toBe(true);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "7");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(section().open).toBe(false));
    // The answer is in view, and the applied filters can be edited again.
    await user.click(
      await within(drawer).findByRole("button", { name: "Edit filters" }),
    );
    await waitFor(() => expect(section().open).toBe(true));
    expect(within(drawer).getByLabelText("Value 1")).toHaveValue(7);
    expect(calls("get_ninja_filter_options")).toHaveLength(1);
  });

  it("re-editing starts from the applied query", async () => {
    respond = () => result([]);
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Target 1"),
      "ENEMY",
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "30");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    expect(lastQuery().effects[0]).toMatchObject({
      comparator: "LTE",
      value: -30,
    });
    // The signed comparison is read back as the words it was written in.
    expect(within(drawer).getByLabelText("Target 1")).toHaveValue("ENEMY");
    expect(within(drawer).getByLabelText("Direction 1")).toHaveValue("REDUCE");
    expect(within(drawer).getByLabelText("Amount 1")).toHaveValue("AT_LEAST");
    expect(within(drawer).getByLabelText("Value 1")).toHaveValue(30);
    expect(
      within(drawer).getByText("Advanced filters · 1"),
    ).toBeInTheDocument();
  });
});

describe("validation, pending and failure", () => {
  it("does not apply an empty query or a criterion without a number", async () => {
    const { user, drawer } = await open();
    await expand(user, drawer);
    const apply = () =>
      within(drawer).getByRole("button", { name: "Apply filters" });
    expect(apply()).toBeDisabled();
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    expect(apply()).toBeDisabled();
    expect(
      within(drawer).getByText("Enter a number for every criterion."),
    ).toBeInTheDocument();
    await user.type(within(drawer).getByLabelText("Value 1"), "5");
    expect(apply()).toBeEnabled();
    expect(calls("filter_ninjas")).toHaveLength(0);
  });

  it("waits for Rust and never shows the unfiltered list as if it were the answer", async () => {
    let finish!: (r: NinjaFilterResult) => void;
    respond = () => new Promise((resolve) => (finish = resolve));
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    expect(
      await within(drawer).findByText("Applying advanced filters…"),
    ).toBeInTheDocument();
    expect(visible(drawer)).toEqual([]);
    finish(
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]]),
      ]),
    );
    await waitFor(() => expect(visible(drawer)).toEqual(["Otsutsuki Jigen"]));
  });

  it("drops a late answer to an older query", async () => {
    const pending: ((r: NinjaFilterResult) => void)[] = [];
    respond = () => new Promise((resolve) => pending.push(resolve));
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(pending).toHaveLength(1));
    await user.clear(within(drawer).getByLabelText("Value 1"));
    await user.type(within(drawer).getByLabelText("Value 1"), "2");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(pending).toHaveLength(2));
    pending[1](
      result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+2%"]]),
      ]),
    );
    await waitFor(() => expect(visible(drawer)).toEqual(["Otsutsuki Jigen"]));
    pending[0](
      result([
        effectMatch("natsu", "Natsu Dragneel", [["Self", "Attack", "+1%"]]),
      ]),
    );
    await new Promise((r) => setTimeout(r, 20));
    expect(visible(drawer)).toEqual(["Otsutsuki Jigen"]);
  });

  it("shows a failure with a retry instead of a misleading list", async () => {
    let fail = true;
    respond = () => {
      if (fail) throw { code: "DATABASE_UNAVAILABLE", message: "down" };
      return result([
        effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]]),
      ]);
    };
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    const alert = await within(drawer).findByRole("alert");
    expect(visible(drawer)).toEqual([]);
    fail = false;
    await user.click(within(alert).getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(visible(drawer)).toEqual(["Otsutsuki Jigen"]));
  });

  it("says how many Ninjas could not be searched by effects", async () => {
    respond = () =>
      result(
        [effectMatch("jigen", "Otsutsuki Jigen", [["Self", "Attack", "+1%"]])],
        2,
      );
    const { user, drawer } = await open();
    await expand(user, drawer);
    await user.click(
      within(drawer).getByRole("button", { name: "Add static effect" }),
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "1");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    expect(
      await within(drawer).findByText(
        /2 Ninja\(s\) could not be searched by effects/,
      ),
    ).toBeInTheDocument();
  });
});

describe("presenting a match", () => {
  const applied = (stage: string | null): NinjaQuery => ({
    stage,
    match_mode: "ALL",
    attributes: [],
    effects: [],
  });
  it("groups awakenings that show the same thing into one line", () => {
    const m = effectMatch(
      "shodai",
      "Shodai Hokage",
      [["All enemies", "Attack", "-30%"]],
      [
        ["BASE", "No awakening"],
        ["AW1", "Awakening 1"],
        ["AW2", "Awakening 2"],
      ],
    );
    expect(matchReasons(m, applied(null))).toEqual([
      "No awakening +2: All enemies · Attack -30%",
    ]);
    // A fixed awakening in the query needs no prefix.
    expect(matchReasons(m, applied("AW1"))).toEqual([
      "All enemies · Attack -30%",
    ]);
  });
  it("keeps different awakenings apart", () => {
    const natsu = effectMatch(
      "natsu",
      "Natsu",
      [["All enemies", "Attack", "-30%"]],
      [["AW2", "Awakening 2"]],
    );
    const other = effectMatch(
      "natsu",
      "Natsu",
      [["All enemies", "Attack", "-12%"]],
      [["AW1", "Awakening 1"]],
    );
    natsu.stages.push(other.stages[0]);
    expect(matchReasons(natsu, applied(null))).toEqual([
      "Awakening 2: All enemies · Attack -30%",
      "Awakening 1: All enemies · Attack -12%",
    ]);
  });
  it("words the applied criteria with target, stat, unit and comparator", () => {
    expect(
      chipTexts(options, {
        stage: null,
        match_mode: "ALL",
        attributes: [
          {
            attribute: "FORCE",
            measure: "GROWTH",
            comparator: "GT",
            value: 42,
          },
        ],
        effects: [
          {
            target: { side: "ALLY", nature: "FIRE" },
            stat_id: "stat:defense",
            kind: null,
            comparator: "LTE",
            value: -5,
          },
        ],
      }),
    ).toEqual([
      "Force (Growth) > 42",
      "Allies · Fire · Reduce Defense by at least 5%",
    ]);
  });
});
