import {
  fireEvent,
  render,
  screen,
  within,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { EmbeddedStatusHelp, StatusText } from "./StatusHelp";
import { DetailsPopover, BonusText } from "./ItemDetailsPopover";
import { PopoverProvider } from "./PopoverProvider";
import { EffectTable } from "./PlayerDetail";
import type { Bonus, EffectRow } from "./api";
import passiveExclusions from "./status-help/passive-stat-exclusions.json";

const bonus: Bonus = {
  heading: "Force pair",
  stage: "BASE",
  piece_ids: [],
  rows: [],
  display_text:
    "After a skill, allies enter CC-free State and Strong State (15%).",
  source_text:
    "After a skill, allies enter CC-free State and Strong State (15%).",
  editorial_notes: [],
};

it.each(["accessory_set:izanami", "accessory_set:guren"])(
  "leaves passive CC Resistance plain in %s bonuses and effect rows",
  async (entityId) => {
    const user = userEvent.setup();
    const source = passiveExclusions.records.find(
      (r) => r.entityId === entityId,
    )!;
    const text = source.texts[0];
    const { container } = render(
      <EmbeddedStatusHelp>
        <BonusText
          bonus={{ ...bonus, display_text: text, source_text: null }}
        />
      </EmbeddedStatusHelp>,
    );
    expect(container.querySelector(".original-text")?.textContent).toBe(text);
    expect(screen.queryByRole("button", { name: "CC Resistance" })).toBeNull();
    const applied = screen.getByRole("button", {
      name: entityId.endsWith("izanami") ? "Bond State" : "CC-free State",
    });
    await user.hover(applied);
    expect(
      screen.getByRole("region", { name: "Status help" }),
    ).not.toHaveTextContent("Point to an underlined status");
    const action = source.actions[0];
    const row: EffectRow = {
      id: `Bonus/${action.effectId}:${action.index}`,
      effect: "CC Resistance",
      value: "+30%",
      target: "Self",
      trigger: "Always",
      source: "Bonus",
      operation: "Add percentage points",
      stacking: "Additive",
      cap: "—",
      chance: "—",
      duration: "While source active",
      condition: "None",
    };
    render(<EffectTable rows={[row]} />);
    expect(
      screen.getByRole("cell", { name: "CC Resistance" }),
    ).toHaveTextContent("CC Resistance");
    expect(screen.getByRole("cell", { name: "+30%" })).toBeVisible();
    expect(screen.queryByRole("button", { name: "CC Resistance" })).toBeNull();
  },
);

it("underlines only the CC Resistance state of Guard, never its passive CC Resistance stat", async () => {
  const user = userEvent.setup();
  const text =
    "CC Resistance +30%\nAfter being attacked, increase all allies CC Resistance +25% for 2 rounds";
  render(
    <EmbeddedStatusHelp>
      <BonusText bonus={{ ...bonus, display_text: text, source_text: null }} />
    </EmbeddedStatusHelp>,
  );
  const buttons = screen.getAllByRole("button", { name: "CC Resistance" });
  expect(buttons).toHaveLength(1);
  await user.hover(buttons[0]);
  expect(screen.getByRole("region", { name: "Status help" })).toHaveTextContent(
    "Increases CC Resistance by 25 percentage points",
  );
});

it("keeps literal text and markup characters while adding accessible help", async () => {
  const user = userEvent.setup();
  const text = "<b>literal</b>\nStrong State (15%) — untouched.";
  const { container } = render(
    <p>
      <StatusText text={text} />
    </p>,
  );
  expect(container.querySelector("p")?.textContent).toBe(text);
  expect(container.querySelector("b")).toBeNull();
  const trigger = screen.getByRole("button", { name: "Strong State" });
  await user.hover(trigger);
  const tooltip = screen.getByRole("tooltip");
  expect(tooltip).toHaveTextContent("by 15%");
  expect(trigger).toHaveAttribute("aria-describedby", tooltip.id);
  expect(tooltip.querySelector("img")).toHaveAttribute("src");
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("tooltip")).toBeNull();
});

