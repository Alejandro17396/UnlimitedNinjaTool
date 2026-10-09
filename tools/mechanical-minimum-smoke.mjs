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

  const request = {
    profiles: ["CC_APPLICATION"],
    min_band: "MODERATE",
    stage: "MAX",
    impact: "ANY",
    layer: null,
    benchmark: "FULL_CATALOGUE",
    match_count: null,
  };
  const query = (profiles, minimum, k = null) =>
    ipc("discover_mechanical_impact", {
      request: { ...request, profiles, min_band: minimum, match_count: k },
    });
  const weights = {
    NONE: 0,
    MINOR: 1,
    MODERATE: 2,
    HIGH: 3,
    VERY_HIGH: 4,
    EXCEPTIONAL: 5,
  };
  const cases = [];
  for (const [minimum, count] of [
    ["MODERATE", 32],
    ["HIGH", 18],
    ["VERY_HIGH", 7],
    ["MINOR", 47],
  ]) {
    const r = await query(["CC_APPLICATION"], minimum);
    assert.equal(r.total, count);
    assert.ok(
      r.cards.every(
        (c) =>
          c.fulfillment.met === 1 &&
          c.fulfillment.requirements[0].minimum === minimum,
      ),
    );
    assert.ok(
      r.cards.every(
        (c, i) =>
          !i ||
          weights[r.cards[i - 1].fulfillment.requirements[0].band] >=
            weights[c.fulfillment.requirements[0].band],
      ),
    );
    cases.push({ profile: "CC_APPLICATION", minimum, total: r.total });
  }
  assert.equal((await query(["CC_BOOST"], "VERY_HIGH")).total, 0);
  const tank = await query(["TANKING"], "VERY_HIGH");
  const damage = await query(["DAMAGE"], "VERY_HIGH");
  const app = await query(["CC_APPLICATION"], "VERY_HIGH");
  const mixed = await query(["DAMAGE", "CC_APPLICATION"], "VERY_HIGH");
  assert.ok(
    mixed.cards.every(
      (c) =>
        c.fulfillment.met === 2 &&
        c.fulfillment.requirements.every(
          (r) => r.minimum === "VERY_HIGH" && weights[r.band] >= 4,
        ),
    ),
  );
  assert.ok(
    mixed.cards.every(
      (c) =>
        app.cards.some((a) => a.entity.id === c.entity.id) &&
        damage.cards.some((a) => a.entity.id === c.entity.id),
    ),
  );
  const any = await query(["DAMAGE", "CC_APPLICATION"], "VERY_HIGH", 1);
  assert.ok(
    any.cards.every(
      (c) => c.fulfillment.met >= 1 && c.fulfillment.present === 2,
    ),
  );
  await page
    .getByRole("button", { name: "Guided Discovery", exact: true })
    .click();
  const surface = page.locator(".mechanical-content section.discovery").first();
  const waitCount = async (count) => {
    await expect(surface.locator("p.count")).toHaveText(
      `${count} matches / 81 evaluated Ninjas`,
      { timeout: 90000 },
    );
    await expect(
      surface.getByText("Evaluating mechanical contexts…", { exact: true }),
    ).toHaveCount(0, { timeout: 90000 });
  };
  await surface
    .getByRole("button", { name: "Very high or better", exact: true })
    .click();
  await waitCount(tank.total);
  const originalColor = await page
    .locator(".discovery-band-legend .gd-band-exceptional")
    .evaluate((el) => ({
      color: getComputedStyle(el).color,
      background: getComputedStyle(el).backgroundColor,
      border: getComputedStyle(el).borderColor,
    }));
  await surface
    .getByRole("checkbox", { name: "CC Application", exact: true })
    .check();
  await surface
    .getByRole("checkbox", { name: "Tanking", exact: true })
    .uncheck();
  await waitCount(7);
  await expect(
    surface.getByText("Minimums by profile", { exact: true }),
  ).toHaveCount(0);
  await expect(
    surface.getByRole("button", { name: "Very high or better", exact: true }),
  ).toHaveAttribute("aria-pressed", "true");
  await expect(
    surface.getByRole("button", { name: "Self", exact: true }),
  ).toBeEnabled();
  const cardBadge = surface
    .locator(".mechanical-cc-assessment .gd-band-exceptional")
    .first();
  await expect(cardBadge).toHaveText("Exceptional");
  assert.deepEqual(
    await cardBadge.evaluate((el) => ({
      color: getComputedStyle(el).color,
      background: getComputedStyle(el).backgroundColor,
      border: getComputedStyle(el).borderColor,
    })),
    originalColor,
  );
  await page.screenshot({
    path: join(profile, "diagnostic", "common-minimum-very-high-en.png"),
  });
  await surface
    .getByRole("button", { name: "Why? Baryon Naruto", exact: true })
    .click();
  const panel = page.getByRole("article", {
    name: "Mechanical Why Baryon Naruto",
    exact: true,
  });
  await expect(
    panel.locator(".mechanical-cc-assessment .gd-band-very_high").first(),
  ).toHaveText("Very high", { timeout: 30000 });
  const legendVH = page.locator(".discovery-band-legend .gd-band-very_high");
  assert.equal(
    await legendVH.evaluate((el) => getComputedStyle(el).color),
    await panel
      .locator(".gd-band-very_high")
      .first()
      .evaluate((el) => getComputedStyle(el).color),
  );
  await page.getByRole("button", { name: "Español", exact: true }).click();
  await expect(
    surface.getByRole("checkbox", { name: "Aplicación de CC", exact: true }),
  ).toBeVisible();
  await page.screenshot({
    path: join(profile, "diagnostic", "common-minimum-very-high-es.png"),
  });
  await english.click();
  await surface
    .getByRole("checkbox", { name: "CC Boost", exact: true })
    .check();
  await surface
    .getByRole("checkbox", { name: "CC Application", exact: true })
    .uncheck();
  await waitCount(0);
  await surface
    .getByRole("checkbox", { name: "CC Application", exact: true })
    .check();
  await surface
    .getByRole("checkbox", { name: "CC Boost", exact: true })
    .uncheck();
  await surface.getByRole("checkbox", { name: "Damage", exact: true }).check();
  await waitCount(mixed.total);
  await surface.getByLabel("Match", { exact: true }).selectOption("1");
  await waitCount(any.total);
  await surface
    .getByRole("checkbox", { name: "Damage", exact: true })
    .uncheck();
  await waitCount(7);
  await surface
    .getByRole("button", { name: "Moderate or better", exact: true })
    .click();
  await waitCount(32);
  await surface
    .getByRole("button", { name: "High or better", exact: true })
    .click();
  await waitCount(18);
  await surface
    .getByRole("button", { name: "Minor or better", exact: true })
    .click();
  await waitCount(47);
  assert.equal(hash(await readFile(db)), before, "Review changed catalogue");
  const result = {
    ok: true,
    cases,
    tanking_very_high: tank.total,
    boost_very_high: 0,
    mixed_all: mixed.cards.map((c) => c.entity.name),
    mixed_k1: any.total,
    ui_minimum_cases_passed: true,
    request_overrides_checked_by: "frontend focused tests",
    executable_sha256: marker.executable_sha256,
    database_sha256: before,
    paths,
  };
  await writeFile(
    join(profile, "diagnostic", "common-minimum-verification.json"),
    JSON.stringify(result, null, 2),
  );
  console.log(JSON.stringify(result, null, 2));
} finally {
  await browser?.close();
  if (child.exitCode === null) {
    const ended = once(child, "exit");
    child.kill();
    await ended;
  }
  await writeFile(
    join(profile, "diagnostic", "common-minimum-smoke.log"),
    output,
  );
}
