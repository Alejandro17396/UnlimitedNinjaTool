/** The Draft's document as JSON, and the few operations the Draft form needs on it. The document
 * is the source of truth: the form READS a path and WRITES that path, so every field it does not
 * know (unknown `extra` fields, complex effects, notes, evidence) stays exactly as it was. Nothing
 * here rebuilds a document from form fields. */
import type { DraftKind } from "./gameDataApi";

export type Json =
  null | boolean | number | string | Json[] | { [key: string]: Json };
export type JsonObject = { [key: string]: Json };
export type Path = (string | number)[];

export const isObject = (value: unknown): value is JsonObject =>
  typeof value === "object" && value !== null && !Array.isArray(value);

export function getAt(value: Json | undefined, path: Path): Json | undefined {
  let current: Json | undefined = value;
  for (const key of path) {
    if (Array.isArray(current) && typeof key === "number")
      current = current[key];
    else if (isObject(current) && typeof key === "string")
      current = current[key];
    else return undefined;
  }
  return current;
}

/** A copy of `value` with `path` set to `next` (`undefined` removes an object key). Existing keys
 * keep their position; a new key goes last; missing objects on the way are created. */
export function setAt(value: Json, path: Path, next: Json | undefined): Json {
  if (path.length === 0) return next === undefined ? null : next;
  const [key, ...rest] = path;
  if (typeof key === "number") {
    const list = Array.isArray(value) ? [...value] : [];
    if (rest.length === 0 && next === undefined) list.splice(key, 1);
    else list[key] = setAt(list[key] ?? null, rest, next);
    return list;
  }
  const object: JsonObject = isObject(value) ? { ...value } : {};
  if (rest.length === 0 && next === undefined) {
    delete object[key];
    return object;
  }
  object[key] = setAt(object[key] ?? null, rest, next);
  return object;
}

/** JSON pointer of a path. */
export const pointer = (path: Path) =>
  path
    .map((key) => `/${String(key).replace(/~/g, "~0").replace(/\//g, "~1")}`)
    .join("");

export type Parsed =
  | { value: JsonObject; error?: undefined }
  | { value?: undefined; error: string };
/** The document of a JSON text, or why it is not one (syntax, or not an object). */
export function parseDocument(text: string): Parsed {
  try {
    const value = JSON.parse(text) as Json;
    if (!isObject(value))
      return { error: "The document must be one JSON object." };
    return { value };
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) };
  }
}
/** Readable text of a document (2 spaces, fields in their order). */
export const formatDocument = (value: Json) =>
  `${JSON.stringify(value, null, 2)}\n`;

/** A place of the document that holds an `effects` array. */
export interface EffectSite {
  path: Path;
  label: string;
}
const text = (value: Json | undefined) =>
  typeof value === "string" ? value : "";
/** The effect lists the form shows for a document of `kind`, at the selected stage of a set
 * (`stage` = the index of a variant, or `null` for the source stage). Awakening operations are
 * not listed: they are only edited in JSON. */
export function effectSites(
  document: JsonObject,
  kind: DraftKind,
  stage: number | null = null,
): EffectSite[] {
  if (kind === "ninja_definition") {
    const sites: EffectSite[] = [
      {
        path: ["talent", "effects"],
        label: `Talent · ${text(getAt(document, ["talent", "name"]))}`,
      },
    ];
    const skills = getAt(document, ["skills"]);
    (Array.isArray(skills) ? skills : []).forEach((skill, i) =>
      sites.push({
        path: ["skills", i, "effects"],
        label: `Skill · ${text(getAt(skill, ["name"]))}`,
      }),
    );
    if (isObject(document.normal_attack))
      sites.push({
        path: ["normal_attack", "effects"],
        label: `Normal attack · ${text(document.normal_attack.name)}`,
      });
    return sites;
  }
  const base: Path = stage === null ? [] : ["variants", stage];
  if (kind === "equipment_set_definition") {
    const bonuses = getAt(document, [...base, "set_bonuses"]);
    return (Array.isArray(bonuses) ? bonuses : []).map((bonus, i) => ({
      path: [...base, "set_bonuses", i, "effects"],
      label: `${String(getAt(bonus, ["required_pieces"]) ?? "?")} pieces · ${text(getAt(bonus, ["stage"]))}`,
    }));
  }
  const pairs = getAt(document, [...base, "pair_bonuses"]);
  const sites: EffectSite[] = (Array.isArray(pairs) ? pairs : []).map(
    (bonus, i) => ({
      path: [...base, "pair_bonuses", i, "effects"],
      label: `${text(getAt(bonus, ["category"]))} pair · ${text(getAt(bonus, ["stage"]))}`,
    }),
  );
  if (isObject(getAt(document, [...base, "full_set_bonus"])))
    sites.push({
      path: [...base, "full_set_bonus", "effects"],
      label: "Full set bonus",
    });
  return sites;
}

const simpleEffectKeys = new Set([
  "id",
  "trigger",
  "resolution_timing",
  "lifetime",
  "target",
  "conditions",
  "actions",
  "calculation_support",
  "source_text",
  "chance",
]);
const simpleTargetKeys = new Set([
  "side",
  "selection",
  "include_self",
  "roles",
]);
const simpleActionKeys: Record<string, Set<string>> = {
  MODIFY_STAT: new Set([
    "type",
    "stat_id",
    "operation",
    "value",
    "stacking_rule",
    "cap_policy",
  ]),
  ADD_IMMUNITY: new Set(["type", "mechanic_id", "value"]),
};
const empty = (value: Json | undefined) =>
  value === undefined ||
  value === null ||
  value === false ||
  (Array.isArray(value) && value.length === 0);

