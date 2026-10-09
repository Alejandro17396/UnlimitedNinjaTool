// Review tooling only: verify the actual Control DEBUG binary against the real Rust discovery diagnosis.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { resolve, join, dirname } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { chromium, expect } from "@playwright/test";

const workspace = resolve(import.meta.dirname, "..");
const profile = resolve(process.argv[2] ?? "missing-profile");
assert.equal(
  dirname(profile),
  join(workspace, "target", "control-manual-review"),
);
const marker = JSON.parse(
  await readFile(join(profile, "review-profile.json"), "utf8"),
);
assert.equal(marker.kind, "CONTROL_HITO_B_ISOLATED_REVIEW");
assert.equal(marker.profile, profile);
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
assert.equal(
  hash(await readFile(marker.executable)).toUpperCase(),
  marker.executable_sha256,
);
const diagnosis = JSON.parse(
  await readFile(join(profile, "diagnostic", "cc-diagnostic.json"), "utf8"),
);
const db = join(profile, "catalogue.sqlite");
const before = hash(await readFile(db));
const listener = createServer();
listener.listen(0, "127.0.0.1");
await once(listener, "listening");
const port = listener.address().port;
await new Promise((done) => listener.close(done));
const child = spawn(marker.executable, [], {
  cwd: workspace,
  windowsHide: true,
  stdio: ["ignore", "pipe", "pipe"],
  env: {
    ...process.env,
    UNLIMITED_NINJA_TEST_DATA_DIR: profile,
    WEBVIEW2_USER_DATA_FOLDER: join(profile, "smoke-webview"),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1`,
  },
});
let output = "";
child.stdout.on("data", (b) => {
  output += b;
});
child.stderr.on("data", (b) => {
  output += b;
});
let spawnError;
child.on("error", (e) => {
  spawnError = e;
});
let browser;
function ccIn(value, found = new Map()) {
  if (!value || typeof value !== "object") return found;
  if (value.cc && typeof value.cc === "object") {
    const a = value.cc;
    const key = `${a.entity_id}:${a.effect_id}:${a.action_index}`;
    if (found.has(key)) assert.deepEqual(found.get(key), a);
    found.set(key, a);
  }
  for (const child of Object.values(value)) ccIn(child, found);
  return found;
}
try {
  const endpoint = `http://127.0.0.1:${port}`;
  let ready = false;
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    if (spawnError) throw spawnError;
    if (child.exitCode !== null) throw Error(`Desktop exited: ${output}`);
    try {
      ready = (
        await fetch(`${endpoint}/json/version`, {
          signal: AbortSignal.timeout(500),
        })
      ).ok;
    } catch {
      /* WebView2 starting */
    }
    if (ready) break;
    await delay(200);
  }
  assert.ok(ready, "WebView2 did not start");
  browser = await chromium.connectOverCDP(endpoint);
  const page = browser.contexts()[0].pages()[0];
  await page.waitForURL(/tauri\.localhost/, { timeout: 60_000 });
  const ipc = (command, args) =>
    page.evaluate(
      async ({ command, args }) => {
        try {
          return await window.__TAURI_INTERNALS__.invoke(command, args);
        } catch (e) {
          throw new Error(JSON.stringify(e));
        }
      },
      { command, args },
    );
  const paths = await ipc("get_runtime_paths");
  assert.equal(resolve(paths.database.replace(/^\\\\\?\\/, "")), db);
  assert.equal(
    resolve(paths.user_data.replace(/^\\\\\?\\/, "")),
    join(profile, "user-data.sqlite"),
  );
  assert.equal((await ipc("list_ninjas")).length, diagnosis.counts.ninjas);
  const english = page.getByRole("button", { name: "English", exact: true });
  if (await english.count()) await english.click();
  let rpcData;
  if (process.argv.includes("--ui-only")) {
    rpcData = JSON.parse(
      await readFile(join(profile, "diagnostic", "rpc-completed.json"), "utf8"),
    );
    assert.equal(rpcData.executable_sha256, marker.executable_sha256);
    assert.equal(rpcData.database_sha256, before);
  } else {
    const diagnostic = JSON.parse(
      await readFile(
        join(
          workspace,
          "target",
          "mechanical-cc-calibration-validated-20261009",
          "mechanical-cc-diagnostic.json",
        ),
        "utf8",
      ),
    );
    const request = {
      profiles: ["CC_APPLICATION"],
      min_band: "MINOR",
      stage: "MAX",
      include_conditional_cc: true,
      layer: "ATTACK_DEFENSE",
      impact: "ALLIES",
    };
    const invoke = (q) => ipc("discover_mechanical_impact", { request: q });
    const start = Date.now();
    const actual = await invoke(request);
    const cold_ms = Date.now() - start;
    const oracle = JSON.parse(
      await readFile(
        join(
          workspace,
          "crates/application/tests/fixtures/cc-policy-oracle.json",
        ),
        "utf8",
      ),
    );
    for (const e of oracle.stages.MAX.application_expected) {
      const c = actual.cards.find((c) => c.entity.id === e.id);
      assert.ok(c);
      const a = c.witnesses[0].cc.application_assessment;
      assert.ok(Math.abs(a.score - e.score) < 1e-8, e.name);
      assert.equal(a.band, e.band.replaceAll(" ", "_").toUpperCase());
    }
    assert.equal(actual.total, 47);
    assert.equal(actual.evaluated, 81);
    const cases = [
      "Shikamaru Nara",
      "Mitarashi Anko",
      "Baryon Naruto",
      "Kamado Nezuko",
      "Hotaru",
      "Terumi Mei",
      "Kurotsuchi",
      "Daiguren Toshiro",
    ];
    for (const name of cases) {
      const card = actual.cards.find((c) => c.entity.name === name);
      assert.ok(card, name);
      assert.equal(card.fulfillment.met, 1);
      assert.equal(card.fulfillment.pending, 0);
      assert.equal(card.fulfillment.requirements[0].side, "SELF_ONLY");
      const cc = card.witnesses[0].cc;
      const expected = diagnostic.candidates
        .find((c) => c.stage === "MAX" && c.entity.id === card.entity.id)
        .contexts.find((c) => c.source_nature === cc.source_nature);
      assert.deepEqual(
        cc.application.applications,
        expected.application.applications,
      );
      assert.deepEqual(cc.own_rates, expected.own_rates);
    }
    assert.equal(
      (await invoke({ ...request, include_unclassified: false })).total,
      47,
    );
    const boost = [];
    for (const stage of ["BASE", "MAX"]) {
      const response = await invoke({
        ...request,
        profiles: ["CC_BOOST"],
        stage,
      });
      const oracle = JSON.parse(
        await readFile(
          join(
            workspace,
            "crates/application/tests/fixtures/cc-policy-oracle.json",
          ),
          "utf8",
        ),
      );
      const expected = oracle.stages[stage].boost_expected;
      assert.equal(response.total, expected.length);
      for (const e of expected) {
        const c = response.cards.find((c) => c.entity.id === e.id);
        assert.ok(c, e.name);
        const a = c.witnesses[0].cc.boost_assessment;
        assert.ok(Math.abs(a.score - e.score) < 1e-8, e.name);
        assert.equal(a.band, e.band.replaceAll(" ", "_").toUpperCase());
        assert.equal(c.fulfillment.pending, 0);
      }
      assert.ok(
        !response.cards.some((c) =>
          ["Shikamaru Nara", "Mitarashi Anko"].includes(c.entity.name),
        ),
      );
      boost.push({ stage, total: response.total });
    }
    const profileStats = [];
    for (const profile of [
      "TANKING",
      "DAMAGE",
      "ANTI_CONTROL",
      "CC_APPLICATION",
      "CC_BOOST",
    ]) {
      const q = {
        profiles: [profile],
        min_band: profile.startsWith("CC_") ? "MINOR" : "MODERATE",
        stage: "MAX",
        impact: "SELF_ONLY",
        include_conditional_cc: true,
      };
      const r = await invoke(q);
      const bands = {},
        states = {};
      for (const c of r.cards) {
        const req = c.fulfillment.requirements[0];
        bands[req.band] = (bands[req.band] ?? 0) + 1;
        if (req.evidence_state)
          states[req.evidence_state] = (states[req.evidence_state] ?? 0) + 1;
      }
      profileStats.push({
        profile,
        total: r.total,
        evaluated: r.evaluated,
        bands,
        states,
      });
    }
    const anti = {
      profiles: ["ANTI_CONTROL"],
      min_band: "MODERATE",
      stage: "MAX",
      impact: "SELF_ONLY",
    };
    const baseline = await invoke(anti);
    for (const layer of ["DR_AIR", "FINAL_DAMAGE", "ATTACK_DEFENSE"])
      assert.deepEqual(
        (await invoke({ ...anti, layer })).cards,
        baseline.cards,
      );
    const all = await invoke({
      ...request,
      profiles: [
        "TANKING",
        "DAMAGE",
        "ANTI_CONTROL",
        "CC_APPLICATION",
        "CC_BOOST",
      ],
      impact: "SELF_AND_ALLIES",
      min_band: "MODERATE",
      profile_minimums: { CC_APPLICATION: "MINOR", CC_BOOST: "MINOR" },
      layer: null,
      match_count: 1,
    });
    assert.ok(all.total > 0);
    assert.ok(
      all.cards.every(
        (c) =>
          c.fulfillment.total === 8 &&
          c.fulfillment.present === 8 &&
          c.fulfillment.pending === 0,
      ),
    );
    const period = {
      from: { year: 2010, month: 1 },
      through: { year: 2024, month: 12 },
    };
    const periodChecks = [];
    for (const p of ["CC_APPLICATION", "CC_BOOST"]) {
      const q = { ...request, profiles: [p], release_period: period };
      const full = await invoke({ ...q, benchmark: "FULL_CATALOGUE" });
      const selected = await invoke({ ...q, benchmark: "SELECTED_PERIOD" });
      const key =
        p === "CC_APPLICATION" ? "application_assessment" : "boost_assessment";
      assert.ok(
        full.total > 3 && full.total < (p === "CC_APPLICATION" ? 47 : 34),
      );
      assert.ok(
        full.cards.every(
          (c) =>
            c.witnesses[0].cc[key].reference_n ===
            (p === "CC_APPLICATION" ? 47 : 34),
        ),
      );
      assert.ok(
        selected.cards.every(
          (c) => c.witnesses[0].cc[key].reference_n === full.total,
        ),
      );
      periodChecks.push({
        profile: p,
        full_output: full.total,
        selected_output: selected.total,
        selected_reference: full.total,
      });
    }
    const strictBoost = await invoke({
      ...request,
      profiles: ["CC_BOOST"],
      include_conditional_cc: false,
    });
    assert.ok(
      strictBoost.cards.every((c) =>
        c.fulfillment.requirements.every(
          (r) => r.evidence_state === "CONFIRMED" && r.meets_minimum,
        ),
      ),
    );
    const allBoost = await invoke({ ...request, profiles: ["CC_BOOST"] });
    const contextualCases = {
      "Hinata the Last": ["HIGH", "CONFIRMED"],
      "6th Mizukage Chojuro": ["MODERATE", "CONDITIONAL"],
      "Gekko Hayate": ["MINOR", "CONFIRMED"],
      "Cursed Tayuya": ["MINOR", "CONFIRMED"],
      "Hinata (Soccer Star)": ["MINOR", "CONFIRMED"],
      "Susano Itachi&Sasuke": ["MINOR", "CONDITIONAL"],
      "Otsutsuki Jigen": ["MODERATE", "CONDITIONAL"],
      "Christmas Mito": ["MINOR", "CONDITIONAL"],
    };
    for (const [name, [band, state]] of Object.entries(contextualCases)) {
      const c = allBoost.cards.find((c) => c.entity.name === name);
      assert.ok(c, name);
      assert.equal(c.fulfillment.requirements[0].band, band, name);
      assert.equal(c.fulfillment.requirements[0].evidence_state, state, name);
    }
    const nezuko = actual.cards.find((c) => c.entity.name === "Kamado Nezuko");
    const whyRequest = {
      ...request,
      profiles: ["CC_APPLICATION", "CC_BOOST"],
      impact: "SELF_AND_ALLIES",
      min_band: "MODERATE",
    };
    const whyStarted = Date.now();
    const why = await ipc("explain_mechanical_impact", {
      id: nezuko.entity.id,
      stage: nezuko.stage,
      request: whyRequest,
    });
    assert.equal(why.fulfillment.total, 2);
    assert.equal(why.fulfillment.pending, 0);
    assert.ok(why.cc_counters);
    const why_ms = Date.now() - whyStarted;
    const encodedBytes = Buffer.byteLength(JSON.stringify(why), "utf8");
    await writeFile(
      join(profile, "diagnostic", "nezuko-why-wire.json"),
      JSON.stringify(why),
    );
    console.log(
      JSON.stringify({
        why_bytes: encodedBytes,
        parts: Object.fromEntries(
          Object.entries(why).map(([k, v]) => [
            k,
            Buffer.byteLength(JSON.stringify(v), "utf8"),
          ]),
        ),
      }),
    );
    assert.ok(encodedBytes < 4_000_000, "Why transport unexpectedly oversized");
    function restore(v) {
      if (Array.isArray(v)) return v.map(restore);
      if (v && typeof v === "object" && typeof v.$cc_evidence === "number")
        return restore(why.cc_evidence[v.$cc_evidence]);
      if (v && typeof v === "object")
        return Object.fromEntries(
          Object.entries(v).map(([k, x]) => [
            k,
            k === "atom" && typeof x === "number" ? why.atoms[x] : restore(x),
          ]),
        );
      return v;
    }
    const decoded = restore(why);
    for (const i of decoded.witness_indices) {
      const w = decoded.witnesses[i],
        e = decoded.envelopes[i];
      assert.equal(w.recipient.character_id, e.recipient.character_id);
      if (w.cc.boost_present) assert.ok(w.cc.receiver_stage);
    }
    console.log(
      JSON.stringify({
        rpc_ok: true,
        cold_ms,
        why_ms,
        dealers: actual.total,
        boost,
        anti_layers: baseline.total,
        five_profiles: all.total,
        why_bytes: encodedBytes,
        why_contexts: why.witnesses.length,
      }),
    );
    const appCards = actual.cards.map((c) => ({
      entity: c.entity,
      stage: c.stage,
      requirements: c.fulfillment.requirements,
      assessment: c.witnesses[0].cc.application_assessment,
    }));
    const boostCards = allBoost.cards.map((c) => ({
      entity: c.entity,
      stage: c.stage,
      requirements: c.fulfillment.requirements,
      assessment: c.witnesses[0].cc.boost_assessment,
    }));
    await writeFile(
      join(profile, "diagnostic", "cc-production-results.json"),
      JSON.stringify(
        {
          model: actual.model_version,
          profileStats,
          application: appCards,
          boost: boostCards,
        },
        null,
        2,
      ),
    );
    rpcData = {
      cases: cases.length,
      dealers: actual.total,
      boost,
      anti_layers: baseline.total,
      five_profiles: all.total,
      why_bytes: encodedBytes,
      why_contexts: why.witnesses.length,
      profileStats,
      periodChecks,
      strict_boost: strictBoost.total,
      cold_ms,
      why_ms,
      executable_sha256: marker.executable_sha256,
      database_sha256: before,
    };
    await writeFile(
      join(profile, "diagnostic", "rpc-completed.json"),
      JSON.stringify(rpcData, null, 2),
    );
  }
  await page
    .getByRole("button", { name: "Guided Discovery", exact: true })
    .click();
  const navigation = page.locator(".discovery-navigation");
  await expect(
    navigation.getByRole("button", { name: "Mechanical Impact", exact: true }),
  ).toHaveAttribute("aria-pressed", "true");
  await expect(
    navigation.getByRole("button", { name: "Current Profiles", exact: true }),
  ).toHaveAttribute("aria-pressed", "false");
  await expect(
    navigation.getByRole("button", { name: "Control", exact: true }),
  ).toHaveCount(0);
  const surface = page.locator(".mechanical-content section.discovery").first();
  await expect(
    page.getByText(
      "Mechanical Impact: five independent profiles. CC bands use adaptive MAX catalogue references.",
      { exact: true },
    ),
  ).toBeVisible();
  await expect(page.getByText(/band calibration is pending/)).toHaveCount(0);
  const refine = surface.getByText("Refine", { exact: true });
  if (!(await refine.evaluate((el) => el.closest("details").open)))
    await refine.click();
  await surface
    .getByLabel("Layer", { exact: true })
    .selectOption("ATTACK_DEFENSE");
  await surface
    .getByRole("checkbox", { name: "CC Application", exact: true })
    .check();
  await surface
    .getByRole("checkbox", { name: "Tanking", exact: true })
    .uncheck();
  await expect(surface.getByLabel("Layer", { exact: true })).toBeDisabled();
  await expect(
    surface.getByRole("button", { name: "Allies", exact: true }),
  ).toBeDisabled();
  await expect(
    surface.getByRole("heading", { name: "Baryon Naruto", exact: true }),
  ).toBeVisible({ timeout: 30_000 });
  await expect(surface).toContainText("must reach Moderate+.");
  await expect(surface).not.toContainText("diagnostic candidates");
  await surface
    .getByRole("button", { name: "Why? Baryon Naruto", exact: true })
    .click();
  const panel = page.getByRole("article", {
    name: "Mechanical Why Baryon Naruto",
    exact: true,
  });
  await expect(panel).toContainText("One OR alternative per use", {
    timeout: 30_000,
  });
  await expect(panel).toContainText(
    "catalogue comparison, not CC success probability",
  );
  await expect(panel).toContainText("cc-application-B-v6-20261009");
  await expect(panel).not.toContainText("Calibration pending");
  await page.screenshot({
    path: join(profile, "diagnostic", "mechanical-cc-application-en.png"),
  });
  const spanish = page.getByRole("button", { name: "Español", exact: true });
  if (await spanish.count()) {
    await spanish.click();
    await expect(
      surface.getByRole("checkbox", { name: "Aplicación de CC", exact: true }),
    ).toBeVisible();
    await expect(
      surface.getByRole("checkbox", {
        name: "Potenciación de CC",
        exact: true,
      }),
    ).toBeVisible();
    await expect(panel).toContainText(
      "comparación con el catálogo, no probabilidad de éxito del CC",
    );
    await expect(panel).not.toContainText("Calibración pendiente");
    await expect(
      page.getByText(
        "Mechanical Impact: cinco perfiles independientes. Las bandas de CC utilizan referencias adaptativas del catálogo MAX.",
        { exact: true },
      ),
    ).toBeVisible();
    await page.screenshot({
      path: join(profile, "diagnostic", "mechanical-cc-application-es.png"),
    });
    await english.click();
  }
  await expect(
    surface.getByText("Evaluating mechanical contexts…", { exact: true }),
  ).toHaveCount(0, { timeout: 90000 });
  const jointStarted = Date.now();
  await surface
    .getByRole("checkbox", { name: "CC Boost", exact: true })
    .check();
  await expect(surface.getByLabel("Match", { exact: true })).toBeEnabled();
  await expect(
    surface.getByRole("option", { name: "All (2)", exact: true }),
  ).toHaveCount(1);
  await expect(
    surface.getByRole("heading", { name: "Kamado Nezuko", exact: true }),
  ).toBeVisible({ timeout: 90000 });
  const joint_query_ms = Date.now() - jointStarted;
  const panelStart = Date.now();
  await surface
    .getByRole("button", { name: "Why? Kamado Nezuko", exact: true })
    .click();
  const nezukoPanel = page.getByRole("article", {
    name: "Mechanical Why Kamado Nezuko",
    exact: true,
  });
  await expect(nezukoPanel).toContainText("cc-application-B-v6-20261009", {
    timeout: 30000,
  });
  await expect(nezukoPanel).toContainText("cc-boost-unified-B-v8-20261009", {
    timeout: 30000,
  });
  const nezuko_panel_ms = Date.now() - panelStart;
  await page.screenshot({
    path: join(profile, "diagnostic", "mechanical-cc-nezuko-en.png"),
  });
  await surface.getByRole("checkbox", { name: "Damage", exact: true }).check();
  await expect(surface.getByLabel("Layer", { exact: true })).toBeEnabled();
  await expect(surface.getByLabel("Layer", { exact: true })).toHaveValue(
    "ATTACK_DEFENSE",
  );
  assert.equal(
    hash(await readFile(db)),
    before,
    "Read-only review changed catalogue",
  );
  const result = {
    ok: true,
    ...rpcData,
    joint_query_ms,
    nezuko_panel_ms,
    paths,
  };
  await writeFile(
    join(profile, "diagnostic", "mechanical-cc-desktop-verification.json"),
    JSON.stringify(result, null, 2),
  );
  console.log(JSON.stringify(result, null, 2));
} finally {
  await browser?.close();
  if (child.exitCode === null) {
    const exited = once(child, "exit");
    child.kill();
    await exited;
  }
  await writeFile(
    join(profile, "diagnostic", "mechanical-cc-desktop-smoke.log"),
    output,
  );
}
