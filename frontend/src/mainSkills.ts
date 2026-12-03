import catalogue from "../../data/reference/main-skills.json";
import type { StatusId } from "./combatScenario";

export const mainSkills = catalogue;
export const mainSkill = (id?: string | null) =>
  mainSkills.find((s) => s.id === id);

interface SkillEffect {
  action: StatusId | "cleanse" | "changeFury";
  side: "ally" | "enemy" | "self";
  points: number;
  rounds: number;
  role?: "SUPPORT" | "ASSAULTER" | "VANGUARD";
  count?: number;
  chance?: number;
}

// Only effects with a documented target and magnitude enter the opening model.
// Unqualified durations are shown at cast time, with no automatic carry into round two.
export const mainSkillEffects: Record<string, SkillEffect[]> = {
  "coat-of-the-flame-rat": [
    { action: "mainSpeed", side: "ally", points: 20, rounds: 1 },
    {
      action: "drDown",
      side: "enemy",
      role: "ASSAULTER",
      points: -30,
      rounds: 2,
    },
    {
      action: "controlUp",
      side: "ally",
      role: "ASSAULTER",
      points: 25,
      rounds: 2,
    },
    {
      action: "aidDown",
      side: "enemy",
      role: "ASSAULTER",
      points: -50,
      rounds: 2,
    },
    { action: "drUp", side: "ally", role: "ASSAULTER", points: 25, rounds: 2 },
    { action: "noHeal", side: "enemy", points: 0, rounds: 2 },
  ],
  "roll-of-the-end": [
    { action: "furyShield", side: "ally", points: 30, rounds: 1 },
    {
      action: "controlDown",
      side: "enemy",
      role: "SUPPORT",
      points: -25,
      rounds: 2,
    },
    {
      action: "attackUp",
      side: "ally",
      role: "SUPPORT",
      points: 30,
      rounds: 2,
    },
    {
      action: "drDown",
      side: "enemy",
      role: "SUPPORT",
      points: -25,
      rounds: 2,
    },
    { action: "punchUp", side: "self", points: 100, rounds: 1 },
    { action: "superDodge", side: "ally", points: 0, rounds: 1, count: 3 },
  ],
  "fire-will": [
    { action: "collapse", side: "enemy", points: 0, rounds: 2, chance: 60 },
    {
      action: "defense",
      side: "enemy",
      role: "SUPPORT",
      points: -30,
      rounds: 2,
    },
    {
      action: "attackUp",
      side: "ally",
      role: "ASSAULTER",
      points: 30,
      rounds: 2,
    },
    {
      action: "speedDown",
      side: "enemy",
      role: "SUPPORT",
      points: -25,
      rounds: 2,
    },
    {
      action: "changeFury",
      side: "ally",
      role: "ASSAULTER",
      points: 50,
      rounds: 1,
    },
    { action: "cleanse", side: "ally", points: 0, rounds: 1 },
  ],
  "six-paths-hell-parasite": [
    { action: "deathSeed", side: "enemy", points: 0, rounds: 1, count: 2 },
    {
      action: "airDown",
      side: "enemy",
      role: "VANGUARD",
      points: -50,
      rounds: 2,
    },
    {
      action: "controlUp",
      side: "ally",
      role: "SUPPORT",
      points: 25,
      rounds: 2,
    },
    {
      action: "punchDown",
      side: "enemy",
      role: "SUPPORT",
      points: -100,
      rounds: 2,
    },
    {
      action: "mainSpeed",
      side: "ally",
      role: "SUPPORT",
      points: 20,
      rounds: 2,
    },
    { action: "seedProtection", side: "ally", points: 0, rounds: 1, count: 3 },
  ],
  "s-ability-dragon-flame": [
    { action: "dodgeUp", side: "ally", points: 100, rounds: 1 },
    {
      action: "defense",
      side: "enemy",
      role: "VANGUARD",
      points: -30,
      rounds: 2,
    },
    { action: "drUp", side: "ally", role: "SUPPORT", points: 30, rounds: 2 },
    {
      action: "destroy",
      side: "enemy",
      role: "VANGUARD",
      points: 0,
      rounds: 2,
      chance: 70,
    },
    {
      action: "mainSpeed",
      side: "ally",
      role: "SUPPORT",
      points: 25,
      rounds: 2,
    },
    { action: "burn", side: "enemy", points: 140, rounds: 1 },
  ],
  "sage-art-tree-incarnation": [
    { action: "changeFury", side: "enemy", points: -50, rounds: 1 },
    {
      action: "airDown",
      side: "enemy",
      role: "ASSAULTER",
      points: -30,
      rounds: 2,
    },
    {
      action: "destroy",
      side: "enemy",
      role: "ASSAULTER",
      points: 0,
      rounds: 2,
      chance: 70,
    },
  ],
};
