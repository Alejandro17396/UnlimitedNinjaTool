import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import type { SemanticStat, SortKey, SortOptions } from "./api";
import {
  SortOrder,
  blankSort,
  describeSort,
  draftFromKeys,
  reconcileSort,
  sameSort,
  sortTargets,
  toSortKeys,
  type DraftSort,
} from "./SortOrder";

const PERCENT = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT = "ADD_FLAT|ADDITIVE";
const stats: SemanticStat[] = [
  {
    stat_id: "stat:cc_resistance",
    label: "CC Resistance",
    kinds: [{ id: PERCENT, label: "Percentage points", unit: "%" }],
  },
  {
    stat_id: "stat:physical_defense",
    label: "Physical Defense",
    kinds: [
      { id: FLAT, label: "Flat", unit: "" },
      { id: PERCENT, label: "Percentage points", unit: "%" },
    ],
  },
  {
    stat_id: "stat:strategy_defense",
    label: "Strategy Defense",
    kinds: [
      { id: FLAT, label: "Flat", unit: "" },
      { id: PERCENT, label: "Percentage points", unit: "%" },
    ],
  },
];
const options: SortOptions = {
  max_keys: 2,
  groups: [
    {
      group_id: "group:defense",
      label: "Defense",
      stat_ids: ["stat:physical_defense", "stat:strategy_defense"],
      kinds: [
        { id: FLAT, label: "Flat", unit: "" },
        { id: PERCENT, label: "Percentage points", unit: "%" },
      ],
    },
  ],
};
const targets = sortTargets(stats, options.groups);

it("offers the stats and, for the Defense group, its Highest and Lowest as separate values", () => {
  expect(targets.map((t) => t.label)).toEqual([
    "CC Resistance",
    "Physical Defense",
    "Strategy Defense",
    "Defense Highest",
    "Defense Lowest",
  ]);
  // Defense is never a stat of its own.
  expect(targets.some((t) => t.id === "S:group:defense")).toBe(false);
});

it("turns rows into the keys Rust receives and back, naming the type an aggregate always needs", () => {
  const rows: DraftSort[] = [
    { key: 1, target: "L:group:defense", kind: PERCENT, direction: "DESC" },
    { key: 2, target: "S:stat:cc_resistance", kind: null, direction: "ASC" },
    {
      key: 3,
      target: "S:stat:physical_defense",
      kind: FLAT,
      direction: "DESC",
    },
  ];
  const keys = toSortKeys(rows);
  expect(keys).toEqual([
    {
      target: {
        type: "AGGREGATE",
        group_id: "group:defense",
        function: "LOWEST",
        kind: PERCENT,
      },
      direction: "DESC",
    },
    {
      target: { type: "STAT", stat_id: "stat:cc_resistance", kind: null },
      direction: "ASC",
    },
    {
      target: { type: "STAT", stat_id: "stat:physical_defense", kind: FLAT },
      direction: "DESC",
    },
  ]);
  expect(toSortKeys(draftFromKeys(keys))).toEqual(keys);
  expect(sameSort(keys, [...keys])).toBe(true);
  expect(sameSort(keys, keys.slice(1))).toBe(false);
  // A new row starts on a type Rust accepts: the stat's single type is implied, an aggregate names it.
  expect(blankSort(targets).kind).toBeNull();
  expect(blankSort([targets[3]]).kind).toBe(FLAT);
  expect(describeSort(keys, targets)).toBe(
    "Defense Lowest (Percentage points) ↓, CC Resistance ↑, Physical Defense (Flat) ↓",
  );
});

it("drops rows that name a value no longer on offer and repairs a type that no longer exists", () => {
  const rows: DraftSort[] = [
    { key: 1, target: "S:stat:gone", kind: null, direction: "DESC" },
    {
      key: 2,
      target: "S:stat:physical_defense",
      kind: "ADD_OLD",
      direction: "ASC",
    },
    { key: 3, target: "S:stat:cc_resistance", kind: null, direction: "DESC" },
  ];
  const kept = reconcileSort(rows, targets);
  expect(kept.map((r) => r.target)).toEqual([
    "S:stat:physical_defense",
    "S:stat:cc_resistance",
  ]);
  expect(kept[0].kind).toBe(FLAT);
  expect(kept[1].kind).toBeNull();
});

