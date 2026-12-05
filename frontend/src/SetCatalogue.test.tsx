import {
  fireEvent,
  render as baseRender,
  screen,
  within,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import type { ReactNode } from "react";
import { PopoverProvider } from "./PopoverProvider";
const render = (ui: ReactNode) =>
  baseRender(<PopoverProvider>{ui}</PopoverProvider>);
import { ItemDetailsPopover } from "./ItemDetailsPopover";
import { BonusText } from "./ItemDetailsPopover";
import { PlayerDetail } from "./PlayerDetail";
import type { Bonus, Detail, EffectRow } from "./api";
import { metrics, narrative } from "./set-library/bonuses";

it("sums full-set thresholds with provenance and keeps flat, capped and conditional effects separate", () => {
  const attack = {
    ...row,
    effect: "Attack",
    permanent_stat: { stat_id: "stat:attack", value: 20, percent: true },
  };
  const six = {
    ...attack,
    permanent_stat: { ...attack.permanent_stat, value: 21 },
  };
  const result = metrics([
    { ...bonus, rows: [attack] },
    {
      ...bonus,
      heading: "6-piece bonus",
      rows: [
        six,
        {
          ...six,
          operation: "Add Flat",
          permanent_stat: { ...six.permanent_stat, percent: false },
        },
        { ...six, cap: "Can Exceed Cap" },
        { ...six, trigger: "On Skill", permanent_stat: undefined },
      ],
    },
  ]);
  expect([...result.values()].map((m) => m.value)).toEqual([41, 21, 21]);
  expect([...result.values()][0].parts).toEqual(
    new Map([
      ["2-piece bonus", 20],
      ["6-piece bonus", 21],
    ]),
  );
  expect(
    narrative(
      {
        ...bonus,
        rows: [attack],
        source_text: "Attack +20%. After a skill, gains Strong State.",
      },
      false,
    ),
  ).toBe("After a skill, gains Strong State.");
});
it("renders source-only bonuses without a stray zero or empty evidence disclosure", () => {
  const { container } = render(
    <BonusText
      bonus={{
        heading: "Force pair",
        stage: "",
        piece_ids: [],
        source_text: "Block Rate +25% (can surpass limit)",
        display_text: null,
        editorial_notes: [],
        rows: [],
      }}
    />,
  );
  expect(container.textContent).toBe("Block Rate +25% (can surpass limit)");
  expect(container.querySelector("details")).toBeNull();
});
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => `http://catalogue-asset.localhost/${id}`,
}));
const row: EffectRow = {
  id: "effect:1",
  effect: "Damage Rate",
  permanent_stat: { stat_id: "stat:damage_rate", value: 20, percent: true },
  value: "+20%",
  target: "Self",
  source: "2-piece bonus",
  trigger: "Always",
  operation: "Add Percent Points",
  stacking: "Additive",
  cap: "Not specified",
  chance: "Not specified",
  duration: "While source is active",
  condition: "None",
};
const bonus: Bonus = {
  heading: "2-piece bonus",
  stage: "BASE",
  source_text: "Exact game wording <b>literal</b>.",
  piece_ids: ["piece:1"],
  rows: [row],
};

it("shows validated display and keeps original errors and provenance available", async () => {
  const user = userEvent.setup();
  render(
    <BonusText
      bonus={{
        ...bonus,
        source_text: "Attack +22%",
        display_text: "Attack +21%",
        editorial_notes: [
          {
            field: "Attack",
            source: "BASE screenshot",
            validation: "User confirmed",
            note: "Source has an incorrect value.",
          },
        ],
      }}
    />,
  );
  expect(screen.getByText("Attack +21%")).toBeVisible();
  expect(screen.getByText("Attack +22%")).not.toBeVisible();
  await user.click(screen.getByText("Original source"));
  expect(screen.getByText("Attack +22%")).toBeVisible();
  expect(screen.getByText(/Source has an incorrect value/)).toBeVisible();
});

