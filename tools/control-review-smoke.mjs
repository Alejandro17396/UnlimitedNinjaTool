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
      ({ command, args }) => window.__TAURI_INTERNALS__.invoke(command, args),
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
  const expected = JSON.parse(
    await readFile(
      join(profile, "diagnostic", "control", "control-diagnostic.json"),
      "utf8",
    ),
  );
  const results = [];
  for (const reference of expected) {
    const actual = await ipc("discover_strategic_profiles", {
      request: {
        profiles: ["CONTROL"],
        kind: "NINJA",
        stage: reference.stage,
        control: { order: "NAME" },
      },
    });
    assert.equal(actual.evaluated, 81);
    assert.deepEqual(
      actual.results.map((c) => [
        c.entity.id,
        c.stage,
        c.control.units,
        c.control.applications.map((a) => [
          a.status_id,
          a.attempt,
          a.target,
          a.duration_rounds,
        ]),
      ]),
      reference.results.map((c) => [
        c.entity.id,
        c.stage,
        c.control.units,
        c.control.applications.map((a) => [
          a.status_id,
          a.attempt,
          a.target,
          a.duration_rounds,
        ]),
      ]),
    );
    assert.equal(
      actual.results.flatMap((c) => c.control.applications).length,
      93,
    );
    results.push({
      stage: actual.stage,
      results: actual.results.length,
      applications: 93,
    });
  }
  await page
    .getByRole("button", { name: "Guided Discovery", exact: true })
    .click();
  await page
    .locator(".discovery-navigation")
    .getByRole("button", { name: "Control", exact: true })
    .click();
  await expect(page.getByLabel("Control function")).toBeVisible();
  await page.getByRole("radio", { name: "Base", exact: true }).click();
  await page.getByLabel("Control function").selectOption("DEALER");
  const base = expected[0];
  for (const name of [
    "Shikamaru Nara",
    "Mitarashi Anko",
    "Baryon Naruto",
    "Kamado Nezuko",
    "Hotaru",
    "Terumi Mei",
    "Kurotsuchi",
    "Daiguren Toshiro",
  ]) {
    await page.getByLabel("Find a Control candidate").fill(name);
    const card = page.locator(".gd-card").filter({
      has: page.locator(".gd-card-title strong", { hasText: name }),
    });
    await expect(card).toHaveCount(1);
    await expect(card).toContainText("CC Dealer");
    await card
      .getByRole("button", { name: `Why is ${name} listed?`, exact: true })
      .click();
    const panel = page.locator(".gd-why-panel");
    await expect(
      panel.getByRole("heading", { name, exact: true }),
    ).toBeVisible();
    await expect(
      panel.getByRole("heading", { name: "Opening viability", exact: true }),
    ).toBeVisible();
    for (const a of base.results.find((c) => c.entity.name === name).control
      .applications) {
      await expect(panel).toContainText(a.status_name);
      if (a.attempt.application.type === "RATE_BASED")
        await expect(panel).toContainText(
          `base ${a.attempt.application.base_points} points`,
        );
    }
    if (name === "Hotaru")
      await expect(panel).toContainText(
        "35% chance of this attempt per skill use; applied once",
      );
    if (
      name === "Baryon Naruto" ||
      name === "Terumi Mei" ||
      name === "Kurotsuchi"
    )
      await expect(panel).toContainText("One OR alternative per use");
    if (name === "Daiguren Toshiro")
      await expect(panel).toContainText("ASSAULTER: remains a real dealer");
    await page.screenshot({
      path: join(
        profile,
        "diagnostic",
        `control-${name.replaceAll(" ", "-")}.png`,
      ),
    });
  }
  await page.getByLabel("Find a Control candidate").fill("Kamado Nezuko");
  await page.getByLabel("Control function").selectOption("ALL");
  await page.getByText("Pairing and state filters", { exact: true }).click();
  await page
    .getByLabel("Potential pairing with dealer")
    .selectOption(
      base.results.find((c) => c.entity.name === "Hotaru").entity.id,
    );
  await page.getByLabel("Dealer chakra nature").selectOption("WATER");
  const nezu = page.locator(".gd-card").filter({
    has: page.locator(".gd-card-title strong", { hasText: "Kamado Nezuko" }),
  });
  await expect(nezu).toContainText("does not boost DIRECT");
  await nezu
    .getByRole("button", { name: "Why is Kamado Nezuko listed?", exact: true })
    .click();
  await expect(page.locator(".gd-why-panel")).toContainText(
    "DIRECT-only dealer",
  );
  const spanish = page.getByRole("button", { name: "Español", exact: true });
  if (await spanish.count()) {
    await spanish.click();
    await expect(page.getByLabel("Función de Control")).toBeVisible();
    await expect(page.locator(".gd-why-panel")).toContainText(
      "aplicador solo DIRECT",
    );
    await expect(page.locator(".gd-why-panel")).toContainText(
      "Viabilidad de apertura",
    );
    await english.click();
  }
  assert.equal(
    hash(await readFile(db)),
    before,
    "Read-only review changed catalogue",
  );
  await writeFile(
    join(profile, "diagnostic", "control-desktop-verification.json"),
    JSON.stringify(
      {
        ok: true,
        paths,
        results,
        ui_cases: 8,
        english_spanish: true,
        executable_sha256: marker.executable_sha256,
        database_sha256: before,
      },
      null,
      2,
    ),
  );
  console.log(
    JSON.stringify({ ok: true, profile, results, ui_cases: 8 }, null, 2),
  );
} finally {
  await browser?.close();
  if (child.exitCode === null) {
    const exited = once(child, "exit");
    child.kill();
    await exited;
  }
  await writeFile(
    join(profile, "diagnostic", "control-desktop-smoke.log"),
    output,
  );
}