it("supports keyboard focus, click persistence and outside dismissal", async () => {
  const user = userEvent.setup();
  render(
    <>
      <StatusText text="Wind Release" />
      <button>Outside</button>
    </>,
  );
  await user.tab();
  expect(screen.getByRole("tooltip")).toHaveTextContent(
    "If no strength is specified: 10%",
  );
  await user.click(screen.getByRole("button", { name: "Wind Release" }));
  await user.unhover(screen.getByRole("button", { name: "Wind Release" }));
  expect(screen.getByRole("tooltip")).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Outside" }));
  expect(screen.queryByRole("tooltip")).toBeNull();
});

it("opens floating status help at the layer of the custom dialog that owns the trigger", async () => {
  const user = userEvent.setup();
  render(
    <div role="dialog" className="modal" style={{ zIndex: 340 }}>
      <StatusText text="Freeze" />
    </div>,
  );
  await user.hover(screen.getByRole("button", { name: "Freeze" }));
  const tooltip = screen.getByRole("tooltip");
  expect(tooltip.parentElement).toBe(document.body);
  expect(tooltip).toHaveStyle({ zIndex: "340" });
});

it("omits absent and failed icons without losing the explanation", async () => {
  const user = userEvent.setup();
  render(<StatusText text="Void; Strong State" />);
  await user.hover(screen.getByRole("button", { name: "Void" }));
  expect(screen.getByRole("tooltip")).toHaveTextContent(
    "incoming skill damage",
  );
  expect(screen.getByRole("tooltip").querySelector("img")).toBeNull();
  await user.hover(screen.getByRole("button", { name: "Strong State" }));
  fireEvent.error(screen.getByRole("tooltip").querySelector("img")!);
  expect(screen.getByRole("tooltip").querySelector("img")).toBeNull();
  expect(screen.getByRole("tooltip")).toHaveTextContent(
    "Final Damage Reduction",
  );
});

it("loads the acquired JPEG icon for Acceleration", async () => {
  const user = userEvent.setup();
  render(<StatusText text="Acceleration" />);
  await user.hover(screen.getByRole("button", { name: "Acceleration" }));
  expect(screen.getByRole("tooltip").querySelector("img")).toHaveAttribute(
    "src",
    expect.stringContaining("acceleration-documented-1314184201347792946.jpg"),
  );
});

it("embeds help inside a temporary parent hover and preserves its source controls", async () => {
  const user = userEvent.setup();
  render(
    <PopoverProvider>
      <DetailsPopover
        label="Guren details"
        content={<BonusText bonus={bonus} />}
      >
        Guren item
      </DetailsPopover>
    </PopoverProvider>,
  );
  await user.hover(screen.getByRole("button", { name: "Guren details" }));
  const card = screen.getByRole("region", { name: "Guren details" });
  await user.hover(card);
  const cc = within(card).getAllByRole("button", {
    name: "CC-free State",
    hidden: true,
  })[0];
  await user.hover(cc);
  const help = within(card).getByRole("region", { name: "Status help" });
  expect(help).toHaveTextContent("immunity to all crowd-control effects");
  expect(screen.queryByRole("tooltip")).toBeNull();
  await user.hover(
    within(card).getAllByRole("button", {
      name: "Strong State",
      hidden: true,
    })[0],
  );
  expect(help).toHaveTextContent("by 15%");
  await user.hover(help);
  await new Promise((resolve) => setTimeout(resolve, 180));
  expect(card).toBeVisible();
  await user.click(within(card).getByText("Original source"));
  expect(
    within(card).getAllByRole("button", { name: "CC-free State" }),
  ).toHaveLength(2);
  await user.click(
    within(card).getAllByRole("button", { name: "CC-free State" })[1],
  );
  expect(help).toHaveTextContent("immunity to all crowd-control effects");
  expect(screen.getByRole("button", { name: "Guren details" })).toHaveAttribute(
    "aria-expanded",
    "true",
  );
});