it("uses normalized text in item popovers without losing source evidence", async () => {
  const user = userEvent.setup();
  render(
    <ItemDetailsPopover
      piece={{
        id: "piece:test",
        name: "Radiance Ring",
        group: "Power",
        stats: [],
      }}
      bonuses={[
        {
          ...bonus,
          display_text: "Final Damage +20%",
          source_text: "Bonus damage after attack +20%",
        },
      ]}
      stage="BASE"
    >
      Inspect
    </ItemDetailsPopover>,
  );
  await user.click(screen.getByRole("button", { name: /Radiance Ring/ }));
  const card = within(screen.getByRole("region", { name: /Radiance Ring/ }));
  expect(card.getByText("Final Damage +20%")).toBeVisible();
  await user.click(card.getByText("Original source"));
  expect(card.getByText("Bonus damage after attack +20%")).toBeVisible();
  await user.keyboard("{Escape}");
  expect(
    screen.queryByRole("region", { name: /Radiance Ring/ }),
  ).not.toBeInTheDocument();
});
const piece = {
  id: "piece:1",
  name: "Kunai",
  group: "Weapon",
  stats: [{ label: "Physical Attack", value: "78500", growth: null }],
};
const detail: Detail = {
  id: "set:1",
  name: "Yin-Yang",
  assets: [],
  sections: [{ label: "Variants", value: "Raw technical value", children: [] }],
  player: {
    facts: [],
    prose: [],
    pieces: [piece],
    bonuses: [bonus],
    effects: [row],
    variants: [
      { stage: "BASE", pieces: [piece], bonuses: [bonus], effects: [row] },
      {
        stage: "R2",
        pieces: [{ ...piece, stats: [{ ...piece.stats[0], value: "86500" }] }],
        bonuses: [
          { ...bonus, stage: "R2", source_text: "R2 original wording" },
        ],
        effects: [{ ...row, value: "+30%" }],
      },
    ],
  },
};
beforeEach(() => {
  vi.mocked(invoke).mockReset();
});
it("switches stats, originals and structured effects together while retaining Technical", async () => {
  const user = userEvent.setup();
  vi.mocked(invoke).mockImplementation(async (cmd) =>
    cmd === "get_equipment_set"
      ? detail
      : cmd === "list_equipment_sets"
        ? [{ id: detail.id, name: detail.name }]
        : [],
  );
  render(<App />);
  await user.click(screen.getByRole("button", { name: /Equipment$/ }));
  await user.click(await screen.findByRole("button", { name: /Yin-Yang/ }));
  await user.click(await screen.findByRole("button", { name: "Piece stats" }));
  expect(within(screen.getByRole("dialog")).getByText("78500")).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Close" }));
  expect(screen.getByRole("heading", { name: "2-piece bonus" })).toBeVisible();
  await user.click(screen.getByRole("button", { name: /Kunai/ }));
  let context = within(screen.getByRole("region", { name: /Kunai/ }));
  expect(context.getByText("BASE")).toBeInTheDocument();
  expect(context.getByText("Physical Attack: 78500")).toBeInTheDocument();
  expect(context.getByText("2-piece bonus")).toBeInTheDocument();
  expect(context.getByText(bonus.source_text!)).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Set Details" }));
  expect(
    screen.queryByRole("region", { name: /Kunai/ }),
  ).not.toBeInTheDocument();
  context = within(screen.getByRole("region", { name: "Set Details" }));
  expect(context.getByText(bonus.source_text!)).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "R1" })).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "R2" }));
  await user.click(screen.getByRole("button", { name: "Piece stats" }));
  expect(
    screen.getByRole("dialog").querySelector("td.set-active-stage"),
  ).toHaveTextContent("86500");
  await user.click(screen.getByRole("button", { name: "Close" }));
  expect(screen.queryByText("78500")).not.toBeInTheDocument();
  expect(
    screen
      .getAllByText("R2 original wording")
      .some((el) => el.className === "set-passage"),
  ).toBe(true);
  expect(
    screen.queryByRole("region", { name: "Set Details" }),
  ).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Set Details" }));
  expect(
    within(screen.getByRole("region", { name: "Set Details" })).getByText(
      "R2 original wording",
    ),
  ).toBeInTheDocument();
  await user.keyboard("{Escape}");
  await user.click(screen.getByRole("tab", { name: "Structured Effects" }));
  expect(screen.getByRole("cell", { name: "+30%" })).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Base" }));
  expect(screen.getByRole("cell", { name: "+20%" })).toBeInTheDocument();
  expect(screen.getByRole("cell", { name: "Self" })).toBeInTheDocument();
  await user.click(screen.getByRole("tab", { name: /Technical/ }));
  await user.click(
    screen.getByText("Technical / Developer Details", { selector: "summary" }),
  );
  expect(screen.getByText("Raw technical value")).toBeInTheDocument();
});

