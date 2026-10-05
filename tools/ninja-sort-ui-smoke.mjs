// Opt-in Windows UI regression of Ninja Order Results: real Tauri/WebView2/IPC, isolated Intake
// catalogue, no mocked engine. Build first, then: node --test tools/ninja-sort-ui-smoke.mjs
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

/** The number a rank line shows for a label (`Damage Rate: +271%` -> 271), null when absent. */
function valueOf(line, label) {
  const match = line.match(
    new RegExp(`${label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}: ([^·]+)`),
  );
  assert.ok(match, `${label} in "${line}"`);
  const text = match[1].trim();
  if (text.startsWith("no contribution")) return null;
  return Number(text.replace(/[%,+\s]/g, "").replace(/Exact.*/, ""));
}
/** Values never move against the direction and absent ones come last. */
function assertOrdered(values, desc, label) {
  let previous = null;
  let absent = false;
  for (const v of values) {
    if (v === null) {
      absent = true;
      continue;
    }
    assert.ok(!absent, `${label}: a value after an absent one`);
    if (previous !== null)
      assert.ok(desc ? v <= previous : v >= previous, `${label}: ${values}`);
    previous = v;
  }
}

test(
  "Ninja Order Results rank identities and Families through real IPC and keep lower levels canonical",
  {
    skip: process.platform !== "win32",
    timeout: 600_000,
  },
  async () => {
    await mkdir(join(root, "target"), { recursive: true });
    const suite = await mkdtemp(join(root, "target/ninja-sort-ui-"));
    const listener = createServer();
    listener.listen(0, "127.0.0.1");
    await once(listener, "listening");
    const port = listener.address().port;
    await new Promise((r) => listener.close(r));
    const data = join(suite, "profile");
    const child = spawn(
      join(root, "target/debug/unlimited-ninja-desktop.exe"),
      [
        "--catalogue-package",
        join(root, "data/intake/package"),
        "--catalogue-report",
        join(suite, "installation.json"),
      ],
      {
        cwd: root,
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
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      await page.setViewportSize({ width: 1600, height: 1000 });
      await page
        .getByRole("button", { name: "Ninja Generator", exact: true })
        .click();
      const pager = page.getByRole("navigation", {
        name: "Ninja Results pages",
      });
      const cards = page.locator(".ng-ninja");
      const names = () => page.locator(".ng-ninja h3").allTextContents();
      const ranks = () => page.getByTestId("ng-rank").allTextContents();

      // Default order.
      await page
        .getByRole("button", { name: "Generate complete builds" })
        .click();
      await expect(pager).toContainText("Page 1 of", { timeout: 120_000 });
      await expect(cards).toHaveCount(10);
      const defaultNames = await names();
      assert.equal(await page.getByTestId("ng-rank").count(), 0);
      await expect(page.getByText(/canonical order$/)).toBeVisible();

      // The panel composes without searching.
      await page.getByRole("button", { name: /Order results/ }).click();
      const panel = page.getByRole("region", { name: "Order results" });
      const optionTexts = async (n) =>
        panel
          .getByLabel(`Value to order by ${n}`)
          .locator("option")
          .allTextContents();
      await panel.getByRole("button", { name: "Add sort" }).click();
      const offered = await optionTexts(1);
      assert.ok(offered.includes("Defense Highest"), offered.join(","));
      assert.ok(offered.includes("Defense Lowest"), offered.join(","));
      assert.ok(offered.includes("Physical Defense"));
      assert.ok(offered.includes("Strategy Defense"));
      const stat = offered.find((o) => /^Damage Rate/.test(o)) ?? offered[0];
      await panel
        .getByLabel("Value to order by 1")
        .selectOption({ label: stat });
      await panel.getByLabel("Direction 1").selectOption("DESC");
      assert.equal(await page.getByTestId("ng-rank").count(), 0);
      assert.deepEqual(await names(), defaultNames, "editing never re-ranks");

      // Stat DESC.
      // Applying re-ranks over the frozen query: wait until the panel reports the new order.
      const apply = async (shown) => {
        await panel.getByRole("button", { name: "Apply order" }).click();
        await expect(page.getByTestId("sort-status")).toContainText(
          new RegExp(`Applied order: ${shown}`),
          { timeout: 180_000 },
        );
        await expect(page.getByTestId("ng-order-note")).toBeVisible();
        await expect(cards).toHaveCount(10);
      };
      await apply(`${stat}[^.]*↓`);
      let lines = await ranks();
      assert.equal(lines.length, 10);
      assert.ok(lines.every((l) => l.includes("Exact") && l.startsWith("#")));
      assertOrdered(
        lines.map((l) => valueOf(l, stat)),
        true,
        `${stat} DESC`,
      );
      await page.screenshot({ path: join(suite, "stat-desc.png") });

      // Stat ASC.
      await panel.getByLabel("Direction 1").selectOption("ASC");
      await apply(`${stat}[^.]*↑`);
      lines = await ranks();
      assertOrdered(
        lines.map((l) => valueOf(l, stat)),
        false,
        `${stat} ASC`,
      );

      // Multi-sort with Defense Lowest as the second key.
      await panel.getByRole("button", { name: "Add sort" }).click();
      await panel
        .getByLabel("Value to order by 2")
        .selectOption({ label: "Defense Lowest" });
      await panel.getByLabel("Direction 1").selectOption("DESC");
      await panel.getByLabel("Direction 2").selectOption("DESC");
      await apply(`${stat}[^,]*↓, Defense Lowest[^.]*↓`);
      lines = await ranks();
      const first = lines.map((l) => valueOf(l, stat));
      assertOrdered(first, true, "multi-sort first key");
      // The second key breaks ties of the first one.
      for (let i = 1; i < lines.length; i++) {
        if (first[i] !== null && first[i] === first[i - 1]) {
          const a = valueOf(lines[i - 1], "Defense Lowest");
          const b = valueOf(lines[i], "Defense Lowest");
          if (a !== null && b !== null)
            assert.ok(b <= a, "second key breaks ties");
        }
      }

      // Defense Highest on its own.
      await panel.getByRole("button", { name: "Remove sort key 2" }).click();
      await panel
        .getByLabel("Value to order by 1")
        .selectOption({ label: "Defense Highest" });
      await panel.getByLabel("Direction 1").selectOption("DESC");
      await apply("Defense Highest[^.]*↓");
      assertOrdered(
        (await ranks()).map((l) => valueOf(l, "Defense Highest")),
        true,
        "Defense Highest",
      );
      await page.screenshot({ path: join(suite, "defense-highest.png") });

      // Families inherit the order; Profiles and Concrete Builds stay canonical.
      await cards
        .first()
        .getByRole("button", { name: "View families" })
        .click();
      await expect(page.getByTestId("ng-families-ranked")).toBeVisible();
      await expect(page.locator(".ng-family").first()).toContainText(
        "Build Family #1",
      );
      const familyLines = await ranks();
      assert.ok(familyLines.length > 0);
      assertOrdered(
        familyLines.map((l) => valueOf(l, "Defense Highest")),
        true,
        "Families",
      );
      assert.equal(await panel.count(), 0, "the panel lives at Ninja Results");
      await page
        .getByRole("button", { name: "Explore Combined Profiles" })
        .first()
        .click();
      await expect(page.getByTestId("ng-profiles-canonical")).toBeVisible({
        timeout: 60_000,
      });
      await page
        .getByRole("button", { name: "Request Concrete Builds" })
        .first()
        .click();
      await expect(page.getByTestId("ng-concrete-canonical")).toBeVisible({
        timeout: 60_000,
      });
      await page.screenshot({ path: join(suite, "concrete-canonical.png") });

      // Reset to default: the original listing, with no ranking text.
      await page
        .getByRole("button", { name: "Ninja Results", exact: true })
        .click();
      await page.getByRole("button", { name: /Order results/ }).click();
      await page.getByRole("button", { name: "Reset to default" }).click();
      // The listing is cleared while Rust searches again, then comes back in the default order.
      await expect(cards).toHaveCount(10, { timeout: 180_000 });
      await expect(page.getByTestId("sort-status")).toContainText(
        "Default order",
      );
      assert.equal(await page.getByTestId("ng-rank").count(), 0);
      await expect(page.getByText(/canonical order$/)).toBeVisible();
      assert.deepEqual(
        await names(),
        defaultNames,
        "reset restores the default order",
      );
      assert.deepEqual(errors, []);
      assert.ok(
        catalogueBefore.equals(await readFile(join(data, "catalogue.sqlite"))),
      );
      console.log(`Ninja sort UI artifacts: ${suite}`);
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
