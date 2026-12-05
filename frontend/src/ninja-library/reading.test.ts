import { expect, it } from "vitest";
import type { Prose } from "../api";
import {
  explainStatus,
  projectStatusMentions,
  recognizeStatuses,
} from "../status-help/recognition";
import { groupedText, readAbilities, sourceLine } from "./reading";

function prose(
  heading: string,
  name: string,
  text: string,
  stage?: string,
): Prose {
  return {
    heading,
    name,
    original: { text, language: "en", provenance: "catalogue" },
    note: null,
    awakening_stage: stage,
  };
}

it("keeps each awakening with its owner even when stages repeat", () => {
  const sections = ["Talent", "Normal Attack", "Skill"].flatMap((kind) => [
    prose(kind, kind + " name", "Description"),
    prose(kind + " Awakening", kind + " change", "Awakened description", "AW1"),
  ]);
  const abilities = readAbilities(sections, "test");
  expect(
    abilities.map((a) => [a.kind, a.awakenings.map((p) => p.name)]),
  ).toEqual([
    ["Talent", ["Talent change"]],
    ["Normal Attack", ["Normal Attack change"]],
    ["Skill", ["Skill change"]],
  ]);
});

it("distinguishes labelled actions in older records and leaves unrelated skills intact", () => {
  const legacy = prose(
    "Skill",
    "Mountain of Flower",
    "Mountain of Flower\nNormal Skill\nFirst hit.\nSpecial Skill\nSecond hit.",
  );
  const [normal, special] = readAbilities([legacy], "roshi");
  expect(normal.kind).toBe("Normal Attack");
  expect(normal.prose.original?.text).not.toContain("Second hit");
  expect(special.prose.original?.text).toBe("Special Skill\nSecond hit.");
  const sword = prose("Skill", "Sword of Hell", "Sword of Hell");
  expect(
    readAbilities([sword], "ninja:source_1351941918854090752")[0].kind,
  ).toBe("Normal Attack");
  expect(readAbilities([sword], "custom")[0].kind).toBe("Skill");
  expect(
    readAbilities(
      [prose("Skill", "SPECIAL_SKILL", "Five-Mountain Jump\nAttacks.")],
      "han",
    )[0].title,
  ).toBe("Five-Mountain Jump");
});

it("keeps custom source wording and numbers when an official line is changed", () => {
  const line = "Attacks all enemies with 719% growth rate.";
  const [skill] = readAbilities([prose("Skill", "Test", line)], "custom");
  expect(groupedText(skill, "es").get("nrStrike")).toEqual([
    { text: line, source: line, language: "en" },
  ]);
  expect(
    sourceLine("  Attacks all enemies with 330% growth rate.  ", "en", "es"),
  ).toEqual({
    text: "  Ataca a todos los enemigos con un coeficiente del 330 %.  ",
    language: "es",
  });
});

it("carries the source's strength and cleanse rule into a translated mention", () => {
  const original = "Applies (20%) corrosion state to 2 enemies.";
  const text = "Aplica Corrosion State (20 %) a 2 enemigos.";
  const [mention] = projectStatusMentions(
    text,
    original,
    recognizeStatuses(original),
  );
  expect(text.slice(mention.start, mention.end)).toBe("Corrosion State");
  expect(explainStatus(mention, true)).toMatchObject({
    description: expect.stringContaining("20 puntos"),
    removal: "No se puede limpiar.",
  });
});