function Harness({
  applied = [],
  hasResults = true,
  onApply = () => {},
  onReset = () => {},
}: {
  applied?: SortKey[];
  hasResults?: boolean;
  onApply?: () => void;
  onReset?: () => void;
}) {
  const [rows, setRows] = useState<DraftSort[]>([]);
  return (
    <SortOrder
      stats={stats}
      options={options}
      rows={rows}
      onChange={setRows}
      applied={applied}
      hasResults={hasResults}
      busy={false}
      onApply={onApply}
      onReset={onReset}
    />
  );
}
async function open(user: ReturnType<typeof userEvent.setup>) {
  await user.click(screen.getByRole("button", { name: /Order results/ }));
  return within(screen.getByRole("region", { name: "Order results" }));
}

it("composes rows, limits them to the options, and applies or resets only on request", async () => {
  const user = userEvent.setup();
  const onApply = vi.fn();
  const onReset = vi.fn();
  render(<Harness onApply={onApply} onReset={onReset} />);
  const panel = await open(user);
  // Default order, nothing to apply or reset.
  expect(screen.getByText(/Default order$/)).toBeInTheDocument();
  expect(panel.getByRole("button", { name: "Apply order" })).toBeDisabled();
  expect(
    panel.getByRole("button", { name: "Reset to default" }),
  ).toBeDisabled();
  await user.click(panel.getByRole("button", { name: "Add sort" }));
  await user.click(panel.getByRole("button", { name: "Add sort" }));
  expect(panel.getByRole("button", { name: "Add sort" })).toBeDisabled();
  // Changing a selector never applies anything.
  await user.selectOptions(
    panel.getByLabelText("Value to order by 2"),
    "L:group:defense",
  );
  await user.selectOptions(panel.getByLabelText("Direction 2"), "ASC");
  expect(onApply).not.toHaveBeenCalled();
  expect(panel.getByTestId("sort-status")).toHaveTextContent("not applied yet");
  // An aggregate offers the types its members share.
  expect(panel.getByLabelText("Contribution type 2")).toBeInTheDocument();
  await user.click(panel.getByRole("button", { name: "Apply order" }));
  expect(onApply).toHaveBeenCalledTimes(1);
  await user.click(panel.getByRole("button", { name: "Reset to default" }));
  expect(onReset).toHaveBeenCalledTimes(1);
  // Rows move and disappear.
  await user.click(panel.getByRole("button", { name: "Move sort key 2 up" }));
  expect(
    (panel.getByLabelText("Value to order by 1") as HTMLSelectElement).value,
  ).toBe("L:group:defense");
  await user.click(panel.getByRole("button", { name: "Remove sort key 1" }));
  expect(panel.queryByLabelText("Value to order by 2")).toBeNull();
});

it("says what is applied, and that an order only re-orders the same results", async () => {
  const user = userEvent.setup();
  const applied: SortKey[] = [
    {
      target: { type: "STAT", stat_id: "stat:cc_resistance", kind: null },
      direction: "DESC",
    },
  ];
  render(<Harness applied={applied} />);
  const panel = await open(user);
  expect(panel.getByTestId("sort-profiles-note")).toHaveTextContent(
    "The combinations and loadouts found are the same",
  );
  // The draft is empty while a different order is applied: the difference is announced.
  expect(panel.getByTestId("sort-status")).toHaveTextContent("not applied yet");
  expect(screen.getByText(/CC Resistance ↓/)).toBeInTheDocument();
});

it("waits for results before it can re-rank them", async () => {
  const user = userEvent.setup();
  render(<Harness hasResults={false} />);
  const panel = await open(user);
  await user.click(panel.getByRole("button", { name: "Add sort" }));
  expect(panel.getByRole("button", { name: "Apply order" })).toBeDisabled();
  expect(panel.getByTestId("sort-status")).toHaveTextContent("No results yet");
});
