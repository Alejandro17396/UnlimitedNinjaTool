// Run the combat_effects_capture example first. The JSONL comes from capture + compare.
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { build } from "esbuild";

const [input, reportPath, baselinePath] = process.argv.slice(2);
if (!input)
  throw new Error(
    "Usage: node tools/verify-set-combat-effects.mjs capture.jsonl [report.json [phase-2-capture.jsonl]]",
  );
const { outputFiles } = await build({
  entryPoints: ["frontend/src/setCombatEffects.ts"],
  bundle: true,
  write: false,
  format: "esm",
  platform: "node",
});
const { setCombatEffects } = await import(
  "data:text/javascript;base64," +
    Buffer.from(outputFiles[0].contents).toString("base64")
);
async function readCaptures(path) {
  return (await readFile(path, "utf8"))
    .trim()
    .split(/\r?\n/)
    .map((line) => JSON.parse(line));
}
const captures = await readCaptures(input);
if (baselinePath) {
  const baseline = await readCaptures(baselinePath);
  assert.equal(captures.length, baseline.length);
  for (const [i, row] of captures.entries()) {
    const prior = baseline[i];
    assert.deepEqual(
      [row.id, row.stage, row.config],
      [prior.id, prior.stage, prior.config],
    );
    assert.ok(
      prior.static && row.static,
      "Capture both packages with the static views enabled",
    );
    assert.deepEqual(row.static, prior.static, row.id + " static comparison");
    if (!["accessory_set:susano", "equipment_set:crystalys"].includes(row.id))
      assert.deepEqual(row, prior, row.id + " catalogue inputs");
  }
}
const rows = captures.map((x) => {
  const notes = setCombatEffects(x.d, "a", x.a);
  const mirror = Object.fromEntries(
    Object.entries(x.d).map(([kind, pairs]) => [
      kind,
      pairs.map(({ a }) => ({ b: a })),
    ]),
  );
  assert.deepEqual(
    setCombatEffects(mirror, "b", x.a),
    notes,
    x.id + " right selection",
  );
  assert.equal(
    x.pieces,
    x.config === "single"
      ? 1
      : x.config === "pair"
        ? 2
        : x.id.startsWith("accessory_set:")
          ? 8
          : 6,
    x.id,
  );
  const typed = notes.filter((n) => n.evidence === "ceRule");
  const documented = notes.filter((n) => n.evidence === "cmpRecordedOnly");
  const oldDocs = x.d.bonuses.flatMap(({ a }) => {
    const b = a.semantics;
    if (b.state !== "ACTIVE") return [];
    const raw = (b.active ?? b.bonus)?.documented_mechanics_json;
    return raw
      ? (JSON.parse(raw).effects ?? []).filter((row) => row.raw_text?.trim())
      : [];
  });
  // The original panel showed one line per rule, then every effects[].raw_text.
  const oldRules = x.d.effects.filter(
    ({ a }) => a.semantics.trigger !== "ALWAYS" || a.reasons.length,
  ).length;
  const refs = typed.flatMap((n) =>
    (n.references ?? [])
      .filter((r) => r.startsWith("effects["))
      .map((ref) => n.bonus + "/" + ref),
  );
  const duplicates = new Set(refs).size;
  const permanent = oldDocs.filter((r) => r.trigger === "ALWAYS").length;
  const before = oldRules + oldDocs.length;
  assert.equal(typed.length, oldRules, x.id);
  assert.ok(
    notes.every((n) => n.source?.length && n.bonus),
    x.id + " missing provenance",
  );
  assert.ok(
    notes.every(
      (n) => !/NaN|undefined|\[object Object\]/.test(n.text + n.context),
    ),
    x.id,
  );
  return {
    id: x.id,
    stage: x.stage,
    config: x.config,
    pieces: x.pieces,
    before,
    after: notes.length,
    structured: typed.length,
    duplicates,
    permanent,
    documented: documented.map((n) => ({
      bonus: n.bonus,
      action: n.text,
      context: n.context,
      gaps: n.gaps,
      parameters: n.parameters,
      source: n.source,
      reference: n.references,
    })),
    notes,
  };
});
const pick = (id, stage, config = "full") => {
  const r = rows.find(
    (r) => r.id === id && r.stage === stage && r.config === config,
  );
  assert.ok(r, id);
  return r;
};
const iron = pick("accessory_set:iron_will", "R1");
assert.equal(iron.documented.length, 4);
assert.deepEqual(
  iron.notes.map((n) => n.text.split(" · ")[0]),
  ["Bond", "Strong", "Final Damage Reduction 20%", "dispels self debuffs"],
);
const izanami = pick("accessory_set:izanami", "R1");
assert.equal(izanami.structured, 4);
const strong = izanami.notes.find((n) => n.text.includes("Strong"));
assert.match(strong.text, /Intensity 20%/);
assert.match(strong.context, /40% · per target/);
const tarrasque = pick("equipment_set:tarrasque", "BASE");
assert.deepEqual(
  [tarrasque.before, tarrasque.after, tarrasque.duplicates],
  [5, 3, 2],
);
assert.match(tarrasque.documented[0].action, /Acceleration.*15%/);
assert.match(tarrasque.documented[0].context, /60% · per target/);
const [arcane] = pick("equipment_set:arcane", "BASE").documented;
assert.equal(arcane.action, "Charm");
assert.match(
  arcane.context,
  /1 random enemy.*50% published · interpretation pending.*2 rounds/,
);
assert.doesNotMatch(arcane.context, /chance|CC rate/i);
assert.ok(
  arcane.parameters.some((p) => /Forced Attack Only.*Damage Rate 220%/.test(p)),
);
assert.match(
  pick("accessory_set:guard", "BASE").documented.find((d) =>
    d.action.includes("Expel"),
  ).context,
  /Chance 70%/,
);
assert.equal(pick("accessory_set:amegakure", "BASE").after, 5);
for (const [id, stage, value] of [
  ["guren", "BASE", "+40%"],
  ["legendary", "BASE", "-30%"],
  ["legendary", "R1", "-30%"],
]) {
  assert.ok(
    pick("accessory_set:" + id, stage).notes.some(
      (n) =>
        n.text.includes("Physical Defense " + value) &&
        n.text.includes("Strategy Defense " + value),
    ),
  );
}
const defiance = pick("equipment_set:defiance", "BASE");
assert.deepEqual([defiance.structured, defiance.documented.length], [1, 1]);
assert.match(defiance.documented[0].context, /35%/);
for (const stage of ["BASE", "R2"]) {
  const susanoo = pick("equipment_set:susanoo", stage);
  assert.deepEqual(
    susanoo.documented.map((d) => d.action.split(" · ")[0]),
    ["Shatter Storm", "Heal"],
  );
}
for (const stage of ["BASE", "R1"]) {
  const susano = pick("accessory_set:susano", stage);
  assert.equal(susano.after, 2);
  assert.deepEqual(
    susano.documented.map((d) => d.reference),
    [["mechanic"], ["$"]],
  );
  assert.match(susano.documented[0].action, /Strong.*Intensity 15%/);
  assert.match(
    susano.documented[0].context,
    /highest damage rate.*current.*including the wearer.*2 rounds/i,
  );
  assert.match(susano.documented[1].action, /55%.*Strategy Attack/);
  assert.match(
    susano.documented[1].context,
    /enemy.*lowest.*current absolute.*HP/i,
  );
  assert.ok(
    susano.documented[1].parameters.includes("Stat owner · Source Carrier"),
  );
  assert.ok(susano.documented.every((d) => d.gaps.includes("Tied targets")));
}
for (const stage of ["BASE", "R2"]) {
  const crystalys = pick("equipment_set:crystalys", stage);
  assert.equal(crystalys.structured, 2); // Four-piece Strong and the existing six-piece rule.
  assert.equal(crystalys.documented.length, 0);
  const strong = crystalys.notes.find(
    (n) => n.text === "Strong · Intensity 10%",
  );
  assert.match(strong.context, /On Skill.*including self.*Support.*2 rounds/);
  assert.deepEqual(strong.gaps, ["Chance"]);
  assert.ok(strong.references.includes("effects[0]"));
}
for (const [id, stage] of [
  ["accessory_set:iron_will", "R1"],
  ["equipment_set:tarrasque", "BASE"],
]) {
  assert.deepEqual(
    ["pair", "single"].map((c) => pick(id, stage, c).after),
    [1, 0],
  );
}
assert.match(
  pick("accessory_set:sand_burial", "BASE").notes[0].context,
  /On Attacked.*80%/,
);
for (const id of ["sarutobi_attack", "sarutobi_def"]) {
  const lines = pick("accessory_set:" + id, "BASE").documented;
  assert.equal(lines.length, 4);
  assert.ok(lines.every((n) => n.context.includes("15%")));
}
const full = rows.filter((r) => r.config === "full");
assert.equal(new Set(full.map((r) => r.id + "/" + r.stage)).size, 129);
const sum = (a, k) => a.reduce((s, r) => s + r[k], 0);
function totals(a) {
  return {
    combinations: a.length,
    before: sum(a, "before"),
    after: sum(a, "after"),
    structured: sum(a, "structured"),
    documented: a.reduce((s, r) => s + r.documented.length, 0),
    duplicates: sum(a, "duplicates"),
    permanent: sum(a, "permanent"),
  };
}
const accessory = totals(full.filter((r) => r.id.startsWith("accessory_set:")));
const equipment = totals(full.filter((r) => r.id.startsWith("equipment_set:")));
// "before" applies the pre-phase-2 renderer to the input package. The two
// promoted rules add two raw lines there and two reconciled references here.
assert.deepEqual(Object.values(accessory), [61, 26, 121, 26, 95, 0, 0]);
assert.deepEqual(Object.values(equipment), [68, 153, 106, 61, 45, 44, 3]);
const report = {
  accessory,
  equipment,
  partial_configurations: rows.length - full.length,
  sets: rows.map(({ notes, ...r }) => r),
};
const reference = new URL(
  "../docs/reports/2026-11-15-fase-2-combat-effects.json",
  import.meta.url,
);
const phaseTwo = JSON.parse(await readFile(reference, "utf8"));
const unchanged = (row) =>
  ![
    "accessory_set:susano",
    "equipment_set:crystalys",
    "equipment_set:arcane",
  ].includes(row.id);
assert.deepEqual(
  report.sets.filter(unchanged),
  phaseTwo.sets.filter(unchanged),
  "Unchanged phase 2 rows",
);
if (reportPath)
  await writeFile(reportPath, JSON.stringify(report, null, 2) + "\n");
console.log(
  JSON.stringify(
    { accessory, equipment, partial: report.partial_configurations },
    null,
    2,
  ),
);
