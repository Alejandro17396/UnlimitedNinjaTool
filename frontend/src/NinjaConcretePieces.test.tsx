import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { NinjaConcretePieces } from "./NinjaConcretePieces";
import { PopoverProvider } from "./PopoverProvider";
import { concretePresentation } from "./ninjaConcreteFixtures";
import type { NinjaBuildDraft } from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => `assets/${id}`,
}));
const build: NinjaBuildDraft = {
  profile: { character_id: "n1", awakening_stage: "AW1", nature: "WATER" },
  equipment: Object.fromEntries(
    ["weapon", "armor", "headband", "cloak", "boots", "belt"].map((slot, i) => [
      slot,
      {
        set_id: "e",
        piece_id: `technical:e:${slot}`,
        stage: ["BASE", "R1", "R2"][i % 3],
      },
    ]),
  ) as NinjaBuildDraft["equipment"],
  accessories: Object.fromEntries(
    [
      "headband",
      "necklace",
      "pendant",
      "amulet",
      "bangle",
      "bracelet",
      "gloves",
      "ring",
    ].map((slot, i) => [
      slot,
      {
        set_id: "a",
        piece_id: `technical:a:${slot}`,
        stage: ["BASE", "R1", "R2"][i % 3],
      },
    ]),
  ) as NinjaBuildDraft["accessories"],
};
function setup() {
  return render(
    <PopoverProvider scope="page-one">
      <NinjaConcretePieces
        number="1"
        presentation={concretePresentation(build, "12", "POWER")}
      />
    </PopoverProvider>,
  );
}
it("renders all six Equipment and eight Accessory assets, names and exact BASE/R1/R2 stages without technical IDs", () => {
  setup();
  expect(screen.getAllByRole("img")).toHaveLength(14);
  for (const [regionName, loadout] of [
    ["Concrete Equipment", build.equipment],
    ["Concrete Accessories", build.accessories],
  ] as const) {
    const region = screen.getByRole("region", { name: regionName });
    expect(within(region).getAllByRole("img")).toHaveLength(
      regionName.endsWith("Equipment") ? 6 : 8,
    );
    for (const [slot, selection] of Object.entries(loadout)) {
      const label = slot[0].toUpperCase() + slot.slice(1);
      const tile = within(region)
        .getByRole("button", { name: new RegExp(` · ${label} ·`) })
        .closest("li")!;
      expect(within(tile).getByRole("img")).toHaveAttribute(
        "src",
        `assets/asset:${selection!.set_id}:${selection!.piece_id}`,
      );
      expect(
        within(tile).getByText(selection!.stage, { selector: ".tag" }),
      ).toBeVisible();
      expect(tile).toHaveTextContent(label);
      expect(tile.textContent).not.toContain(selection!.piece_id);
    }
  }
  for (const family of ["FORCE", "CHAKRA", "AGILITY", "POWER"]) {
    const group = screen.getByRole("group", { name: `${family} pair` });
    expect(within(group).getAllByRole("img")).toHaveLength(2);
    expect(group.classList.contains("active")).toBe(family !== "POWER");
  }
});
it("uses the shared mechanical Equipment and Accessory hover with active and inactive bonuses", async () => {
  setup();
  const user = userEvent.setup();
  await user.hover(screen.getByRole("button", { name: /Equipment · Armor ·/ }));
  const equipment = screen.getByRole("region", { name: /Equipment · Armor ·/ });
  expect(equipment).toHaveTextContent("R1");
  expect(equipment).toHaveTextContent("Static contribution +12");
  await user.hover(
    screen.getByRole("button", { name: /Accessories · Headband ·/ }),
  );
  expect(
    screen.queryByRole("region", { name: /Equipment · Armor ·/ }),
  ).not.toBeInTheDocument();
  expect(
    screen.getByRole("region", { name: /Accessories · Headband ·/ }),
  ).toHaveTextContent("Active bonus");
  await user.hover(
    screen.getByRole("button", { name: /Accessories · Gloves ·/ }),
  );
  const accessory = screen.getByRole("region", {
    name: /Accessories · Gloves ·/,
  });
  expect(accessory).toHaveTextContent(/incomplete/i);
  expect(accessory).toHaveTextContent("Different sets");
  expect(accessory).not.toHaveTextContent("Active bonus");
});
it("keeps previews distinct even when builds share piece IDs and stages, and closes old-page previews", async () => {
  const user = userEvent.setup();
  const view = render(
    <PopoverProvider scope="page-one">
      <NinjaConcretePieces
        number="1"
        presentation={concretePresentation(build, "12")}
      />
      <NinjaConcretePieces
        number="2"
        presentation={concretePresentation(build, "99", "FORCE")}
      />
    </PopoverProvider>,
  );
  await user.hover(
    screen.getByRole("button", {
      name: /Concrete Build 1 · Accessories · Headband/,
    }),
  );
  expect(
    screen.getByRole("region", {
      name: /Concrete Build 1 · Accessories · Headband/,
    }),
  ).toHaveTextContent("Static contribution +12");
  await user.hover(
    screen.getByRole("button", {
      name: /Concrete Build 2 · Accessories · Headband/,
    }),
  );
  const second = screen.getByRole("region", {
    name: /Concrete Build 2 · Accessories · Headband/,
  });
  expect(second).toHaveTextContent("Static contribution +99");
  expect(second).toHaveTextContent("Different sets");
  expect(second).not.toHaveTextContent("Static contribution +12");
  view.rerender(
    <PopoverProvider scope="page-two">
      <NinjaConcretePieces
        number="3"
        presentation={concretePresentation(build, "17")}
      />
    </PopoverProvider>,
  );
  expect(
    screen.queryByRole("region", { name: /Loadout preview/ }),
  ).not.toBeInTheDocument();
  await user.hover(
    screen.getByRole("button", {
      name: /Concrete Build 3 · Accessories · Headband/,
    }),
  );
  expect(
    screen.getByRole("region", {
      name: /Concrete Build 3 · Accessories · Headband/,
    }),
  ).toHaveTextContent("Static contribution +17");
});
