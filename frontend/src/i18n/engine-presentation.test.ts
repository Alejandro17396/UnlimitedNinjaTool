import { expect, it } from "vitest";
import {
  contributionLabel,
  engineText,
  scopeLabel,
  sourceLabel,
} from "./engine-presentation";
import { uiFormat } from "./presentation";

it("preserves numbers and internal identifiers in translated engine messages", () => {
  expect(
    engineText(
      "Contribution 1.23456789 is outside the exact six-decimal contract",
      "es",
    ),
  ).toBe(
    "La aportación 1.23456789 queda fuera del contrato exacto de seis decimales",
  );
  expect(
    engineText(
      "No static contribution type is registered for stat:damage_rate",
      "es",
    ),
  ).toContain("stat:damage_rate");
  expect(
    engineText(
      "Error: The exact search exceeded its work limit; no maximum was certified",
      "es",
    ),
  ).toBe(
    "Error: La búsqueda exacta superó su límite de trabajo; no se certificó ningún máximo",
  );
});

it("keeps English responses and unfamiliar prose unchanged", () => {
  const text =
    "This Ninja has no registered combat type; weapon compatibility cannot be certified";
  expect(engineText(text, "en")).toBe(text);
  expect(
    engineText("Attack is the name of my skill, not a UI label", "es"),
  ).toBe("Attack is the name of my skill, not a UI label");
  expect(engineText("constructor", "es")).toBe("constructor");
});

it("preserves collection names even when they include labels and separators", () => {
  const name = "Collection: Attack · Damage";
  expect(sourceLabel(name, "es")).toBe("Colección: Attack · Damage");
  expect(scopeLabel(`${name} · Standard compositions`, "es")).toBe(
    "Colección: Attack · Damage · Composiciones estándar",
  );
  expect(
    scopeLabel(
      `Ninjas ${name} · Equipment All Equipment (6 / 4 + 2) · Accessories Collection: Skill · Active Pairs · Set bonuses · Every set contributes`,
      "es",
    ),
  ).toBe(
    "Ninjas Colección: Attack · Damage · Equipamiento Todo el equipamiento (6 / 4 + 2) · Accesorios Colección: Skill · Parejas activas · Bonificaciones de conjunto · Cada conjunto aporta",
  );
});

it("translates generated provenance suffixes while preserving entity names", () => {
  expect(contributionLabel("Attack · Skill Awakening 2", "es")).toBe(
    "Attack · Habilidad · Despertar 2",
  );
  expect(contributionLabel("Talent Base 2-piece bonus", "es")).toBe(
    "Talent Base Bonificación de 2 piezas",
  );
});

it("formats explanatory values without changing their content or spacing", () => {
  expect(
    uiFormat("Best with {natures}", { natures: "Fuego / Tierra" }, "es"),
  ).toBe("Mejor con Fuego / Tierra");
  expect(
    uiFormat(
      " {count} Ninjas with unknown dates excluded from the period.",
      { count: 17 },
      "es",
    ),
  ).toBe(" 17 Ninjas con fechas desconocidas excluidos del periodo.");
});