const accessory: Detail = {
  ...detail,
  id: "accessory_set:izanami",
  name: "Izanami",
  player: {
    ...detail.player,
    variants: [
      {
        stage: "BASE",
        pieces: [piece],
        bonuses: [bonus],
        effects: [
          { ...row, id: "a", chance: "40% · per target" },
          { ...row, id: "b", chance: "30% · per activation" },
          { ...row, id: "c", chance: "Not specified" },
        ],
        editorial_notes: [],
      },
      {
        stage: "R1",
        pieces: [{ ...piece, stats: [{ ...piece.stats[0], value: "69500" }] }],
        bonuses: [{ ...bonus, stage: "R1" }],
        effects: [row],
        editorial_notes: [
          {
            field: "piece_stats",
            source: "R1 Discord screenshot vs in-game verification",
            validation: "User verified in game, 2026-09-29",
            note: "The screenshot keeps the BASE piece stats by mistake.",
          },
        ],
      },
    ],
  },
};
it("shows stage-level editorial corrections only for the variant that has them", async () => {
  const user = userEvent.setup();
  vi.mocked(invoke).mockImplementation(async (cmd) =>
    cmd === "get_accessory_set"
      ? accessory
      : cmd === "list_accessory_sets"
        ? [{ id: accessory.id, name: accessory.name }]
        : [],
  );
  render(<App />);
  await user.click(screen.getByRole("button", { name: /Accessories$/ }));
  await user.click(await screen.findByRole("button", { name: /Izanami/ }));
  await user.click(await screen.findByRole("button", { name: "Piece stats" }));
  expect(within(screen.getByRole("dialog")).getByText("78500")).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Close" }));
  expect(screen.queryByText("Editorial notes")).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "R1" }));
  const notes = within(screen.getByRole("region", { name: "Editorial notes" }));
  await user.click(notes.getByText("Editorial notes"));
  expect(
    notes.getByText(/keeps the BASE piece stats by mistake/),
  ).toBeVisible();
  expect(notes.getByText(/User verified in game/)).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Piece stats" }));
  expect(
    screen.getByRole("dialog").querySelector("td.set-active-stage"),
  ).toHaveTextContent("69500");
  await user.click(screen.getByRole("button", { name: "Close" }));
  await user.click(screen.getByRole("button", { name: "Base" }));
  expect(screen.queryByText("Editorial notes")).not.toBeInTheDocument();
});
it("structured effects keep per-target and per-activation chance distinct", async () => {
  const user = userEvent.setup();
  vi.mocked(invoke).mockImplementation(async (cmd) =>
    cmd === "get_accessory_set"
      ? accessory
      : cmd === "list_accessory_sets"
        ? [{ id: accessory.id, name: accessory.name }]
        : [],
  );
  render(<App />);
  await user.click(screen.getByRole("button", { name: /Accessories$/ }));
  await user.click(await screen.findByRole("button", { name: /Izanami/ }));
  await user.click(
    await screen.findByRole("tab", { name: "Structured Effects" }),
  );
  await user.click(screen.getByText("Columns"));
  await user.click(screen.getByRole("checkbox", { name: "Chance" }));
  expect(screen.getByRole("cell", { name: "40% · per target" })).toBeVisible();
  expect(
    screen.getByRole("cell", { name: "30% · per activation" }),
  ).toBeVisible();
  expect(screen.getByRole("cell", { name: "Not specified" })).toBeVisible();
  expect(screen.queryByRole("cell", { name: "40%" })).not.toBeInTheDocument();
});
function Items({ second = true }: { second?: boolean }) {
  return (
    <>
      <ItemDetailsPopover piece={piece} bonuses={[bonus]}>
        <span>First item</span>
      </ItemDetailsPopover>
      {second && (
        <ItemDetailsPopover
          piece={{ ...piece, id: "piece:2", name: "Scroll" }}
          bonuses={[bonus]}
        >
          <span>Second item</span>
        </ItemDetailsPopover>
      )}
    </>
  );
}
it("Equipment restores all original bonuses for each piece while showing only one temporary or pinned popover", async () => {
  const user = userEvent.setup();
  const bonuses = [2, 4, 6].map((count) => ({
    ...bonus,
    stage: "R2",
    heading: `${count}-piece bonus`,
    source_text: `Complete original ${count}-piece text. <b>Literal</b>.`,
  }));
  const pieces = ["Kunai", "Shuriken"].map((name) => ({
    ...piece,
    id: `piece:${name}`,
    name,
    stats: [{ ...piece.stats[0], value: "86500" }],
  }));
  const view = render(
    <PlayerDetail
      equipment
      stage="R2"
      detail={{ ...detail, player: { ...detail.player, pieces, bonuses } }}
    />,
  );
  const kunai = screen.getByRole("button", { name: /Kunai/ });
  const shuriken = screen.getByRole("button", { name: /Shuriken/ });
  const check = (name: string) => {
    expect(screen.getAllByRole("region")).toHaveLength(1);
    const panel = screen.getByRole("region", { name: new RegExp(name) });
    const popup = within(panel);
    expect(popup.getByText("R2")).toBeInTheDocument();
    expect(popup.getByText("Physical Attack: 86500")).toBeInTheDocument();
    for (const b of bonuses) {
      expect(popup.getByText(b.heading)).toBeInTheDocument();
      expect(popup.getByText(b.source_text!)).toBeInTheDocument();
    }
    expect(panel.querySelector("b")).toBeNull();
  };
  await user.hover(kunai);
  check("Kunai");
  await user.unhover(kunai);
  await user.hover(shuriken);
  check("Shuriken");
  await user.click(shuriken);
  await user.hover(kunai);
  check("Shuriken");
  await user.click(kunai);
  check("Kunai");
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
  await user.click(shuriken);
  check("Shuriken");
  await user.click(document.body);
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
  // The permanent Overview retains the same original text after the popup closes.
  for (const b of bonuses)
    expect(screen.getByText(b.source_text!)).toBeInTheDocument();
  view.unmount();
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
});
it("rapid hover replaces the temporary card and stale leave timers cannot close its replacement", async () => {
  const user = userEvent.setup();
  render(<Items />);
  const first = screen.getByRole("button", { name: /Kunai/ });
  const second = screen.getByRole("button", { name: /Scroll/ });
  await user.hover(first);
  await user.unhover(first);
  await user.hover(second);
  expect(screen.getAllByRole("region")).toHaveLength(1);
  expect(screen.getByRole("region", { name: /Scroll/ })).toBeInTheDocument();
  await new Promise((resolve) => setTimeout(resolve, 200));
  expect(screen.getByRole("region", { name: /Scroll/ })).toBeInTheDocument();
  await user.unhover(second);
  await waitFor(() =>
    expect(screen.queryByRole("region")).not.toBeInTheDocument(),
  );
});
it("pinning takes priority over hover, never duplicates the same item and replaces the previous pinned card", async () => {
  const user = userEvent.setup();
  render(<Items />);
  const first = screen.getByRole("button", { name: /Kunai/ });
  const second = screen.getByRole("button", { name: /Scroll/ });
  await user.click(first);
  await user.hover(second);
  expect(screen.getAllByRole("region")).toHaveLength(1);
  expect(screen.getByRole("region", { name: /Kunai/ })).toBeInTheDocument();
  await user.hover(first);
  expect(screen.getAllByRole("region")).toHaveLength(1);
  await user.click(second);
  expect(
    screen.queryByRole("region", { name: /Kunai/ }),
  ).not.toBeInTheDocument();
  expect(screen.getByRole("region", { name: /Scroll/ })).toBeInTheDocument();
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
  await user.click(first);
  await user.click(document.body);
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
});
it("unmounting a pinned trigger releases ownership and removes its portal", async () => {
  const user = userEvent.setup();
  const view = render(<Items />);
  await user.click(screen.getByRole("button", { name: /Scroll/ }));
  view.rerender(
    <PopoverProvider>
      <Items second={false} />
    </PopoverProvider>,
  );
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
  await user.hover(screen.getByRole("button", { name: /Kunai/ }));
  expect(screen.getAllByRole("region")).toHaveLength(1);
  view.unmount();
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
});
it("opens item context with hover, keyboard focus and click; closes with Escape and outside click", async () => {
  const user = userEvent.setup();
  render(
    <ItemDetailsPopover piece={piece} bonuses={[bonus]}>
      <span>Kunai</span>
    </ItemDetailsPopover>,
  );
  const button = screen.getByRole("button", { name: /Kunai/ });
  await user.hover(button);
  expect(screen.getByRole("region")).toHaveTextContent(bonus.source_text!);
  expect(screen.getByRole("region").querySelector("b")).toBeNull();
  await user.unhover(button);
  await waitFor(() =>
    expect(screen.queryByRole("region")).not.toBeInTheDocument(),
  );
  await user.tab();
  expect(button).toHaveFocus();
  expect(screen.getByRole("region")).toBeInTheDocument();
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
  fireEvent.mouseEnter(button);
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
  await user.click(button);
  await user.unhover(button);
  expect(screen.getByRole("region")).toBeInTheDocument();
  await user.click(document.body);
  expect(screen.queryByRole("region")).not.toBeInTheDocument();
});
it("accessory context shows only its explicit pair and full set; missing originals and images stay placeholders", async () => {
  const user = userEvent.setup();
  const accessory = { ...piece, name: "Senju Pendant", group: "Chakra" };
  const pair = {
    ...bonus,
    heading: "Chakra pair · Pendant / Amulet",
    stage: "",
    source_text: null,
  };
  render(
    <PlayerDetail
      detail={{
        ...detail,
        player: {
          ...detail.player,
          variants: [],
          pieces: [accessory],
          bonuses: [
            pair,
            { ...bonus, heading: "8-piece full-set bonus" },
            { ...bonus, heading: "Force pair", piece_ids: ["other"] },
          ],
        },
      }}
    />,
  );
  expect(
    screen.getByRole("img", { name: /Senju Pendant/ }),
  ).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: /Senju Pendant/ }));
  const popup = within(screen.getByRole("region"));
  expect(popup.getByText(pair.heading)).toBeInTheDocument();
  expect(popup.getByText("8-piece full-set bonus")).toBeInTheDocument();
  expect(popup.queryByText("Force pair")).not.toBeInTheDocument();
  expect(
    popup.getByText("Original bonus text not available."),
  ).toBeInTheDocument();
});
