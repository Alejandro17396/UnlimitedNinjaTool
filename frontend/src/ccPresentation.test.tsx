import { render, screen } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { ccChanceText } from "./ccPresentation";
import { EffectTable } from "./PlayerDetail";
import type { EffectRow } from "./api";

const language = vi.hoisted(() => ({ value: "en" }));
vi.mock("./i18n", () => ({
  get locale() {
    return language.value;
  },
  t: (key: string) => key,
}));
const english =
  "Direct application · 35% chance of additional attempt per skill use";
beforeEach(() => {
  language.value = "en";
});

it("describes one additional direct attempt in English and Spanish", () => {
  expect(ccChanceText(english, "en")).toBe(english);
  expect(ccChanceText(english, "es")).toBe(
    "Aplicación directa · 35% de probabilidad de un intento adicional por uso de la habilidad",
  );
  for (const text of [
    "Base CC: 90 points",
    "Direct application",
    "35% · per activation",
  ])
    expect(ccChanceText(text, "es")).toBe(text);
});

it("renders the additional attempt in the active language without changing its DTO", async () => {
  const row: EffectRow = {
    id: "second-charm",
    effect: "Apply Charm",
    value: "",
    target: "Random enemy",
    trigger: "On Skill",
    source: "Skill",
    operation: "",
    stacking: "",
    cap: "",
    chance: english,
    duration: "2 rounds",
    condition: "None",
  };
  const { rerender } = render(<EffectTable rows={[row]} />);
  const { fireEvent } = await import("@testing-library/react");
  fireEvent.click(screen.getByRole("checkbox", { name: "chance" }));
  expect(screen.getByRole("cell", { name: english })).toBeVisible();
  language.value = "es";
  rerender(<EffectTable rows={[row]} />);
  expect(
    screen.getByRole("cell", { name: ccChanceText(english, "es") }),
  ).toBeVisible();
  expect(row.chance).toBe(english);
});
