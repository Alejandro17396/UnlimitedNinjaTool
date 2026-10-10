// Real Tauri/WebView2 verification of custom status authoring, help and persistence.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { createServer } from "node:net";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { chromium, expect } from "@playwright/test";
const root = resolve(import.meta.dirname, "..");
const executable =
  process.env.UNLIMITED_NINJA_SMOKE_DEBUG_EXECUTABLE ||
  join(root, "target/debug/unlimited-ninja-desktop.exe");
await mkdir(join(root, "target"), { recursive: true });
const suite = await mkdtemp(join(root, "target/statuses-desktop-"));
console.log(`Status desktop evidence: ${suite}`);
async function start(directory, name, extraEnv = {}) {
  const listener = createServer();
  listener.listen(0, "127.0.0.1");
  await once(listener, "listening");
  const port = listener.address().port;
  await new Promise((resolve) => listener.close(resolve));
  const child = spawn(executable, [], {
    cwd: suite,
    stdio: ["ignore", "pipe", "pipe"],
    env: {
      ...process.env,
      UNLIMITED_NINJA_TEST_DATA_DIR: directory,
      WEBVIEW2_USER_DATA_FOLDER: join(suite, `webview-${name}`),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1`,
      ...extraEnv,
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
  const endpoint = `http://127.0.0.1:${port}`;
  let browser;
  try {
    let ready = false;
    const deadline = Date.now() + 60_000;
    while (Date.now() < deadline) {
      if (spawnError) throw spawnError;
      if (child.exitCode !== null) throw new Error(`Desktop exited: ${output}`);
      try {
        ready = (
          await fetch(`${endpoint}/json/version`, {
            signal: AbortSignal.timeout(500),
          })
        ).ok;
      } catch {
        /* starting */
      }
      if (ready) break;
      await delay(200);
    }
    if (!ready) throw new Error(`WebView2 CDP did not start: ${output}`);
    browser = await chromium.connectOverCDP(endpoint);
    const context = browser.contexts()[0];
    const page = context.pages()[0] ?? (await context.waitForEvent("page"));
    await page.waitForURL(/tauri\.localhost/, {
      waitUntil: "domcontentloaded",
      timeout: 60_000,
    });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    return {
      page,
      errors,
      async close() {
        await page.screenshot({
          path: join(suite, `${name}.png`),
          fullPage: false,
        });
        await browser.close();
        if (child.exitCode === null) {
          const exit = once(child, "exit");
          child.kill();
          await exit;
        }
        await writeFile(join(suite, `${name}.log`), output);
      },
    };
  } catch (e) {
    await browser?.close();
    if (child.exitCode === null) child.kill();
    throw e;
  }
}

const invoke = (page, command, args = {}) =>
  page.evaluate(
    ({ command, args }) => window.__TAURI_INTERNALS__.invoke(command, args),
    { command, args },
  );

test(
  "custom states: UI authoring, native icons, content references, help, restart and restore",
  { timeout: 240_000 },
  async () => {
    const data = join(suite, "profile");
    const pick = join(suite, "pick.txt");
    await writeFile(
      pick,
      join(
        root,
        "frontend/src/status-help/icons/stun-documented-1074299066638417930.png",
      ),
    );
    let app = await start(data, "statuses", {
      UNLIMITED_NINJA_TEST_PICK_FILE: pick,
    });
    try {
      let page = app.page;
      await page.setViewportSize({ width: 1280, height: 900 });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const userDataBefore = await readFile(join(data, "user-data.sqlite"));
      await page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Enable data editing", exact: true })
        .click();
      await page
        .getByRole("button", {
          name: "I understand, enable data editing",
          exact: true,
        })
        .click();
      await page.getByRole("tab", { name: "Statuses", exact: true }).click();
      await page
        .getByRole("button", { name: "New status", exact: true })
        .click();
      await page.getByLabel("Status name", { exact: true }).fill("Stormveil");
      await page
        .getByLabel("Status ID", { exact: true })
        .fill("status:custom_stormveil");
      await page
        .getByLabel("Description", { exact: true })
        .fill("Reduces Speed and Damage Rate by {value}%.");
      await page.getByLabel("Default strength (%)", { exact: true }).fill("30");
      await page
        .getByLabel("Aliases (one per line)", { exact: true })
        .fill("Storm Veil");
      await page
        .getByRole("button", { name: "Choose icon…", exact: true })
        .click();
      const preview = page.getByRole("complementary", { name: "Help preview" });
      await expect(preview).toContainText("by 30%");
      await expect(preview.locator("img")).toBeVisible();
      await expect
        .poll(() => preview.locator("img").evaluate((img) => img.naturalWidth))
        .toBeGreaterThan(0);
      await page.screenshot({ path: join(suite, "status-draft.png") });
      await page
        .getByRole("button", { name: "Validate status", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Apply status", exact: true })
        .click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Apply status", exact: true })
        .click();
      await expect(page.getByTestId("write-success")).toBeVisible();
      const statusBackup = (await invoke(page, "list_catalogue_backups")).find(
        (b) => b.reason === "create",
      ).file_name;
      const list = await invoke(page, "list_game_data_statuses");
      const status = list.find((s) => s.id === "status:custom_stormveil");
      assert.ok(status.icon);
      assert.equal(status.default_magnitude, 30);
      assert.deepEqual(
        await readFile(join(data, "assets", status.icon.relative_path)),
        await readFile(
          join(
            root,
            "frontend/src/status-help/icons/stun-documented-1074299066638417930.png",
          ),
        ),
      );
      const created = [];
      for (const [kind, name, magnitude] of [
        ["ninja_definition", "Storm Ninja", null],
        ["equipment_set_definition", "Storm Equipment", 45],
        ["accessory_set_definition", "Storm Accessories", 20],
      ]) {
        const draft = await invoke(page, "new_game_data_draft", { kind });
        const doc = JSON.parse(draft.document);
        doc.name = name;
        const action = {
          type: "APPLY_STATUS",
          status_id: status.id,
          duration_rounds: 2,
          ...(magnitude === null ? {} : { magnitude }),
        };
        const effect = {
          id: `effect:custom:${name.toLowerCase().replaceAll(" ", "_")}`,
          trigger: "ON_SKILL",
          resolution_timing: "IMMEDIATE",
          lifetime: { type: "TIMED", duration_rounds: 2 },
          target: { side: "ENEMY", selection: "ALL" },
          conditions: [],
          actions: [action],
          calculation_support: "NONE",
          source_text: `Applies Storm Veil${magnitude === null ? "" : ` (${magnitude}%)`} for 2 rounds.`,
        };
        const bonus = {
          effects: [effect],
          original_text: {
            text: effect.source_text,
            language: "en",
            provenance: "User-entered desktop smoke fixture",
          },
        };
        if (kind === "ninja_definition") {
          doc.talent.effects = bonus.effects;
          doc.talent.original_text = bonus.original_text;
        } else if (kind === "equipment_set_definition")
          doc.set_bonuses = [{ required_pieces: 2, stage: "BASE", ...bonus }];
        else Object.assign(doc.pair_bonuses[0], bonus);
        draft.document = JSON.stringify(doc);
        const evaluation = await invoke(page, "evaluate_game_data_draft", {
          draft,
        });
        assert.notEqual(
          evaluation.status,
          "INVALID",
          JSON.stringify(evaluation.issues),
        );
        const written = await invoke(page, "apply_game_data_draft", {
          draft,
          confirmWarnings: true,
        });
        assert.ok(written.outcome, JSON.stringify(written.refusal));
        created.push({ id: doc.id, name });
      }
      const refs = await invoke(page, "game_data_status_references", {
        id: status.id,
      });
      assert.equal(refs.length, 3);
      const rev = await invoke(page, "get_catalogue_revision");
      const denied = await invoke(page, "delete_game_data_status", {
        id: status.id,
        expectedRevision: rev.revision,
      });
      assert.equal(denied.refusal.code, "DELETE_REFERENCED");
      assert.equal(
        (await invoke(page, "get_catalogue_revision")).revision,
        rev.revision,
      );
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userDataBefore,
      );
      assert.deepEqual(app.errors, []);
      await app.close();
      app = await start(data, "statuses", {
        UNLIMITED_NINJA_TEST_PICK_FILE: pick,
      });
      page = app.page;
      await page.getByRole("searchbox").fill("Storm Ninja");
      await page
        .locator(".entity-list")
        .getByRole("button", { name: /Storm Ninja/ })
        .click();
      await page
        .getByRole("button", { name: "Storm Veil", exact: true })
        .hover();
      await expect(page.getByRole("tooltip")).toContainText("by 30%");
      await expect(page.getByRole("tooltip").locator("img")).toBeVisible();
      await page.screenshot({
        path: join(suite, "status-library-tooltip.png"),
      });
      await page
        .getByRole("tab", { name: "Structured Effects", exact: true })
        .click();
      await page.getByRole("button", { name: /Stormveil/i }).hover();
      await expect(page.getByRole("tooltip")).toContainText("by 30%");
      await page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await page.getByRole("tab", { name: "Statuses", exact: true }).click();
      await page.getByRole("button", { name: /Stormveil/ }).click();
      await page
        .getByRole("button", { name: "Edit status", exact: true })
        .click();
      await page.getByLabel("Default strength (%)", { exact: true }).fill("40");
      await page
        .getByRole("button", { name: "Validate status", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Apply status", exact: true })
        .click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Apply status", exact: true })
        .click();
      await expect(page.getByTestId("write-success")).toBeVisible();
      if (
        await page.getByRole("button", { name: "Español", exact: true }).count()
      ) {
        await page
          .getByRole("button", { name: "Español", exact: true })
          .click();
        await expect(
          page.getByRole("tab", { name: "Estados", exact: true }),
        ).toBeVisible();
        await page.screenshot({ path: join(suite, "status-manager-es.png") });
        await page
          .getByRole("button", { name: "English", exact: true })
          .click();
      }
      await page
        .locator(".sidebar nav")
        .getByRole("button", { name: /Ninjas/ })
        .click();
      await page.getByRole("searchbox").fill("Storm Ninja");
      await page
        .locator(".entity-list")
        .getByRole("button", { name: /Storm Ninja/ })
        .click();
      await page
        .getByRole("button", { name: "Storm Veil", exact: true })
        .hover();
      await expect(page.getByRole("tooltip")).toContainText("by 40%");
      for (const [category, name, magnitude] of [
        ["Equipment", "Storm Equipment", 45],
        ["Accessories", "Storm Accessories", 20],
      ]) {
        await page
          .locator(".sidebar nav")
          .getByRole("button", { name: new RegExp(category) })
          .click();
        await page.getByRole("searchbox").fill(name);
        await page
          .locator(".entity-list")
          .getByRole("button", { name: new RegExp(name) })
          .click();
        await page
          .getByRole("tab", { name: "Structured Effects", exact: true })
          .click();
        await page.getByRole("button", { name: /Stormveil/i }).hover();
        await expect(page.getByRole("tooltip")).toContainText(
          `by ${magnitude}%`,
        );
        await expect
          .poll(() =>
            page
              .getByRole("tooltip")
              .locator("img")
              .evaluate((img) => img.naturalWidth),
          )
          .toBeGreaterThan(0);
        await page.screenshot({
          path: join(suite, `status-${category.toLowerCase()}-tooltip.png`),
        });
      }
      const restored = await invoke(page, "restore_catalogue_backup", {
        fileName: statusBackup,
        expectedRevision: (await invoke(page, "get_catalogue_revision"))
          .revision,
      });
      assert.ok(restored.outcome, JSON.stringify(restored));
      await app.close();
      app = await start(data, "statuses");
      page = app.page;
      assert.equal(
        (await invoke(page, "list_game_data_statuses")).filter((s) => s.custom)
          .length,
        0,
      );
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userDataBefore,
      );
      assert.deepEqual(app.errors, []);
      await writeFile(
        join(suite, "verification.json"),
        JSON.stringify(
          {
            status,
            refs,
            created,
            backup: statusBackup,
            restoreRevision: restored.outcome.revision,
            userDataUnchanged: true,
          },
          null,
          2,
        ),
      );
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);