it("keeps a pinned parent when Escape dismisses its embedded explanation", async () => {
  const user = userEvent.setup();
  render(
    <PopoverProvider>
      <DetailsPopover
        label="Item details"
        content={<StatusText text="Soul Imprisonment" />}
      >
        Item
      </DetailsPopover>
    </PopoverProvider>,
  );
  await user.click(screen.getByRole("button", { name: "Item details" }));
  await user.click(screen.getByRole("button", { name: "Soul Imprisonment" }));
  expect(screen.getByRole("region", { name: "Status help" })).toHaveTextContent(
    "blocks all ordinary Fury",
  );
  await user.keyboard("{Escape}");
  expect(screen.getByRole("region", { name: "Item details" })).toBeVisible();
  expect(screen.getByRole("region", { name: "Status help" })).toHaveTextContent(
    "Point to an underlined status",
  );
});

it("adds no help footer to cards without status references", async () => {
  const user = userEvent.setup();
  render(
    <PopoverProvider>
      <DetailsPopover
        label="Plain item"
        content={<StatusText text="Attack +20%" />}
      >
        Item
      </DetailsPopover>
    </PopoverProvider>,
  );
  await user.hover(screen.getByRole("button", { name: "Plain item" }));
  expect(screen.queryByRole("region", { name: "Status help" })).toBeNull();
});

it("retains typed Structured Effect identity and sorting values", async () => {
  const user = userEvent.setup();
  const row: EffectRow = {
    id: "one",
    effect: "Untreatment",
    value: "Magnitude: 70",
    target: "Enemies",
    trigger: "On Skill",
    source: "Sasuke",
    operation: "Apply Status",
    stacking: "—",
    cap: "—",
    chance: "—",
    duration: "2 rounds",
    condition: "None",
    status_help: {
      status_id: "status:heal_forbid",
      magnitude: 70,
      removal_policy: "UNCLEANSABLE",
    },
  };
  render(<EffectTable rows={[row]} />);
  await user.hover(screen.getByRole("button", { name: "Untreatment" }));
  expect(screen.getByRole("tooltip")).toHaveTextContent(
    "Reduces received healing by 70%",
  );
  await user.click(screen.getByRole("button", { name: "Stat / Effect" }));
  await waitFor(() =>
    expect(
      screen.getByRole("columnheader", { name: /Stat \/ Effect/ }),
    ).toHaveAttribute("aria-sort", "ascending"),
  );
  expect(screen.getByRole("cell", { name: "Untreatment" })).toHaveTextContent(
    "Untreatment",
  );
});

it("keeps one ordinary tooltip across separate paragraphs", async () => {
  const user = userEvent.setup();
  render(
    <>
      <p>
        <StatusText text="Strong State" />
      </p>
      <p>
        <StatusText text="Wind Release" />
      </p>
    </>,
  );
  await user.click(screen.getByRole("button", { name: "Strong State" }));
  await user.hover(screen.getByRole("button", { name: "Wind Release" }));
  expect(screen.getAllByRole("tooltip")).toHaveLength(1);
  expect(screen.getByRole("tooltip")).toHaveTextContent("Weakens enemy Attack");
});

it("clears an embedded explanation when the source stage changes", async () => {
  const user = userEvent.setup();
  const card = (text: string) => (
    <EmbeddedStatusHelp>
      <StatusText text={text} />
    </EmbeddedStatusHelp>
  );
  const { rerender } = render(card("Strong State (10%)"));
  await user.hover(screen.getByRole("button", { name: "Strong State" }));
  expect(screen.getByRole("region", { name: "Status help" })).toHaveTextContent(
    "by 10%",
  );
  rerender(card("Strong State (15%)"));
  expect(screen.getByRole("region", { name: "Status help" })).toHaveTextContent(
    "Point to an underlined status",
  );
  await user.click(screen.getByRole("button", { name: "Strong State" }));
  expect(screen.getByRole("region", { name: "Status help" })).toHaveTextContent(
    "by 15%",
  );
});
