// Review tooling only: verify the actual mechanical-review binary against the Rust diagnosis.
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
assert.equal(dirname(profile), join(workspace, "target", "cc-manual-review"));
const marker = JSON.parse(
  await readFile(join(profile, "review-profile.json"), "utf8"),
);
assert.equal(marker.kind, "CC_HITO_A_ISOLATED_REVIEW");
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
  const results = [];
  for (const ninja of diagnosis.ninjas) {
    for (const query of ninja.queries) {
      const actual = ccIn(
        await ipc("explain_strategic_profile", {
          request: {
            id: ninja.entity_id,
            stage: query.query_stage === "BASE" ? "BASE" : null,
            tier: "POTENTIAL",
            lens: null,
            reference_stage: null,
          },
        }),
      );
      const expected = ccIn(query.applications.map((cc) => ({ cc })));
      assert.deepEqual(
        [...actual].sort(),
        [...expected].sort(),
        `${ninja.ninja} ${query.query_stage}`,
      );
    }
    const detail = await ipc("get_ninja", { id: ninja.entity_id });
    const rows = detail.player.effects.filter((e) => e.cc_attempt);
    assert.equal(rows.length, ninja.queries[0].applications.length);
    await page.getByRole("searchbox").fill(ninja.ninja);
    await page
      .locator(".entity-list")
      .getByRole("button", { name: new RegExp(ninja.ninja) })
      .click();
    await expect(
      page
        .locator(".detail-pane")
        .getByRole("heading", { name: ninja.ninja, exact: true }),
    ).toBeVisible();
    await page
      .getByRole("tab", { name: "Structured Effects", exact: true })
      .click();
    await page
      .locator(".detail-pane")
      .getByText("Columns", { exact: true })
      .click();
    for (const name of ["Chance", "Duration", "Condition"]) {
      await page
        .locator(".detail-pane")
        .getByRole("checkbox", { name, exact: true })
        .check();
    }
    await page
      .locator(".detail-pane")
      .getByRole("combobox", { name: "Rows per page", exact: true })
      .selectOption("50");
    for (const row of rows) {
      await expect(page.locator(".detail-pane")).toContainText(row.chance);
      await expect(page.locator(".detail-pane")).toContainText(row.effect);
    }
    const spanish = page.getByRole("button", { name: "Español", exact: true });
    if (ninja.ninja === "Hotaru" && (await spanish.count())) {
      await spanish.click();
      await expect(page.locator(".detail-pane")).toContainText(
        "Aplicación directa · 35% de probabilidad de un intento adicional por uso de la habilidad",
      );
      await english.click();
    }
    await page.screenshot({
      path: join(
        profile,
        "diagnostic",
        `${ninja.ninja.replaceAll(" ", "-")}.png`,
      ),
    });
    results.push({
      ninja: ninja.ninja,
      base: ninja.queries[0].applications.length,
      max: ninja.queries[1].applications.length,
      ui_cc_rows: rows.length,
    });
  }
  assert.equal(
    hash(await readFile(db)),
    before,
    "Desktop reading changed the catalogue",
  );
  await writeFile(
    join(profile, "diagnostic", "desktop-verification.json"),
    JSON.stringify(
      {
        paths,
        executable_sha256: marker.executable_sha256,
        database_sha256: before,
        results,
      },
      null,
      2,
    ),
  );
  console.log(JSON.stringify({ ok: true, profile, results }, null, 2));
} finally {
  await browser?.close();
  if (child.exitCode === null) {
    const exited = once(child, "exit");
    child.kill();
    await exited;
  }
  await writeFile(join(profile, "diagnostic", "desktop-smoke.log"), output);
}
