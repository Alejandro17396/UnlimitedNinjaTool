// Real Tauri/WebView2. Debug isolates the profile; release can explicitly exercise an existing
// catalogue read-only (no importer) with UNLIMITED_NINJA_RELEASE_DATA_DIR and TEST_EXE.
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
  "Both generators allow discovery pagination, cancel/resume and final ordering",
  { timeout: 720_000 },
  async () => {
    await mkdir(join(root, "target"), { recursive: true });
    const suite = await mkdtemp(join(root, "target/accessory-progressive-ui-"));
    const listener = createServer();
    listener.listen(0, "127.0.0.1");
    await once(listener, "listening");
    const port = listener.address().port;
    await new Promise((done) => listener.close(done));
    const releaseData = process.env.UNLIMITED_NINJA_RELEASE_DATA_DIR;
    const data = releaseData ?? join(suite, "profile");
    const executable =
      process.env.UNLIMITED_NINJA_TEST_EXE ??
      join(root, "target/debug/unlimited-ninja-desktop.exe");
    if (/[\\/]release[\\/]/.test(executable) && !releaseData)
      throw new Error(
        "Release requires an explicit existing data directory; it ignores debug isolation",
      );
    if (releaseData) await readFile(join(data, "catalogue.sqlite"));
    const child = spawn(
      executable,
      releaseData
        ? []
        : [
            "--catalogue-package",
            join(root, "data/intake/package"),
            "--catalogue-report",
            join(suite, "installation.json"),
          ],
      {
        cwd: root,
        windowsHide: true,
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
    child.stdout.on("data", (bytes) => (output += bytes));
    child.stderr.on("data", (bytes) => (output += bytes));
    let browser;
    try {
      const endpoint = `http://127.0.0.1:${port}`;
      const deadline = Date.now() + 60_000;
      let ready = false;
      while (!ready && Date.now() < deadline) {
        if (child.exitCode !== null) throw new Error(`App exited: ${output}`);
        try {
          ready = (await fetch(`${endpoint}/json/version`)).ok;
        } catch {
          /* startup */
        }
        if (!ready) await delay(200);
      }
      assert.ok(ready, output);
      browser = await chromium.connectOverCDP(endpoint);
      const page = browser.contexts()[0].pages()[0];
      await page.waitForURL(/tauri\.localhost/, {
        waitUntil: "domcontentloaded",
        timeout: 120_000,
      });
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      await page
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await page.getByLabel("Stat 1").selectOption("stat:attack");
      await page.getByLabel("Value 1").fill("0");
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("button", { name: "Generate combinations", exact: true })
        .click();
      await expect(
        page.getByRole("button", { name: "Cancel search", exact: true }),
      ).toBeVisible();
      await expect(page.getByTestId("result-counts")).toContainText(
        /found so far/,
      );
      await expect
        .poll(
          async () =>
            page.getByRole("listitem", { name: /^Combination \d+$/ }).count(),
          { timeout: 60_000 },
        )
        .toBeGreaterThan(0);
      await page
        .getByRole("button", { name: "Next", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 11", exact: true }),
      ).toBeVisible();
      const discovered = await page
        .getByRole("listitem", { name: "Combination 11", exact: true })
        .textContent();
      await page.screenshot({
        path: join(suite, "accessory-running-page-2.png"),
      });
      await page
        .getByRole("button", { name: "Cancel search", exact: true })
        .click();
      await expect(
        page.getByRole("button", { name: "Resume search", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByText("Search cancelled · partial results", { exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("listitem", { name: "Combination 11", exact: true }),
      ).toHaveText(discovered);
      await page
        .getByRole("button", { name: "Previous", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 1", exact: true }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Next", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 11", exact: true }),
      ).toHaveText(discovered);
      const stopped = await page.getByTestId("result-counts").textContent();
      await page.getByRole("button", { name: "Español", exact: true }).click();
      await expect(
        page.getByRole("button", { name: "Reanudar búsqueda", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByText("Búsqueda cancelada · resultados parciales", {
          exact: true,
        }),
      ).toBeVisible();
      await page.screenshot({ path: join(suite, "cancelled-es.png") });
      await page.getByRole("button", { name: "English", exact: true }).click();
      await page.screenshot({ path: join(suite, "cancelled.png") });
      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await expect(page.getByTestId("result-counts")).toHaveText(stopped);
      await page
        .getByRole("button", { name: "Resume search", exact: true })
        .click();
      await expect(
        page.getByText("The whole pool was searched.", { exact: true }),
      ).toBeVisible({ timeout: 240_000 });
      await expect(page.getByTestId("result-counts")).toContainText(
        "3,484,629 Structural Combinations",
      );
      assert.equal(await page.getByTestId("order-partial").count(), 0);
      await expect(
        page.getByRole("listitem", { name: "Combination 1", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByText(/final ordering has been applied/),
      ).toBeVisible();
      const next = page
        .getByRole("button", { name: "Next", exact: true })
        .first();
      await next.click();
      await expect(
        page.getByRole("listitem", { name: "Combination 11", exact: true }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Previous", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 1", exact: true }),
      ).toBeVisible();
      const first = page.getByRole("listitem", {
        name: "Combination 1",
        exact: true,
      });
      await first
        .getByRole("button", { name: "Show stage profiles", exact: true })
        .click();
      const variants = first.getByRole("button", {
        name: "Show concrete variants",
        exact: true,
      });
      const singleton = first.getByRole("button", {
        name: "Show variant",
        exact: true,
      });
      if (await variants.count()) await variants.first().click();
      else if (await singleton.count()) await singleton.first().click();
      await expect(
        first.getByRole("button", {
          name: /Open variant 1 in Accessory Builder/,
        }),
      ).toBeVisible();
      await page.screenshot({ path: join(suite, "complete.png") });
      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await page.getByLabel("Stat 1").selectOption("stat:attack");
      await page.getByLabel("Value 1").fill("0");
      await page
        .getByRole("button", { name: "Generate combinations", exact: true })
        .click();
      await expect(
        page.getByRole("button", { name: "Cancel search", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("button", { name: "Next", exact: true }).first(),
      ).toBeEnabled({ timeout: 120_000 });
      await page
        .getByRole("button", { name: "Next", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 21", exact: true }),
      ).toBeVisible();
      const equipmentDiscovered = await page
        .getByRole("listitem", { name: "Combination 21", exact: true })
        .textContent();
      await page.screenshot({
        path: join(suite, "equipment-running-page-2.png"),
      });
      await page
        .getByRole("button", { name: "Cancel search", exact: true })
        .click();
      await expect(
        page.getByRole("button", { name: "Resume search", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("listitem", { name: "Combination 21", exact: true }),
      ).toHaveText(equipmentDiscovered);
      await page
        .getByRole("button", { name: "Previous", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 1", exact: true }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Next", exact: true })
        .first()
        .click();
      await page.getByRole("button", { name: "Español", exact: true }).click();
      await expect(
        page.getByRole("button", { name: "Reanudar búsqueda", exact: true }),
      ).toBeVisible();
      await page.screenshot({
        path: join(suite, "equipment-cancelled-es.png"),
      });
      await page.getByRole("button", { name: "English", exact: true }).click();
      await page
        .getByRole("button", { name: "Resume search", exact: true })
        .click();
      await expect(
        page.getByText("The whole pool was searched.", { exact: true }),
      ).toBeVisible({ timeout: 300_000 });
      await expect(
        page.getByRole("listitem", { name: "Combination 1", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByText(/final ordering has been applied/),
      ).toBeVisible();
      const equipmentTotal = await page
        .getByTestId("result-counts")
        .textContent();
      console.log(`Equipment completed: ${equipmentTotal}`);
      await page
        .getByRole("button", { name: "Next", exact: true })
        .first()
        .click();
      await expect(
        page.getByRole("listitem", { name: "Combination 21", exact: true }),
      ).toBeVisible();
      await page.screenshot({
        path: join(suite, "equipment-complete-page-2.png"),
      });
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(errors, []);
      console.log(`Artifacts: ${suite}`);
    } finally {
      await writeFile(join(suite, "app.log"), output);
      if (browser) await browser.close();
      if (child.exitCode === null) {
        child.kill();
        await once(child, "exit");
      }
    }
  },
);
