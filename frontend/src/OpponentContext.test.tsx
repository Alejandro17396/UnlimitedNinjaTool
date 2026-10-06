import { useState } from "react";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { OpponentContext } from "./OpponentContext";
import { chipTexts } from "./NinjaFilters";
import type { NinjaFilterOptions, OpponentScope } from "./api";

it("keeps Nature NONE distinct from an unspecified opponent and preserves role", async () => {
  function Harness() {
    const [value, setValue] = useState<OpponentScope | null>(null);
    return (
      <>
        <OpponentContext value={value} onChange={setValue} />
        <output>{JSON.stringify(value)}</output>
      </>
    );
  }
  render(<Harness />);
  const user = userEvent.setup();
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Enemy nature" }),
    "NONE",
  );
  expect(screen.getByRole("status")).toHaveTextContent(
    '{"role":null,"nature":"NONE"}',
  );
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Enemy role" }),
    "SUPPORT",
  );
  expect(screen.getByRole("status")).toHaveTextContent(
    '{"role":"SUPPORT","nature":"NONE"}',
  );
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Enemy gender" }),
    "FEMALE",
  );
  expect(screen.getByRole("status")).toHaveTextContent('"gender":"FEMALE"');
});

it("shows a scoped CC filter and categorical immunity without broadening the target", () => {
  const options: NinjaFilterOptions = {
    attributes: [],
    stages: [],
    targets: [
      {
        id: "SELF:VS:SUPPORT:ANY",
        side: "SELF",
        nature: null,
        opponent: { role: "SUPPORT", nature: null },
        label: "Self · CC vs enemy Support",
        stat_ids: ["stat:control_resistance"],
      },
    ],
    stats: [],
    immunities: [{ code: "mechanic:charm", label: "Charm" }],
  };
  expect(
    chipTexts(options, {
      stage: null,
      match_mode: "ALL",
      attributes: [],
      effects: [
        {
          target: {
            side: "SELF",
            nature: null,
            opponent: { role: "SUPPORT", nature: null },
          },
          stat_id: "stat:control_resistance",
          kind: null,
          comparator: "GTE",
          value: 20,
        },
      ],
      immunities: ["mechanic:charm"],
    }),
  ).toEqual([
    "Self · CC vs enemy Support · Increase stat:control_resistance by at least 20",
    "Immune to Charm",
  ]);
});

it("keeps a gender-qualified filter distinct from all allies", () => {
  const options: NinjaFilterOptions = {
    attributes: [],
    stages: [],
    stats: [],
    immunities: [],
    targets: [
      {
        id: "ALLY:MALE",
        side: "ALLY",
        nature: null,
        gender: "MALE",
        label: "Male allies",
        stat_ids: ["stat:attack"],
      },
    ],
  };
  expect(
    chipTexts(options, {
      stage: null,
      match_mode: "ALL",
      attributes: [],
      effects: [
        {
          target: { side: "ALLY", nature: null, gender: "MALE" },
          stat_id: "stat:attack",
          kind: null,
          comparator: "GTE",
          value: 25,
        },
      ],
    }),
  ).toEqual(["Male allies · Increase stat:attack by at least 25"]);
});