/** Why an effect is NOT one the visual editor can show and edit without losing anything; empty
 * when it is: a static effect (`ALWAYS`, `IMMEDIATE`, while the source is active), without
 * conditions or chance, on a simple target (side, all, optionally roles), whose actions are all
 * `MODIFY_STAT` or `ADD_IMMUNITY` with only the fields the editor shows. Anything else is kept as
 * it is, shown read-only and edited in JSON. */
export function advancedReasons(effect: Json | undefined): string[] {
  if (!isObject(effect)) return ["not an effect object"];
  const reasons: string[] = [];
  for (const key of Object.keys(effect))
    if (!simpleEffectKeys.has(key) && !empty(effect[key]))
      reasons.push(`field ${key}`);
  if (effect.trigger !== "ALWAYS")
    reasons.push(`trigger ${String(effect.trigger)}`);
  if (effect.resolution_timing !== "IMMEDIATE")
    reasons.push(`timing ${String(effect.resolution_timing)}`);
  if (
    !isObject(effect.lifetime) ||
    effect.lifetime.type !== "WHILE_SOURCE_ACTIVE"
  )
    reasons.push("lifetime");
  if (!empty(effect.conditions)) reasons.push("conditions");
  if (!empty(effect.chance)) reasons.push("chance");
  const target = effect.target;
  if (!isObject(target) || target.selection !== "ALL")
    reasons.push("target selection");
  else
    for (const key of Object.keys(target))
      if (!simpleTargetKeys.has(key) && !empty(target[key]))
        reasons.push(`target ${key}`);
  const actions = effect.actions;
  if (!Array.isArray(actions) || actions.length === 0) reasons.push("actions");
  else
    for (const action of actions) {
      const type = isObject(action) ? String(action.type) : "?";
      const allowed = simpleActionKeys[type];
      if (!allowed) reasons.push(`action ${type}`);
      else if (Object.keys(action as JsonObject).some((k) => !allowed.has(k)))
        reasons.push(`${type} fields`);
    }
  return reasons;
}

/** Every effect ID the document declares. */
export function effectIds(value: Json | undefined, out = new Set<string>()) {
  if (Array.isArray(value)) value.forEach((v) => effectIds(v, out));
  else if (isObject(value)) {
    if (
      "trigger" in value &&
      "actions" in value &&
      typeof value.id === "string"
    )
      out.add(value.id);
    Object.values(value).forEach((v) => effectIds(v, out));
  }
  return out;
}
/** The last `:`-segment of an ID, as a slug. */
export const idSlug = (id: Json | undefined) =>
  (typeof id === "string" ? id.split(":").pop() : "") || "new";
/** A new effect ID of this document (custom, unused in it). */
export function newEffectId(document: JsonObject): string {
  const used = effectIds(document);
  const owner = idSlug(document.id);
  for (let n = 1; ; n++) {
    const id = `effect:custom:${owner}:${n}`;
    if (!used.has(id)) return id;
  }
}
/** A new static effect, as the visual editor creates it. */
export function newStaticEffect(
  document: JsonObject,
  stat: string,
): JsonObject {
  return {
    id: newEffectId(document),
    trigger: "ALWAYS",
    resolution_timing: "IMMEDIATE",
    lifetime: { type: "WHILE_SOURCE_ACTIVE" },
    target: { side: "SELF", selection: "ALL" },
    conditions: [],
    actions: [newAction("MODIFY_STAT", stat, "")],
    calculation_support: "FULL",
  };
}
export function newAction(
  type: "MODIFY_STAT" | "ADD_IMMUNITY",
  stat: string,
  mechanic: string,
): JsonObject {
  return type === "MODIFY_STAT"
    ? {
        type,
        stat_id: stat,
        operation: "ADD_PERCENT_POINTS",
        value: 0,
        stacking_rule: "ADDITIVE",
      }
    : { type, mechanic_id: mechanic };
}

/** A descriptive application, independently editable from its source prose. */
export function newStatusEffect(
  document: JsonObject,
  statusId: string,
): JsonObject {
  return {
    id: newEffectId(document),
    trigger: "ON_SKILL",
    resolution_timing: "IMMEDIATE",
    lifetime: { type: "TIMED", duration_rounds: 2 },
    target: { side: "ENEMY", selection: "ALL" },
    conditions: [],
    actions: [
      { type: "APPLY_STATUS", status_id: statusId, duration_rounds: 2 },
    ],
    calculation_support: "NONE",
  };
}
export function isStatusApplication(effect: Json | undefined): boolean {
  const actions = getAt(effect, ["actions"]);
  return (
    Array.isArray(actions) &&
    actions.length === 1 &&
    getAt(actions[0], ["type"]) === "APPLY_STATUS"
  );
}

/** The stages of a set: the source stage, then each variant's (index into `variants`). */
export function setStages(
  document: JsonObject,
): { label: string; variant: number | null }[] {
  const stages: { label: string; variant: number | null }[] = [
    { label: text(document.progression_stage_of_source) || "?", variant: null },
  ];
  const variants = document.variants;
  (Array.isArray(variants) ? variants : []).forEach((variant, i) =>
    stages.push({ label: text(getAt(variant, ["stage"])) || "?", variant: i }),
  );
  return stages;
}
