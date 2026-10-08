// Opt-in Windows UI regression: real Tauri/WebView2/IPC, isolated Intake catalogue, no mocked engine.
// Build first, then: node --test tools/ninja-generator-ui-smoke.mjs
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

test(
  "Ninja Generator scrolls every level, keeps fixed shell and pages session results",
  {
    skip: process.platform !== "win32",
    timeout: 420_000,
  },
  async () => {
    await mkdir(join(root, "target"), { recursive: true });
    const suite = await mkdtemp(join(root, "target/ninja-ui-"));
    const listener = createServer();
    listener.listen(0, "127.0.0.1");
    await once(listener, "listening");
    const port = listener.address().port;
    await new Promise((r) => listener.close(r));
    const data = join(suite, "profile");
    const child = spawn(
      process.env.UNLIMITED_NINJA_TEST_EXE ??
        join(root, "target/debug/unlimited-ninja-desktop.exe"),
      [
        "--catalogue-package",
        join(root, "data/intake/package"),
        "--catalogue-report",
        join(suite, "installation.json"),
      ],
      {
        cwd: root,
        // This opt-in visual test needs the GUI window visible for WebView2 initialization.
        windowsHide: false,
        stdio: ["ignore", "pipe", "pipe"],
        env: {
          ...process.env,
          UNLIMITED_NINJA_TEST_DATA_DIR: data,
          WEBVIEW2_USER_DATA_FOLDER: join(suite, "webview"),
          WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1`,
        },
      },
    );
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
    try {
      const endpoint = `http://127.0.0.1:${port}`;
      const deadline = Date.now() + 60_000;
      let ready = false;
      while (!ready && Date.now() < deadline) {
        if (spawnError) throw spawnError;
        if (child.exitCode !== null) throw new Error(`App exited: ${output}`);
        try {
          ready = (
            await fetch(`${endpoint}/json/version`, {
              signal: AbortSignal.timeout(500),
            })
          ).ok;
        } catch {
          /* WebView starting */
        }
        if (!ready) await delay(200);
      }
      assert.ok(ready, `WebView2 startup: ${output}`);
      browser = await chromium.connectOverCDP(endpoint);
      const context = browser.contexts()[0];
      const page = context.pages()[0] ?? (await context.waitForEvent("page"));
      await page.waitForURL(/tauri\.localhost/, {
        waitUntil: "domcontentloaded",
        timeout: 120_000,
      });
      const errors = [];
      page.on("pageerror", (e) => errors.push(e.message));
      await page
        .getByRole("button", { name: "Ninja Generator", exact: true })
        .click();
      const pane = page.locator(".ninja-generator");

      async function verifyScroll(label) {
        await pane.evaluate((el) => {
          el.scrollTop = 0;
        });
        const before = await page.evaluate(() => {
          const el = document.querySelector(".ninja-generator");
          return {
            client: el.clientHeight,
            content: el.scrollHeight,
            overflow: getComputedStyle(el).overflowY,
            topbar: document.querySelector(".topbar").getBoundingClientRect()
              .top,
            sidebar: document.querySelector(".sidebar").getBoundingClientRect()
              .top,
          };
        });
        assert.equal(before.overflow, "auto", label);
        assert.ok(
          before.content > before.client,
          `${label} must exceed viewport: ${JSON.stringify(before)}`,
        );
        await pane.hover({ position: { x: 80, y: 140 } });
        await page.mouse.wheel(0, 700);
        await expect
          .poll(() => pane.evaluate((el) => el.scrollTop))
          .toBeGreaterThan(0);
        const after = await page.evaluate(() => ({
          topbar: document.querySelector(".topbar").getBoundingClientRect().top,
          sidebar: document.querySelector(".sidebar").getBoundingClientRect()
            .top,
        }));
        assert.equal(after.topbar, before.topbar, label);
        assert.equal(after.sidebar, before.sidebar, label);
        await pane.evaluate((el) => {
          el.scrollTop = 0;
        });
      }

      // A short viewport guarantees meaningful overflow even for a single Family.
      await page.setViewportSize({ width: 1280, height: 420 });
      await expect(
        page.getByRole("combobox", { name: "Ninja role" }),
      ).toBeVisible();
      await verifyScroll("query open before Generate");
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("button", { name: "Generate complete builds" })
        .click();
      await expect(page.locator(".ng-search-progress")).toContainText(
        "Search complete",
        { timeout: 120_000 },
      );
      const pager = page.getByRole("navigation", {
        name: "Ninja Results pages",
      });
      await expect(pager).toContainText("Page 1 of", { timeout: 60_000 });
      const candidates = await pane
        .locator("p")
        .filter({ hasText: /candidate Ninjas ·/ })
        .textContent();
      assert.ok(Number.parseInt(candidates) >= 30, candidates);
      await expect(page.locator(".ng-ninja")).toHaveCount(10);
      await verifyScroll("query collapsed and Ninja Results");
      await page.getByText("Query and scopes", { exact: true }).click();
      await verifyScroll("query reopened with results");
      await page.getByText("Query and scopes", { exact: true }).click();

      await page.setViewportSize({ width: 1920, height: 900 });
      const tops = await page
        .locator(".ng-ninja")
        .evaluateAll((cards) =>
          cards.map((c) => Math.round(c.getBoundingClientRect().top)),
        );
      assert.equal(
        new Set(tops).size,
        2,
        "ten cards make two rows at wide app width",
      );
      assert.equal(new Set(tops.slice(0, 5)).size, 1);
      await page.screenshot({ path: join(suite, "ninja-results.png") });
      await pager.getByRole("button", { name: "Next", exact: true }).click();
      await expect(pager).toContainText("Page 2 of");
      const names = await page.locator(".ng-ninja h3").allTextContents();
      await page
        .locator(".ng-ninja")
        .first()
        .getByRole("button", { name: "View families" })
        .click();
      await expect(page.locator(".ng-family")).not.toHaveCount(0);
      await page.setViewportSize({ width: 1280, height: 420 });
      await verifyScroll("Family detail");
      await page
        .getByRole("button", { name: "Ninja Results", exact: true })
        .click();
      await expect(pager).toContainText("Page 2 of");
      assert.deepEqual(
        await page.locator(".ng-ninja h3").allTextContents(),
        names,
      );
      await page
        .locator(".ng-ninja")
        .first()
        .getByRole("button", { name: "View families" })
        .click();
      await page
        .getByRole("button", { name: "Explore Combined Profiles" })
        .first()
        .click();
      await expect(page.locator(".ng-profile")).not.toHaveCount(0, {
        timeout: 60_000,
      });
      await verifyScroll("Combined Profiles");
      await page
        .getByRole("button", { name: "Request Concrete Builds" })
        .first()
        .click();
      await expect(page.locator(".ng-concrete")).not.toHaveCount(0);
      await verifyScroll("Concrete Builds");
      await expect(page.locator(".ng-concrete")).toHaveCount(6);
      const firstBuild = page.locator(".ng-concrete").first();
      await expect(firstBuild.locator(".ng-equipment-pieces img")).toHaveCount(
        6,
      );
      await expect(firstBuild.locator(".ng-accessory-pieces img")).toHaveCount(
        8,
      );
      // Exact selection -> manifest asset/stage matching is covered by application + component
      // tests; here all 84 real catalogue images must load in WebView2 without placeholders.
      for (const card of await page.locator(".ng-concrete").all()) {
        await expect(card.locator(".ng-equipment-pieces img")).toHaveCount(6);
        await expect(card.locator(".ng-accessory-pieces img")).toHaveCount(8);
        for (const tile of await card.locator(".ng-piece-tile").all()) {
          const source = await tile.locator("img").getAttribute("src");
          assert.ok(source.includes("catalogue-asset"));
          await expect(tile.locator(".tag")).toHaveText(
            /^(BASE|R\d+|UNSPECIFIED)$/,
          );
          await expect
            .poll(
              () =>
                tile
                  .locator("img")
                  .evaluate((img) => img.complete && img.naturalWidth > 0),
              { timeout: 60_000, message: `Catalogue image loaded: ${source}` },
            )
            .toBe(true);
        }
      }
      await page.setViewportSize({ width: 1920, height: 1100 });
      await firstBuild.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "concrete-builds.png") });
      const equipmentTile = firstBuild
        .locator(".ng-equipment-pieces .preview-trigger")
        .first();
      await equipmentTile.hover();
      const equipmentLabel = await equipmentTile.getAttribute("aria-label");
      await expect(
        page.getByRole("region", { name: equipmentLabel }),
      ).toContainText("CURRENT LOADOUT");
      await page.screenshot({ path: join(suite, "equipment-hover.png") });
      await page.keyboard.press("Escape");
      const accessoryTile = firstBuild
        .locator(".ng-accessory-pieces .preview-trigger")
        .first();
      await accessoryTile.hover();
      const accessoryLabel = await accessoryTile.getAttribute("aria-label");
      await expect(
        page.getByRole("region", { name: accessoryLabel }),
      ).toContainText("CURRENT LOADOUT");
      await page.screenshot({ path: join(suite, "accessory-hover.png") });
      await page.keyboard.press("Escape");
      await page.setViewportSize({ width: 1280, height: 420 });
      await firstBuild
        .getByRole("button", { name: "Inspect build", exact: true })
        .scrollIntoViewIfNeeded();
      const concretePosition = await pane.evaluate((el) => el.scrollTop);
      const retainedImage = await firstBuild
        .locator("img")
        .first()
        .elementHandle();
      await page
        .getByRole("button", { name: "Inspect build", exact: true })
        .first()
        .click();
      const inspector = firstBuild.getByRole("region", {
        name: "Concrete Build 1 inspector",
      });
      await expect(inspector).toBeAttached();
      assert.equal(
        await pane.evaluate((el) => el.scrollTop),
        concretePosition,
        "opening inspector retains concrete position",
      );
      await expect(page.locator(".ng-concrete")).toHaveCount(6);
      await expect(page.locator(".ng-concrete img")).toHaveCount(84);
      assert.ok(
        await retainedImage.evaluate((el) => el.isConnected),
        "inspection keeps the same piece elements mounted",
      );
      await page.setViewportSize({ width: 1920, height: 1100 });
      await equipmentTile.hover();
      await expect(
        page.getByRole("region", { name: equipmentLabel }),
      ).toContainText("CURRENT LOADOUT");
      await page.keyboard.press("Escape");
      await accessoryTile.hover();
      await expect(
        page.getByRole("region", { name: accessoryLabel }),
      ).toContainText("CURRENT LOADOUT");
      await page.keyboard.press("Escape");
      await firstBuild.evaluate((el) => el.scrollIntoView({ block: "start" }));
      await page.screenshot({ path: join(suite, "concrete-inspector.png") });
      await page.setViewportSize({ width: 1280, height: 420 });
      await verifyScroll("read-only inspector");
      await page
        .getByRole("button", { name: "Close inspector", exact: true })
        .click();
      await expect(firstBuild).toBeVisible();
      assert.equal(
        await pane.evaluate((el) => el.scrollTop),
        concretePosition,
        "closing inspector restores exact concrete position",
      );
      await expect(page.locator(".ng-concrete")).toHaveCount(6);
      await expect(page.locator(".ng-pagination")).toContainText("Page 1");
      await page.setViewportSize({ width: 1280, height: 850 });
      await page
        .getByRole("button", { name: "Ninja Results", exact: true })
        .click();
      await page.getByText("Query and scopes", { exact: true }).click();
      await page.locator(".ng-query").scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "query-layout.png") });

      // Original CC 250 / Attack 50 / Weaken 40 reproduction through the real form and IPC.
      await page.setViewportSize({ width: 1920, height: 1100 });
      const awakening = page.getByRole("group", {
        name: "Awakening",
        exact: true,
      });
      await awakening.getByRole("button", { name: "Select all" }).click();
      await awakening
        .getByRole("checkbox", { name: "BASE", exact: true })
        .uncheck();
      const nature = page.getByRole("group", { name: "Nature", exact: true });
      await nature.getByRole("button", { name: "Select all" }).click();
      await nature
        .getByRole("checkbox", { name: "NONE", exact: true })
        .uncheck();
      for (const [index, stat, value] of [
        [1, "stat:control_resistance", "250"],
        [2, "stat:attack", "50"],
        [3, "stat:weaken_enemy_attack", "40"],
      ]) {
        await page
          .getByRole("button", { name: "Add criterion", exact: true })
          .click();
        await page
          .getByRole("combobox", { name: `Stat ${index}`, exact: true })
          .selectOption(stat);
        const kind = page.getByRole("combobox", {
          name: `Contribution type ${index}`,
          exact: true,
        });
        if (await kind.count())
          await kind.selectOption("ADD_PERCENT_POINTS|ADDITIVE");
        await page
          .getByRole("spinbutton", { name: `Value ${index}`, exact: true })
          .fill(value);
      }
      await page
        .getByRole("button", { name: "Generate complete builds" })
        .click();
      const progress = page.locator(".ng-search-progress");
      await expect(progress).toContainText("Search in progress");
      await progress.getByRole("button", { name: "Cancel search" }).click();
      await expect(progress).toContainText("Search cancelled");
      await page.screenshot({ path: join(suite, "search-cancelled.png") });
      await progress.getByRole("button", { name: "Resume search" }).click();
      await expect(progress).toContainText("Search complete", {
        timeout: 180_000,
      });
      await expect(progress).toContainText("490 of 490 contexts certified");
      await page.screenshot({ path: join(suite, "search-complete.png") });
      // Read exact DTOs through real IPC as well. Tauri's invoke binding is immutable, so this
      // uses an additional isolated session instead of attempting to intercept the UI's calls.
      const { cancelled, completed, options } = await page.evaluate(
        async () => {
          const invoke = window.__TAURI_INTERNALS__.invoke;
          const query = {
            ninjas: {
              source: { type: "ALL" },
              roles: [],
              manual: null,
              awakenings: ["AW1", "AW2", "AW3"],
              natures: ["FIRE", "WATER", "EARTH", "WIND", "THUNDER"],
            },
            equipment_candidates: { type: "ALL" },
            accessory_candidates: { type: "ALL" },
            compositions: [[6], [4, 2], [2, 2, 2]],
            accessory_scope: "ACTIVE_PAIRS",
            accessory_source: "TOTAL_ACCESSORY",
            accessory_relevance: "ANY_VALID",
            match_mode: "ALL",
            criteria: [
              ["stat:control_resistance", 250],
              ["stat:attack", 50],
              ["stat:weaken_enemy_attack", 40],
            ].map(([stat_id, value]) => ({
              stat_id,
              value,
              comparator: "GTE",
              kind: "ADD_PERCENT_POINTS|ADDITIVE",
            })),
          };
          const initial = await invoke("start_ninja_search", {
            request: { query },
          });
          const cancelled = await invoke("cancel_ninja_search", {
            request: { session_id: initial.session_id },
          });
          let completed = await invoke("advance_ninja_search", {
            request: { session_id: initial.session_id, resume: true },
          });
          while (completed.progress.status === "RUNNING")
            completed = await invoke("advance_ninja_search", {
              request: { session_id: initial.session_id },
            });
          return {
            cancelled,
            completed,
            options: await invoke("get_ninja_generator_options"),
          };
        },
      );
      assert.equal(cancelled.progress.status, "CANCELLED");
      assert.ok(
        cancelled.progress.pending_contexts +
          cancelled.progress.partial_contexts >
          0,
      );
      assert.equal(completed.session_id, cancelled.session_id);
      assert.equal(completed.progress.total_contexts, 490);
      assert.equal(completed.progress.completed_contexts, 490);
      assert.equal(completed.progress.unresolved_contexts, 0);
      assert.equal(
        completed.ninjas.filter((n) => BigInt(n.families.value ?? 0) > 0n)
          .length,
        15,
      );
      for (const name of ["Otsutsuki Jigen", "Hokage Candidate Danzo"]) {
        const ninja = options.ninjas.find((n) => n.name === name);
        const result = completed.ninjas.find((n) => n.ninja_id === ninja.id);
        assert.equal(result.families.value, "18");
        assert.equal(result.concrete_builds.value, "30061878");
      }
      await writeFile(
        join(suite, "progressive-result.json"),
        JSON.stringify(completed, null, 2),
      );
      assert.deepEqual(errors, []);
      assert.ok(
        catalogueBefore.equals(await readFile(join(data, "catalogue.sqlite"))),
      );
      console.log(`Ninja UI artifacts: ${suite}`);
    } finally {
      await writeFile(join(suite, "app.log"), output);
      await browser?.close();
      if (child.exitCode === null) {
        const exited = once(child, "exit");
        child.kill();
        await exited;
      }
    }
  },
);
