// Real Windows WebView2 + Tauri IPC + SQLite. No mocked commands or browser install.
// Build first: npm run tauri -- build --debug --no-bundle
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { createServer } from "node:net";
import { mkdir, mkdtemp, readdir, readFile, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { chromium, expect } from "@playwright/test";

const root = resolve(import.meta.dirname, "..");
// A separately built debug binary can be used when the normal one belongs to an open user app.
const executable = process.env.UNLIMITED_NINJA_SMOKE_DEBUG_EXECUTABLE
  ? resolve(process.env.UNLIMITED_NINJA_SMOKE_DEBUG_EXECUTABLE)
  : join(root, "target/debug/unlimited-ninja-desktop.exe");
await mkdir(join(root, "target"), { recursive: true });
const suite = await mkdtemp(join(root, "target/desktop-smoke-"));

test(
  "real desktop: formation comparison snapshots, Package, Applied, Members and SQLite opponent",
  { timeout: 240_000 },
  async () => {
    const data = join(suite, "formation-comparison");
    const app = await start(data, "formation-comparison");
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1500, height: 1050 });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const build = (character_id, nature) => ({
        profile: {
          character_id,
          nature,
          awakening_stage: "BASE",
          opponent: { nature: "WATER", role: "SUPPORT", gender: "FEMALE" },
        },
        equipment: Object.fromEntries(
          ["weapon", "armor", "headband", "cloak", "boots", "belt"].map(
            (slot) => [slot, null],
          ),
        ),
        accessories: Object.fromEntries(
          [
            "headband",
            "necklace",
            "pendant",
            "amulet",
            "bangle",
            "bracelet",
            "gloves",
            "ring",
          ].map((slot) => [slot, null]),
        ),
      });
      const formation = {
        members: [
          { member_id: 4, build: build("ninja:natsu_dragneel", "FIRE") },
          null,
          { member_id: 9, build: build("ninja:shodai_hokage", "WATER") },
          null,
        ],
        next_member_id: 15,
      };
      const saved = await ipc("create_saved_formation", {
        name: "Comparison fixture",
        formation,
      });
      const a = await ipc("capture_comparison", {
        source: { kind: "SAVED", domain: "FORMATION", id: saved.id },
      });
      assert.deepEqual(a.recipe.formation, formation);
      const changed = structuredClone(formation);
      changed.members[0].build.profile.nature = "WATER";
      const b = await ipc("capture_comparison", {
        source: {
          kind: "RECIPE",
          recipe: { type: "FORMATION_BUILD", formation: changed },
          origin: "BUILDER",
          name: "Alternative",
        },
      });
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      const result = await ipc("evaluate_comparison", { request: { a, b } });
      assert.equal(result.a.formation.scope, "TALENTS_ONLY");
      assert.equal(result.formation.package.length, 6);
      assert.equal(result.formation.members.length, 4);
      assert.equal(result.differences.numeric.length, 0);
      assert.deepEqual(result.a.catalogue, result.b.catalogue);
      assert.equal(result.a.formation.applied[0].actor.nature, "FIRE");
      assert.equal(result.b.formation.applied[0].actor.nature, "WATER");
      // Natsu also has Self policies: their Nature/identity branches follow the captured source.
      assert.equal(result.formation.package_shared, false);
      const fireBaseline = result.formation.package.find(
        (p) => p.query.nature === "FIRE",
      );
      assert.equal(fireBaseline.scope, "NATURE_BASELINE");
      for (const id of [
        "stat:speed",
        "stat:hp",
        "basis:DAMAGE_AVOID_DEFENSE",
      ]) {
        const row = fireBaseline.differences.numeric.find(
          (r) => r.key.stat_id === id,
        );
        assert.equal(row.a.value, row.b.value);
        assert.equal(
          row.delta,
          0,
          `${id}: Self additions must not block the Nature baseline delta`,
        );
      }
      // Diagnostic evidence from the real catalogue, kept with isolated smoke artifacts.
      await writeFile(
        join(suite, "formation-baseline-diagnostics.json"),
        JSON.stringify(
          result.formation.package.map((p) => ({
            nature: p.query.nature,
            scope: p.scope,
            rows: p.differences.numeric
              .filter((r) =>
                p.a.residual_terms.some(
                  (t) =>
                    t.key && JSON.stringify(t.key) === JSON.stringify(r.key),
                ),
              )
              .map((r) => ({
                stat: r.key.stat_id,
                a: r.a.value,
                b: r.b.value,
                delta: r.delta,
                residuals: ["a", "b"].flatMap((side) =>
                  p[side].residual_terms
                    .filter(
                      (t) =>
                        ["UNKNOWN", "QUALIFIED"].includes(t.availability) &&
                        (t.key
                          ? JSON.stringify(t.key) === JSON.stringify(r.key)
                          : t.availability === "UNKNOWN" &&
                            t.source.target?.side !== "ENEMY"),
                    )
                    .map((t) => ({
                      side,
                      provider: t.source.ninja_id,
                      restrictions: t.restrictions,
                      availability: t.availability,
                      blocks_nature_baseline: t.blocks_nature_baseline,
                      known_value: t.known_value,
                      action: t.source.original_action,
                    })),
                ),
              })),
          })),
          null,
          2,
        ),
      );
      const ccCapture = await ipc("capture_comparison", {
        source: {
          kind: "RECIPE",
          origin: "BUILDER",
          name: "CC component fixture",
          recipe: {
            type: "FORMATION_BUILD",
            formation: {
              members: [
                { member_id: 1, build: build("ninja:kamado_nezuko", "WATER") },
                null,
                null,
                null,
              ],
              next_member_id: 2,
            },
          },
        },
      });
      const ccComparison = await ipc("evaluate_comparison", {
        request: { a: ccCapture, b: ccCapture },
      });
      const waterControl = ccComparison.formation.package.find(
        (p) => p.query.nature === "WATER",
      ).control_offense;
      assert.equal(
        waterControl.numeric.find((r) => r.key.stat_id === "stat:control_rate")
          .a.value,
        25,
      );
      assert.ok(
        waterControl.numeric.every((r) => !r.key.stat_id.startsWith("basis:")),
      );
      assert.ok(waterControl.numeric.every((r) => r.delta === 0));
      assert.equal(
        ccComparison.formation.package.find((p) => p.query.nature === "FIRE")
          .control_offense.numeric.length,
        0,
      );
      const query = await ipc("evaluate_comparison", {
        request: { a, b },
        formationQuery: {
          nature: "FIRE",
          role: "SUPPORT",
          opponent: { nature: "WATER" },
        },
      });
      assert.equal(query.formation.query.query.nature, "FIRE");
      assert.equal(query.formation.query.query.role, "SUPPORT");
      // Capture real unsaved Builder A, edit Nature, capture B; no Saved operation is required.
      await page
        .locator("aside")
        .getByRole("button", { name: "Formation Builder", exact: true })
        .click();
      const strip = page.getByRole("region", {
        name: "Formation",
        exact: true,
      });
      await strip
        .getByRole("button", { name: "Add Ninja", exact: true })
        .click();
      await page
        .getByRole("dialog", { name: "Add a Ninja" })
        .getByRole("button", { name: "From catalogue" })
        .click();
      await page
        .getByRole("dialog", { name: "Select a Ninja" })
        .getByRole("button", { name: "Select Natsu Dragneel", exact: true })
        .click();
      await page
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("FIRE");
      await page
        .locator(".formation-document")
        .getByRole("button", { name: "Add to Compare", exact: true })
        .click();
      await expect(
        page.getByRole("article", { name: "A Reference" }),
      ).toContainText("Talents only");
      await page
        .locator("aside")
        .getByRole("button", { name: "Formation Builder", exact: true })
        .click();
      await page
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("WATER");
      await page
        .locator(".formation-document")
        .getByRole("button", { name: "Add to Compare", exact: true })
        .click();
      await expect(
        page.getByRole("tab", { name: "Team", exact: true }),
      ).toHaveAttribute("aria-selected", "true");
      await page.getByText("Formation details", { exact: true }).click();
      await expect(
        page.getByRole("tab", { name: "Package / Synergy", exact: true }),
      ).toBeVisible();
      await page
        .getByRole("tab", { name: "Package / Synergy", exact: true })
        .click();
      await page.getByRole("checkbox", { name: "Only differences" }).uncheck();
      await expect(
        page.getByRole("tabpanel", { name: "Package / Synergy", exact: true }),
      ).toContainText("ONE logical receiver");
      const packagePanel = page.getByRole("tabpanel", {
        name: "Package / Synergy",
        exact: true,
      });
      await expect(
        packagePanel
          .getByRole("tablist", { name: "Nature", exact: true })
          .getByRole("tab"),
      ).toHaveCount(6);
      await packagePanel
        .getByRole("tab", { name: "Water", exact: true })
        .click();
      await expect(
        packagePanel.getByRole("tabpanel", { name: "Water", exact: true }),
      ).toBeVisible();
      await expect(
        packagePanel.locator(".formation-package-profile:visible"),
      ).toHaveCount(1);
      await packagePanel
        .getByRole("tab", { name: "Fire", exact: true })
        .click();
      const speedBaselineRow = packagePanel
        .getByRole("rowheader", { name: /^Speed/ })
        .locator("..");
      await expect(speedBaselineRow).toContainText("Nature baseline");
      await expect(speedBaselineRow).toContainText(
        "+ additional qualified contributions",
      );
      await expect(speedBaselineRow.locator("td").last()).toHaveText("0 pp");
      await page
        .getByRole("tabpanel", { name: "Package / Synergy", exact: true })
        .locator(".formation-package-profile")
        .first()
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "formation-comparison-package.png"),
      });
      await page
        .getByRole("tab", { name: "Applied Formation", exact: true })
        .click();
      const appliedPanel = page.getByRole("tabpanel", {
        name: "Applied Formation",
        exact: true,
      });
      await expect(appliedPanel.locator(".formation-distribution")).toHaveCount(
        1,
      );
      const statNavigator = appliedPanel.getByRole("navigation", {
        name: "Applied stat navigator",
      });
      const statSelect = statNavigator.getByRole("combobox");
      const firstStat = await statSelect.inputValue();
      await statNavigator.getByRole("button", { name: /Next/ }).click();
      assert.notEqual(await statSelect.inputValue(), firstStat);
      await statNavigator.getByRole("button", { name: /Previous/ }).click();
      await expect(statSelect).toHaveValue(firstStat);
      await statSelect.fill("unfinished search");
      await statNavigator.getByRole("button", { name: /Next/ }).click();
      assert.notEqual(await statSelect.inputValue(), "unfinished search");
      await statNavigator.getByRole("button", { name: /Previous/ }).click();
      await expect(statSelect).toHaveValue(firstStat);
      await expect(appliedPanel).toContainText("Recipients: 1 / 1 members");
      await appliedPanel
        .getByText("Sources & breakdown", { exact: true })
        .first()
        .click();
      await expect(
        appliedPanel.getByText("Technical details", { exact: true }).first(),
      ).toBeVisible();
      await expect(
        appliedPanel.locator(".formation-source pre:visible"),
      ).toHaveCount(0);
      const inspectTrigger = appliedPanel
        .getByRole("button", {
          name: "Inspect Ninja: Natsu Dragneel",
          exact: true,
        })
        .first();
      await inspectTrigger.click();
      const inspect = page.getByRole("region", {
        name: "Inspect Ninja: Natsu Dragneel",
        exact: true,
      });
      await expect(inspect.locator(".original-text").first()).toBeVisible();
      await expect(inspect).toContainText("Captured awakening: BASE");
      const inspectSize = await inspect.boundingBox();
      assert.ok(inspectSize.height <= 441 && inspectSize.width <= 421);
      await page.screenshot({
        path: join(suite, "formation-quick-inspect.png"),
      });
      await page.keyboard.press("Escape");
      await page
        .getByRole("tabpanel", { name: "Applied Formation", exact: true })
        .locator(".formation-distribution")
        .first()
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "formation-comparison-applied.png"),
      });
      await page.getByRole("tab", { name: "Members", exact: true }).click();
      await expect(
        page.getByText(
          "Choose both members explicitly to compare their received profiles.",
        ),
      ).toBeVisible();
      for (const card of ["A Reference", "B Alternative"]) {
        await page
          .getByRole("article", { name: card })
          .getByRole("button", { name: /Compare member.*Natsu Dragneel/ })
          .click();
      }
      await page
        .getByRole("tabpanel", { name: "Members", exact: true })
        .locator("table")
        .first()
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "formation-comparison-members.png"),
      });
      await page.getByRole("button", { name: "Swap", exact: true }).click();
      await expect(
        page.getByRole("combobox", { name: "Select member A" }),
      ).toHaveValue("Natsu Dragneel");
      await page
        .getByRole("tab", { name: "Effects & conditions", exact: true })
        .click();
      await page.screenshot({
        path: join(suite, "formation-comparison-effects.png"),
      });
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      const reference = page.getByRole("article", { name: "A Reference" });
      await reference.getByRole("button", { name: /^Replace/ }).click();
      const picker = page.getByRole("dialog");
      await picker
        .getByRole("combobox", { name: "Source" })
        .selectOption("saved");
      await picker
        .getByRole("combobox", { name: "Item", exact: true })
        .fill(saved.name);
      await picker
        .getByRole("option", { name: saved.name, exact: true })
        .click();
      await picker.getByRole("button", { name: "Capture selections" }).click();
      await expect(reference).toContainText(saved.name);
      await reference.getByRole("button", { name: "Open in Builder" }).click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Open in Builder" })
        .click();
      const document = page.locator(".formation-document");
      await expect(document).toContainText(saved.name);
      await page
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("EARTH");
      await document.getByRole("button", { name: "Save", exact: true }).click();
      await expect(document).not.toContainText("Unsaved changes");
      const stored = await ipc("load_saved_formation", { id: saved.id });
      assert.equal(stored.members[0].build.profile.nature, "EARTH");
      const savedIds = (await ipc("list_saved_formations", {})).map(
        (f) => f.id,
      );
      assert.deepEqual(savedIds, [saved.id]);
      assert.deepEqual(app.errors, []);
      console.log(`Formation Comparison screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: comparison thumbnail hovers and searchable item picker",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "comparison-interactions");
    const app = await start(data, "comparison-interactions");
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1440, height: 1000 });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      await page.getByRole("button", { name: "Choose an item Left" }).click();
      let dialog = page.getByRole("dialog");
      let item = dialog.getByRole("combobox", { name: "Item", exact: true });
      await item.fill("no such Ninja 123");
      await expect(dialog.getByRole("status")).toContainText(
        "No matching items",
      );
      await expect(
        dialog.getByRole("button", { name: "Capture selections" }),
      ).toBeDisabled();
      await dialog
        .getByRole("combobox", { name: "Domain", exact: true })
        .selectOption("EQUIPMENT");
      item = dialog.getByRole("combobox", { name: "Item", exact: true });
      await expect(item).toHaveValue("");
      await item.fill("IZA");
      await expect(
        dialog.getByRole("option", { name: "Izanami", exact: true }),
      ).toBeVisible();
      await page.screenshot({
        path: join(suite, "comparison-search-results.png"),
      });
      await item.press("Enter");
      await expect(item).toHaveValue("Izanami");
      await dialog
        .getByRole("combobox", { name: "Variant / awakening" })
        .selectOption("R1");
      await dialog
        .getByRole("combobox", { name: "Weapon alternative" })
        .selectOption("equipment_piece:izanami_scroll");
      await page.screenshot({
        path: join(suite, "comparison-search-picker.png"),
      });
      await dialog.getByRole("button", { name: "Capture selections" }).click();
      const card = page.getByRole("article", { name: /^Left ·/ });
      const miniatures = card.locator(
        ".comparison-mini-pieces .preview-trigger",
      );
      await expect(miniatures).toHaveCount(6);
      const equipment = miniatures.filter({
        has: page.getByRole("img", { name: /Scroll/ }),
      });
      const imageBox = await equipment.locator(".piece-image").boundingBox();
      assert.equal(imageBox.width, 30);
      assert.equal(imageBox.height, 28);
      await equipment.hover();
      let panel = page.getByRole("region", {
        name: await equipment.getAttribute("aria-label"),
        exact: true,
      });
      await expect(panel.getByText("R1", { exact: true })).toBeVisible();
      for (const n of [2, 4, 6])
        await expect(
          panel.getByText(`${n}-piece bonus`, { exact: true }),
        ).toBeVisible();
      await page.screenshot({
        path: join(suite, "comparison-equipment-hover.png"),
      });
      await page.keyboard.press("Escape");
      await page
        .getByRole("button", { name: "Clear both", exact: true })
        .click();
      await page.getByRole("button", { name: "Choose an item Left" }).click();
      dialog = page.getByRole("dialog");
      await dialog
        .getByRole("combobox", { name: "Domain", exact: true })
        .selectOption("ACCESSORY");
      item = dialog.getByRole("combobox", { name: "Item", exact: true });
      await item.fill("iza");
      await dialog
        .getByRole("option", { name: "Izanami", exact: true })
        .click();
      await dialog
        .getByRole("combobox", { name: "Variant / awakening" })
        .selectOption("R1");
      await dialog.getByRole("button", { name: "Capture selections" }).click();
      await expect(
        card.locator(".comparison-mini-pieces .preview-trigger"),
      ).toHaveCount(8);
      for (const [piece, family] of [
        ["Headband", "Force"],
        ["Pendant", "Chakra"],
        ["Bangle", "Agility"],
        ["Ring", "Power"],
      ]) {
        const trigger = card
          .locator(".comparison-mini-pieces .preview-trigger")
          .filter({ has: page.getByRole("img", { name: new RegExp(piece) }) });
        await trigger.hover();
        panel = page.getByRole("region", {
          name: await trigger.getAttribute("aria-label"),
          exact: true,
        });
        await expect(panel.getByText("R1", { exact: true })).toBeVisible();
        await expect(
          panel.getByText(`${family} pair`, { exact: true }),
        ).toBeVisible();
        await expect(
          panel.getByText("Izanami full set", { exact: true }),
        ).toBeVisible();
        if (family === "Force")
          await page.screenshot({
            path: join(suite, "comparison-accessory-hover.png"),
          });
        await page.keyboard.press("Escape");
        await page.mouse.move(0, 0);
      }
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      console.log(`Comparison interaction screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: comparison snapshots, canonical adapters, UI and read-only persistence",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "comparison");
    const app = await start(data, "comparison");
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1440, height: 1000 });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const before = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      const capture = (recipe) =>
        ipc("capture_comparison", {
          source: { kind: "RECIPE", recipe, name: null, origin: "LIBRARY" },
        });
      for (const [aRecipe, bRecipe, domain] of [
        [
          {
            type: "EQUIPMENT_SET",
            set_id: "equipment_set:izanami",
            stage: "BASE",
            weapon: "equipment_piece:izanami_kunai",
          },
          {
            type: "EQUIPMENT_SET",
            set_id: "equipment_set:izanami",
            stage: "R2",
            weapon: "equipment_piece:izanami_kunai",
          },
          "EQUIPMENT",
        ],
        [
          {
            type: "ACCESSORY_SET",
            set_id: "accessory_set:izanami",
            stage: "BASE",
          },
          {
            type: "ACCESSORY_SET",
            set_id: "accessory_set:izanami",
            stage: "R1",
          },
          "ACCESSORY",
        ],
        [
          {
            type: "NINJA_BASE",
            character_id: "ninja:shodai_hokage",
            awakening_stage: "AW2",
          },
          {
            type: "NINJA_BASE",
            character_id: "ninja:shodai_hokage",
            awakening_stage: "AW3",
          },
          "NINJA",
        ],
      ]) {
        const a = await capture(aRecipe);
        const b = await capture(bRecipe);
        const result = await ipc("evaluate_comparison", { request: { a, b } });
        assert.equal(result.a.domain, domain);
        assert.deepEqual(result.a.catalogue, result.b.catalogue);
        assert.ok(
          result.differences.numeric.length ||
            result.differences.effects.length,
        );
        const same = await ipc("evaluate_comparison", { request: { a, b: a } });
        for (const rows of Object.values(same.differences))
          assert.ok(rows.every((row) => row.change === "UNCHANGED"));
        const swapped = await ipc("evaluate_comparison", {
          request: { a: b, b: a },
        });
        for (const row of result.differences.numeric.filter(
          (r) => r.delta !== null,
        )) {
          const opposite = swapped.differences.numeric.find(
            (r) => JSON.stringify(r.key) === JSON.stringify(row.key),
          );
          assert.equal(opposite.delta, row.delta === 0 ? 0 : -row.delta);
        }
        assert.equal(JSON.stringify(result).includes('"final_stats"'), false);
      }
      await page
        .getByRole("navigation", { name: "LIBRARY" })
        .getByRole("button", { name: /Equipment/ })
        .click();
      await page
        .getByRole("button", { name: /Izanami/ })
        .first()
        .click();
      await page
        .getByRole("combobox", { name: "Variant", exact: true })
        .selectOption("R1");
      await page
        .getByRole("button", { name: "Add to Compare", exact: true })
        .click();
      let dialog = page.getByRole("dialog");
      await expect(
        dialog.getByRole("combobox", { name: "Variant / awakening" }),
      ).toHaveValue("R1");
      await dialog
        .getByRole("combobox", { name: "Weapon alternative" })
        .selectOption("equipment_piece:izanami_kunai");
      await dialog.getByRole("button", { name: "Capture selections" }).click();
      await expect(
        page.getByRole("heading", { name: "Compare", exact: true }),
      ).toBeVisible();
      await page.getByRole("button", { name: "Choose an item Right" }).click();
      dialog = page.getByRole("dialog");
      await dialog
        .getByRole("combobox", { name: "Item", exact: true })
        .fill("iza");
      await dialog
        .getByRole("option", { name: "Izanami", exact: true })
        .click();
      await dialog
        .getByRole("combobox", { name: "Variant / awakening" })
        .selectOption("R2");
      await dialog
        .getByRole("combobox", { name: "Weapon alternative" })
        .selectOption("equipment_piece:izanami_kunai");
      await dialog.getByRole("button", { name: "Capture selections" }).click();
      await expect(
        page.getByRole("tab", { name: "Summary", exact: true }),
      ).toHaveAttribute("aria-selected", "true");
      await expect(
        page.getByRole("checkbox", { name: "Only differences" }),
      ).not.toBeChecked();
      await page
        .getByRole("tab", { name: "Technical detail", exact: true })
        .click();
      await expect(
        page.getByRole("tab", { name: "Stats", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("checkbox", { name: "Only differences" }),
      ).toBeChecked();
      await page.getByRole("tab", { name: "Stats", exact: true }).click();
      await expect(
        page.getByRole("tabpanel", { name: "Stats", exact: true }),
      ).toContainText("pp");
      await page.screenshot({ path: join(suite, "comparison-stats.png") });
      await page
        .getByRole("tab", { name: "Effects & Actions", exact: true })
        .click();
      await page.getByRole("checkbox", { name: "Only differences" }).uncheck();
      await page.screenshot({ path: join(suite, "comparison-effects.png") });
      await page
        .getByRole("tab", { name: "Technical detail", exact: true })
        .click();
      await page
        .getByRole("tab", { name: "Loadout & Bonuses", exact: true })
        .click();
      await page.screenshot({ path: join(suite, "comparison-loadout.png") });
      await page.getByRole("button", { name: "Swap", exact: true }).click();
      await expect(
        page.getByRole("tab", { name: "Loadout & Bonuses", exact: true }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Open in Builder", exact: true })
        .first()
        .click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Open in Builder", exact: true })
        .click();
      await expect(
        page.getByRole("heading", { name: "Equipment Builder", exact: true }),
      ).toBeVisible();
      // Changing the Builder draft cannot alter either capture.
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      const clear = page.getByRole("alertdialog");
      if (await clear.count())
        await clear.getByRole("button", { name: /Clear/ }).click();
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      await expect(
        page.getByRole("article", { name: /^Left ·/ }),
      ).toContainText("Library selection");
      await expect(
        page
          .getByRole("article", { name: /^Left ·/ })
          .locator(".comparison-mini-pieces > *"),
      ).toHaveCount(6);
      await page.getByRole("button", { name: "Español", exact: true }).click();
      await expect(
        page.getByRole("heading", { name: "Comparar", exact: true }),
      ).toBeVisible();
      await page.screenshot({ path: join(suite, "comparison-spanish.png") });
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      console.log(`Comparison screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: comparison Ninja identity, full loadouts and Builder capture",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "comparison-ninja");
    const app = await start(data, "comparison-ninja");
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1440, height: 1000 });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const capture = (recipe) =>
        ipc("capture_comparison", {
          source: { kind: "RECIPE", recipe, name: null, origin: "LIBRARY" },
        });
      const e = await capture({
        type: "EQUIPMENT_SET",
        set_id: "equipment_set:izanami",
        stage: "R1",
        weapon: "equipment_piece:izanami_kunai",
      });
      const a = await capture({
        type: "ACCESSORY_SET",
        set_id: "accessory_set:izanami",
        stage: "R1",
      });
      const build = {
        profile: {
          character_id: "ninja:shodai_hokage",
          awakening_stage: "AW2",
          nature: "EARTH",
          opponent: null,
        },
        equipment: e.recipe.loadout,
        accessories: a.recipe.loadout,
      };
      await ipc("create_saved_ninja_build", {
        name: "Visual comparison fixture",
        build,
      });
      const before = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      await page.getByRole("button", { name: "Choose an item Left" }).click();
      let dialog = page.getByRole("dialog");
      await dialog
        .getByRole("combobox", { name: "Item", exact: true })
        .fill("shodai");
      await dialog
        .getByRole("option", { name: "Shodai Hokage", exact: true })
        .click();
      await dialog
        .getByRole("combobox", { name: "Variant / awakening" })
        .selectOption("AW2");
      await dialog.getByRole("button", { name: "Capture selections" }).click();
      const reference = page.getByRole("article", { name: /^Left ·/ });
      await expect(reference).toContainText(
        "Base Ninja · no Equipment or Accessories",
      );
      await expect(reference).not.toContainText("Incomplete");
      await page.getByRole("button", { name: "Choose an item Right" }).click();
      dialog = page.getByRole("dialog");
      await dialog
        .getByRole("combobox", { name: "Source", exact: true })
        .selectOption("saved");
      await dialog
        .getByRole("combobox", { name: "Item", exact: true })
        .fill("Visual comparison");
      await dialog
        .getByRole("option", { name: "Visual comparison fixture", exact: true })
        .click();
      await dialog.getByRole("button", { name: "Capture selections" }).click();
      const alternative = page.getByRole("article", { name: /^Right ·/ });
      await expect(alternative).toContainText("14/14");
      await expect(alternative).toContainText("Nature: Earth");
      await expect(
        alternative.getByRole("img", { name: "Shodai Hokage", exact: true }),
      ).toBeVisible();
      await page.screenshot({
        path: join(suite, "comparison-ninja-changes.png"),
      });
      await page
        .getByRole("tab", { name: "Technical detail", exact: true })
        .click();
      await page
        .getByRole("tab", { name: "Loadout & Bonuses", exact: true })
        .click();
      await expect(
        page
          .getByRole("tabpanel", { name: "Loadout & Bonuses" })
          .locator(".comparison-slot"),
      ).toHaveCount(14);
      await page.screenshot({
        path: join(suite, "comparison-ninja-loadout.png"),
      });
      await alternative
        .getByRole("button", { name: "Open in Builder" })
        .click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Open in Builder" })
        .click();
      await expect(
        page.getByRole("heading", { name: "Ninja Builder", exact: true }),
      ).toBeVisible();
      await page
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("FIRE");
      await page
        .getByRole("button", { name: "Add to Compare", exact: true })
        .click();
      await page
        .getByRole("dialog")
        .getByRole("button", { name: /^Replace .* · Left$/ })
        .click();
      await expect(reference).toContainText("14/14");
      await expect(reference).toContainText("Nature: Fire");
      await expect(alternative).toContainText("Nature: Earth");
      await page.getByRole("tab", { name: "Changes", exact: true }).click();
      await page.screenshot({
        path: join(suite, "comparison-ninja-builds.png"),
      });
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      console.log(`Ninja comparison screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: formation comparison uses shared receiver profiles and independent portraits",
  { timeout: 180_000 },
  async () => {
    const { app } = await startWithComparisonCatalogue(
      "formation-receiver-profiles",
      join(root, "data/intake/2026-11-13-update/package"),
    );
    try {
      const { page } = app;
      await page.setViewportSize({ width: 1500, height: 1050 });
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const catalogue = await ipc("list_ninjas");
      const teams = [
        [
          ["Hokage Candidate Danzo", "FIRE"],
          ["7-tail Fuu", "WATER"],
          ["Natsu Dragneel", "EARTH"],
          ["Naraka Path Pain", "THUNDER"],
        ],
        [
          ["Kamado Nezuko", "EARTH"],
          ["Natsu Dragneel", "WATER"],
          ["7-tail Fuu", "WATER"],
          ["Sage Dragon Kabuto", "FIRE"],
        ],
      ];
      const names = ["Escuadra de Danzo", "Escuadra de Nezuko"];
      for (const [index, team] of teams.entries()) {
        const formation = {
          next_member_id: 20,
          members: team.map(([name, nature], slot) => ({
            member_id: slot + 1 + index * 10,
            build: {
              profile: {
                character_id: catalogue.find((n) => n.name === name).id,
                nature,
                awakening_stage: "BASE",
                opponent: { role: "ASSAULTER", nature: null, gender: null },
              },
              equipment: {},
              accessories: {},
            },
          })),
        };
        const saved = await ipc("create_saved_formation", {
          name: names[index],
          formation,
        });
        assert.ok(saved.id);
      }
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      await page
        .getByRole("button", { name: "Formations", exact: true })
        .click();
      for (const [index, name] of names.entries()) {
        if (index)
          await page.getByRole("button", { name: "Add alternative B" }).click();
        const picker = page.getByRole("dialog");
        await picker
          .getByRole("combobox", { name: "Source", exact: true })
          .selectOption("saved");
        await picker
          .getByRole("combobox", { name: "Item", exact: true })
          .fill(name);
        await picker.getByRole("option", { name, exact: true }).click();
        await picker
          .getByRole("button", { name: "Capture selections" })
          .click();
      }
      const team = page.getByRole("tabpanel", { name: "Team", exact: true });
      const table = team.locator(".fc-table");
      for (const name of names)
        await expect(
          table.getByRole("columnheader", { name, exact: true }),
        ).toBeVisible();
      await expect(page.locator(".fc-roster .fc-portrait")).toHaveCount(8);
      const focus = team.getByRole("combobox", { name: "Focus", exact: true });
      await focus.selectOption("offense");
      await team.getByRole("button", { name: "By receiver profile" }).click();
      await team
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("FIRE");
      await team
        .getByRole("combobox", { name: "Role", exact: true })
        .selectOption("SUPPORT");
      const dr = table.getByRole("row").filter({
        has: page.getByRole("rowheader", { name: /^Damage Rate .*Allies/ }),
      });
      await expect(dr.getByRole("cell").nth(0)).toHaveText("60%");
      await expect(dr.getByRole("cell").nth(1)).toHaveText("70%");
      await team
        .getByRole("combobox", { name: "Role", exact: true })
        .selectOption("VANGUARD");
      await expect(dr.getByRole("cell").nth(1)).toHaveText("110%");
      await team
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("");
      await team
        .getByRole("combobox", { name: "Role", exact: true })
        .selectOption("");
      await dr.getByRole("button", { name: /^Damage Rate/ }).click();
      const breakdown = table.locator(".fc-breakdown");
      await expect(
        breakdown.getByRole("navigation", { name: "Results by scenario" }),
      ).toBeVisible();
      await breakdown.getByRole("button", { name: "Next" }).click();
      await expect(
        breakdown.getByRole("button", { name: "Previous" }),
      ).toBeEnabled();
      await team
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("FIRE");
      await expect(breakdown).toContainText("Fire");
      await expect(table.locator(".fc-breakdown")).toContainText(
        "Hokage Candidate Danzo",
      );
      await dr
        .getByRole("button", { name: "Hide Damage Rate", exact: true })
        .click();
      await expect(dr).toHaveCount(0);
      await team.getByRole("button", { name: /Show hidden rows/ }).click();
      await expect(dr).toBeVisible();
      await team
        .getByRole("checkbox", { name: "Group equivalent stats" })
        .check();
      await team.getByRole("checkbox", { name: "Damage layers only" }).check();
      await expect(
        table.getByRole("button", { name: /^DR\/AIR amplification/ }),
      ).toBeVisible();
      await expect(
        table.getByRole("button", { name: /^Final damage amplification/ }),
      ).toBeVisible();
      await focus.selectOption("defense");
      const protection = table.getByRole("row").filter({
        has: page.getByRole("button", { name: /^DR\/AIR protection/ }),
      });
      const opponent = team.getByRole("combobox", {
        name: "Opponent · Role",
        exact: true,
      });
      await team
        .getByRole("combobox", { name: "Role", exact: true })
        .selectOption("SUPPORT");
      await opponent.selectOption("ASSAULTER");
      await expect(protection.getByRole("cell").first()).toHaveText(
        "100 nominal pts",
      );
      await opponent.selectOption("VANGUARD");
      await expect(protection.getByRole("cell").first()).toHaveText(
        "70 nominal pts",
      );
      await focus.selectOption("offense");
      await team
        .getByRole("checkbox", { name: "Damage layers only" })
        .uncheck();
      await team
        .getByRole("checkbox", { name: "Group equivalent stats" })
        .uncheck();
      const cards = page.locator(".comparison-snapshots article");
      await cards
        .nth(0)
        .getByRole("button", { name: /Compare member.*Hokage Candidate Danzo/ })
        .click();
      await cards
        .nth(1)
        .getByRole("button", { name: /Compare member.*7-tail Fuu/ })
        .click();
      const members = page.getByRole("tabpanel", {
        name: "Members",
        exact: true,
      });
      const received = members
        .locator(".fc-table")
        .getByRole("row")
        .filter({
          has: page.getByRole("rowheader", {
            name: /^Damage Rate .*Contribution/,
          }),
        });
      await expect(received.getByRole("cell").nth(0)).toHaveText("135%");
      await received.getByRole("button", { name: /^Damage Rate/ }).click();
      const sources = members.locator(".fc-breakdown");
      for (const origin of ["Self only", "Own aura received", "From teammates"])
        await expect(sources).toContainText(origin);
      await members
        .getByRole("combobox", { name: "Source", exact: true })
        .selectOption("exclusive");
      await expect(received.getByRole("cell").nth(0)).toHaveText("75%");
      await members
        .getByRole("combobox", { name: "Source", exact: true })
        .selectOption("all");
      await page.getByRole("button", { name: "Español", exact: true }).click();
      await page
        .getByRole("tab", { name: "Miembros", exact: true })
        .scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "formaciones-miembros.png") });
      await page.getByRole("tab", { name: "Equipo", exact: true }).click();
      await page.locator(".comparison-formations h1").scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "formaciones-equipo.png") });
      await page
        .getByRole("tab", { name: "Efectos y condiciones", exact: true })
        .click();
      const effects = page.getByRole("tabpanel", {
        name: "Efectos y condiciones",
      });
      await effects
        .locator("summary")
        .filter({ hasText: /Escuadra de Nezuko.*Acciones fuera del subtotal/ })
        .click();
      await expect(effects.locator(".fc-source:visible").first()).toBeVisible();
      assert.deepEqual(app.errors, []);
      console.log("Formation profile screenshots: " + suite);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: configured roster defense and hypothetical receiver coverage",
  { timeout: 150_000 },
  async () => {
    const { app } = await startWithComparisonCatalogue(
      "configured-defense",
      join(root, "data/intake/2026-11-13-update/package"),
    );
    try {
      const { page } = app;
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const catalogue = await ipc("list_ninjas");
      const left = [
        ["Shodai Hokage", "EARTH", "AW1"],
        ["Orochimaru (Akatsuki)", "EARTH", "BASE"],
        ["Awakened Mitsuki", "NONE", "BASE"],
        ["Otsutsuki Jigen", "EARTH", "AW1"],
      ];
      const right = [
        ["Uchiha Madara (Moon's Eye)", "FIRE", "AW1"],
        ["Hashirama-Madara", "FIRE", "AW1"],
        ["Shodai Hokage", "EARTH", "AW1"],
        ["Orochimaru (Akatsuki)", "FIRE", "BASE"],
      ];
      const save = async (name, roster) =>
        ipc("create_saved_formation", {
          name,
          formation: {
            next_member_id: 5,
            members: roster.map(([name, nature, awakening_stage], i) => ({
              member_id: i + 1,
              build: {
                profile: {
                  character_id: catalogue.find((n) => n.name === name).id,
                  nature,
                  awakening_stage,
                },
                equipment: {},
                accessories: {},
              },
            })),
          },
        });
      await save("CC Resist Formation", left);
      await save("CC Resist Madara", right);
      for (const nature of ["WIND", "NONE"]) {
        const mixed = structuredClone(right);
        mixed[0][1] = nature;
        await save("Mixed " + nature, mixed);
      }
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      await page
        .getByRole("button", { name: "Formations", exact: true })
        .click();
      const pick = async (name) => {
        const dialog = page.getByRole("dialog");
        await dialog
          .getByRole("combobox", { name: "Source", exact: true })
          .selectOption("saved");
        await dialog
          .getByRole("combobox", { name: "Item", exact: true })
          .fill(name);
        await dialog.getByRole("option", { name, exact: true }).click();
        await dialog
          .getByRole("button", { name: "Capture selections" })
          .click();
      };
      await pick("CC Resist Formation");
      await page.getByRole("button", { name: "Add alternative B" }).click();
      await pick("CC Resist Madara");
      const team = page.getByRole("tabpanel", { name: "Team", exact: true });
      const defense = team.getByRole("row").filter({
        has: page.getByRole("rowheader", {
          name: /^Physical Defense [▴▾] Allies$/i,
        }),
      });
      async function findDefense() {
        await team
          .getByRole("button", { name: "Accumulated", exact: true })
          .click();
        await expect(
          team.getByRole("combobox", { name: "Focus", exact: true }),
        ).toHaveValue("all");
        await expect(
          team.getByRole("combobox", { name: "Recipient", exact: true }),
        ).toHaveValue("all");
        const next = team
          .getByRole("navigation", { name: "Team", exact: true })
          .getByRole("button", { name: "Next" });
        while (
          !(await defense.count()) &&
          (await next.isVisible()) &&
          (await next.isEnabled())
        )
          await next.click();
        await expect(defense).toBeVisible();
      }
      await findDefense();
      await expect(defense.getByRole("cell").nth(0)).toHaveText(/50%\s*4 of 4/);
      await expect(defense.getByRole("cell").nth(1)).toHaveText(
        /105%\s*4 of 4/,
      );
      await expect(defense.getByRole("cell").nth(2)).toContainText("+55 pp");
      await defense.getByRole("button", { name: /^Physical Defense/i }).click();
      const details = team.locator(".fc-breakdown");
      await expect(details).toContainText("Shodai Hokage");
      await expect(details).toContainText("Uchiha Madara (Moon's Eye)");
      await team.getByRole("button", { name: "By receiver profile" }).click();
      await team
        .getByRole("combobox", { name: "Nature", exact: true })
        .selectOption("WATER");
      await findDefense();
      await expect(defense.getByRole("cell").nth(1)).toHaveText("85%");
      await team.getByRole("button", { name: "Configured members" }).click();
      for (const nature of ["WIND", "NONE"]) {
        const card = page.getByRole("article", { name: "B Alternative" });
        await card.getByRole("button", { name: /^Replace/ }).click();
        await pick("Mixed " + nature);
        await expect(card).toContainText("Mixed " + nature);
        await findDefense();
        await expect(defense.getByRole("cell").nth(1)).toHaveText(
          /105%\s*3 of 4\s*85%\s*1 of 4/,
        );
        await expect(defense.getByRole("cell").nth(2)).toContainText(
          "Varies by member",
        );
      }
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

async function startWithComparisonCatalogue(
  name,
  packageDirectory = join(root, "data/intake/package"),
) {
  const data = join(suite, name);
  await mkdir(data, { recursive: true });
  const importer = spawn(
    join(root, "target/debug/persistence.exe"),
    [
      "apply-package",
      join(data, "catalogue.sqlite"),
      "catalogue.json",
      packageDirectory,
    ],
    { cwd: root, stdio: ["ignore", "pipe", "pipe"] },
  );
  let output = "";
  importer.stdout.on("data", (b) => (output += b));
  importer.stderr.on("data", (b) => (output += b));
  const [code] = await once(importer, "exit");
  assert.equal(code, 0, output);
  return { data, app: await start(data, name) };
}

test(
  "real desktop: focus and customize a ninja comparison",
  { timeout: 180_000 },
  async () => {
    const { app } = await startWithComparisonCatalogue(
      "comparison-focus",
      process.env.UNLIMITED_NINJA_SMOKE_COMPARISON_PACKAGE,
    );
    try {
      const { page } = app;
      await page.setViewportSize({ width: 1440, height: 950 });
      const ninjas = await page.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("list_ninjas"),
      );
      const second = ninjas.some((n) => n.name === "Sesshomaru")
        ? "Sesshomaru"
        : "Awakened Mitsuki";
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      for (const [side, name] of [
        ["Left", "Naruto (6-tails mode)"],
        ["Right", second],
      ]) {
        await page
          .getByRole("button", { name: `Choose an item ${side}` })
          .click();
        const picker = page.getByRole("dialog");
        await picker
          .getByRole("combobox", { name: "Item", exact: true })
          .fill(name);
        await picker.getByRole("option", { name, exact: true }).click();
        await picker
          .getByRole("button", { name: "Capture selections" })
          .click();
      }
      const board = page.locator(".cmp-passives");
      const button = (name) => board.getByRole("button", { name, exact: true });
      const focus = board.getByRole("combobox", { name: "Focus" });
      await focus.selectOption("offense");
      await expect(
        board.getByRole("columnheader", { name: second, exact: true }),
      ).toBeVisible();
      const eyes = board.getByRole("button", { name: /^Hide / });
      const eyeName = await eyes.first().getAttribute("aria-label");
      const count = await button(eyeName).count();
      await eyes.first().click();
      await expect(button("Show hidden rows (1)")).toBeVisible();
      await expect(eyes.first()).toBeFocused();
      await page.getByRole("button", { name: "Swap", exact: true }).click();
      await expect(board.getByRole("columnheader").nth(1)).toHaveText(second);
      await expect(focus).toHaveValue("offense");
      await expect(button("Show hidden rows (1)")).toBeVisible();
      await expect(button(eyeName)).toHaveCount(count - 1);
      await button("Show hidden rows (1)").click();
      await expect(button(eyeName)).toHaveCount(count);
      await button("Accumulated").click();
      await expect(focus).toHaveValue("offense");
      const policy = board.getByRole("combobox", { name: "Conditions" });
      await policy.selectOption({ label: "With requirements met" });
      await eyes.first().click();
      await policy.selectOption({ label: "As configured" });
      await expect(button("Show hidden rows (1)")).toHaveCount(0);
      await board.getByRole("checkbox", { name: "Only differences" }).check();
      await eyes.last().click();
      await board.getByRole("table").scrollIntoViewIfNeeded();
      await board.screenshot({ path: join(suite, "comparison-offense.png") });
      await page.setViewportSize({ width: 780, height: 680 });
      await board.scrollIntoViewIfNeeded();
      const controls = board.locator(".cmp-table-filters");
      const fits = await controls.evaluate(
        (el) =>
          el.scrollWidth <= el.clientWidth + 1 &&
          el.getBoundingClientRect().right <= innerWidth + 1,
      );
      assert.ok(
        fits,
        "recipient and theme controls fit in the narrow viewport",
      );
      await board.screenshot({
        path: join(suite, "comparison-offense-narrow.png"),
      });
      const help = board.getByRole("button", {
        name: "Help with comparison modes and conditions",
      });
      await help.focus();
      await page.keyboard.press("Enter");
      await expect(
        page.getByRole("region", {
          name: "Help with comparison modes and conditions",
        }),
      ).toContainText("Bonuses must work together");
      await page.keyboard.press("Escape");
      await expect(help).toBeFocused();
      await button("Reset filters").click();
      await expect(focus).toHaveValue("all");
      await board
        .getByRole("combobox", { name: "Accumulated view" })
        .selectOption("layers");
      await focus.selectOption("offense");
      await expect(
        board
          .getByRole("rowheader")
          .filter({ hasText: "amplification" })
          .first(),
      ).toBeVisible();
      await expect(
        board.getByRole("rowheader").filter({ hasText: "Attack" }).first(),
      ).toBeVisible();
      await board.screenshot({ path: join(suite, "mixed-offense-narrow.png") });
      await board.getByRole("checkbox", { name: "Damage layers only" }).check();
      await focus.selectOption("defense");
      await expect(board.getByRole("rowheader").first()).toContainText(
        /protection/i,
      );
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: nominal comparison of AW1 Mitsuki and Susano",
  { timeout: 180_000 },
  async () => {
    const { app } = await startWithComparisonCatalogue("comparison-nominal");
    try {
      const { page } = app;
      await page.setViewportSize({ width: 1440, height: 1000 });
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      for (const [side, name] of [
        ["Left", "Awakened Mitsuki"],
        ["Right", "Susano Itachi&Sasuke"],
      ]) {
        await page
          .getByRole("button", { name: `Choose an item ${side}` })
          .click();
        const dialog = page.getByRole("dialog");
        await dialog
          .getByRole("combobox", { name: "Item", exact: true })
          .fill(name);
        await dialog.getByRole("option", { name, exact: true }).click();
        await dialog
          .getByRole("combobox", { name: "Variant / awakening" })
          .selectOption("AW1");
        await dialog
          .getByRole("button", { name: "Capture selections" })
          .click();
      }
      const board = page.locator(".cmp-passives");
      const button = (name) => board.getByRole("button", { name, exact: true });
      await expect(button("Individual")).toHaveAttribute(
        "aria-pressed",
        "true",
      );
      await expect(button("All")).toHaveAttribute("aria-pressed", "true");
      await button("Accumulated").click();
      const statRow = (name, audience) =>
        board.getByRole("row").filter({
          has: page
            .getByRole("rowheader")
            .filter({ hasText: name })
            .filter({ hasText: audience }),
        });
      const teamAttack = statRow(/^AttackAll allies/, /including self/);
      await expect(teamAttack).toHaveCount(1);
      await expect(teamAttack).toContainText("25%");
      await expect(teamAttack).toContainText("30%");
      const otherAir = statRow(/^Avoid Injury Rate/, /Other allies/);
      await expect(otherAir).toHaveCount(1);
      await expect(otherAir).toContainText("40%");
      await otherAir
        .getByRole("button", { name: /Sources & breakdown/ })
        .click();
      let cases = page.getByRole("dialog");
      await expect(
        cases.getByRole("button", { name: /Except.*0%.*0%.*Tie/ }),
      ).toBeVisible();
      await page.keyboard.press("Escape");
      const reading = board.getByRole("combobox", { name: "Accumulated view" });
      const layersOnly = board.getByRole("checkbox", {
        name: "Damage layers only",
      });
      await reading.selectOption("layers");
      await button("Self").click();
      await expect(statRow(/^DR\/AIR protection/, /Self/)).toContainText(
        "125 nominal pts",
      );
      await expect(statRow(/^Avoid Injury Rate/, /Self/)).toHaveCount(0);
      await expect(statRow(/^AttackSelf/, /Self/)).toContainText("25%");
      await board.screenshot({ path: join(suite, "mixed-damage-layers.png") });
      await button("All").click();
      await layersOnly.check();
      const allies = statRow(/^DR\/AIR protection/, /Other allies/);
      await expect(allies).toHaveCount(1);
      await expect(allies).toContainText("0 or 40 nominal pts");
      await expect(allies).toContainText(
        "Awakened Mitsuki contributes more in every case",
      );
      await expect(
        statRow(/^Final damage protection/, /All allies/),
      ).toContainText("35 nominal pts");
      await allies.getByRole("button", { name: /Sources & breakdown/ }).click();
      cases = page.getByRole("dialog");
      await expect(
        cases.getByRole("button", { name: /Except.*Mitsuki \+50/ }),
      ).toBeVisible();
      await cases.getByRole("button", { name: /Water.*Mitsuki \+10/ }).click();
      await expect(cases).toContainText("Damage Rate");
      await page.keyboard.press("Escape");
      await page.screenshot({
        path: join(suite, "nominal-all-recipients.png"),
      });
      for (let swap = 0; swap < 2; swap++) {
        await page.getByRole("button", { name: "Swap", exact: true }).click();
        await expect(board.getByRole("columnheader").nth(1)).toHaveText(
          swap ? "Awakened Mitsuki" : "Susano Itachi&Sasuke",
        );
        await expect(reading).toHaveValue("layers");
        const amounts = allies.getByRole("cell");
        await expect(amounts.nth(swap)).toHaveText("0 or 40 nominal pts");
        await expect(amounts.nth(1 - swap)).toHaveText("50 nominal pts");
        await expect(allies).toContainText(
          "Awakened Mitsuki contributes more in every case",
        );
      }
      await reading.selectOption("stats");
      await button("Self").click();
      await board
        .getByRole("combobox", { name: "Conditions" })
        .selectOption("potential");
      const air = board
        .getByRole("row")
        .filter({ hasText: "Avoid Injury Rate" });
      await expect(air).toContainText("75%");
      await expect(air).toContainText("115%");
      await reading.selectOption("layers");
      const protection = board
        .getByRole("row")
        .filter({ hasText: "DR/AIR protection" });
      await expect(protection).toHaveCount(1);
      await expect(protection).toContainText("125 nominal pts");
      await expect(protection).toContainText("115 nominal pts");
      const open = protection.getByRole("button", {
        name: /Sources & breakdown/,
      });
      await open.click();
      const panel = page.getByRole("dialog");
      await expect(panel).toContainText("50 nominal pts");
      await expect(panel).toContainText("40 nominal pts");
      await expect(panel).toContainText("Damage Rate");
      const original = panel.getByRole("button", {
        name: /Avoid Injury Rate.*75%.*115%/,
      });
      await expect(original).toContainText("Susano Itachi&Sasuke +40 pp");
      await original.click();
      await expect(panel).toContainText("115%");
      const bounds = await panel.boundingBox();
      assert.ok(bounds && bounds.x > 0 && bounds.x + bounds.width >= 1438);
      await page.keyboard.press("Escape");
      await expect(open).toBeFocused();
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: comparison contribution profiles preserve known Nature magnitudes",
  { timeout: 180_000 },
  async () => {
    const { data, app } = await startWithComparisonCatalogue(
      "comparison-profiles",
    );
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1440, height: 1000 });
      await page.getByRole("button", { name: "Compare", exact: true }).click();
      const before = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      for (const [side, name] of [
        ["A", "Orochimaru (Akatsuki)"],
        ["B", "Uchiha Hikari"],
      ]) {
        await page
          .getByRole("button", {
            name: `Choose an item ${side === "A" ? "Left" : "Right"}`,
          })
          .click();
        const dialog = page.getByRole("dialog");
        await dialog
          .getByRole("combobox", { name: "Item", exact: true })
          .fill(name);
        await dialog.getByRole("option", { name, exact: true }).click();
        await dialog
          .getByRole("combobox", { name: "Variant / awakening" })
          .selectOption("BASE");
        await dialog
          .getByRole("button", { name: "Capture selections" })
          .click();
      }
      await page
        .getByRole("tab", { name: "Technical detail", exact: true })
        .click();
      await page.getByRole("tab", { name: "Stats", exact: true }).click();
      const panel = page.getByRole("tabpanel", { name: "Stats", exact: true });
      const row = panel
        .getByRole("region", {
          name: "Resistance to Ignore Defense",
          exact: true,
        })
        .locator("table")
        .first()
        .locator("tbody tr")
        .first();
      await expect(row).toContainText("20%");
      await expect(row).toContainText("45%");
      await expect(row).toContainText("+25 pp");
      await expect(row).toContainText("Different Nature coverage");
      await expect(row).not.toContainText("Unknown");
      await row.getByText("Sources & breakdown", { exact: true }).click();
      const details = page.getByRole("dialog");
      await expect(details.getByText("Shared", { exact: true })).toBeVisible();
      await expect(details).toContainText("Water");
      await expect(details).toContainText("Earth");
      await page.screenshot({
        path: join(suite, "comparison-profile-natures.png"),
      });
      await page.keyboard.press("Escape");
      const cc = panel.getByRole("region", {
        name: "CC Resistance equivalent",
        exact: true,
      });
      await expect(cc.locator("table").first().locator("tbody tr")).toHaveCount(
        1,
      );
      await expect(cc).toContainText("0 pp");
      await expect(cc).toContainText("Defensive equivalent");
      await expect(cc).toContainText("Self eligible with compatible Nature");
      await expect(
        panel
          .locator(".comparison-stat-groups")
          .getByRole("heading", { name: "Control Rate", exact: true }),
      ).toHaveCount(0);
      await cc.scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "comparison-cc-equivalent.png"),
      });
      const avoid = panel.getByRole("region", {
        name: "Avoid Injury Rate",
        exact: true,
      });
      const rows = avoid.locator("table").first().locator("tbody tr");
      await expect(rows).toHaveCount(2);
      const baseline = rows.filter({
        hasText:
          "Baseline · Orochimaru (Akatsuki) is not the ally with the lowest current HP",
      });
      const selected = rows.filter({
        hasText:
          "If Orochimaru (Akatsuki) is the ally with the lowest current HP",
      });
      await expect(baseline).toContainText("75%");
      await expect(baseline).toContainText("80%");
      await expect(baseline).toContainText("+5 pp");
      await expect(selected).toContainText("125%");
      await expect(selected).toContainText("80%");
      await expect(selected).toContainText("-45 pp");
      await avoid.scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "comparison-lowest-hp-scenarios.png"),
      });
      await page.getByRole("tab", { name: "Changes", exact: true }).click();
      await expect(
        page
          .getByRole("tabpanel", { name: "Changes", exact: true })
          .getByRole("region", {
            name: "Resistance to Ignore Defense",
            exact: true,
          }),
      ).toContainText("+25 pp");
      await page
        .getByRole("tab", { name: "Effects & Actions", exact: true })
        .click();
      const effectsPanel = page.getByRole("tabpanel", {
        name: "Effects & Actions",
        exact: true,
      });
      const equivalent = effectsPanel
        .getByText("Source of the defensive CC equivalent", { exact: true })
        .first();
      const next = effectsPanel
        .getByRole("navigation", { name: "Effects & Actions", exact: true })
        .getByRole("button", { name: "Next" });
      while (
        !(await equivalent.isVisible()) &&
        (await next.count()) &&
        (await next.isEnabled())
      )
        await next.click();
      await expect(equivalent).toBeVisible();
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      console.log(`Contribution profile screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: unified complete-set discovery",
  { timeout: 120_000 },
  async () => {
    const data = join(suite, "complete-sets");
    await mkdir(data, { recursive: true });
    const importer = spawn(
      join(root, "target/debug/persistence.exe"),
      [
        "apply-package",
        join(data, "catalogue.sqlite"),
        "catalogue.json",
        join(root, "data/intake/package"),
      ],
      { cwd: root, stdio: ["ignore", "pipe", "pipe"] },
    );
    let output = "";
    importer.stdout.on("data", (b) => (output += b));
    importer.stderr.on("data", (b) => (output += b));
    const [code] = await once(importer, "exit");
    assert.equal(code, 0, output);
    const app = await start(data, "complete-sets");
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1280, height: 850 });
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const before = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      const query = {
        kind: "EQUIPMENT",
        profiles: ["TANKING", "ANTI_CONTROL"],
        min_band: "HIGH",
        layer: null,
        match_count: null,
      };
      const equipment = await ipc("discover_complete_sets", { request: query });
      assert.equal(equipment.evaluated, 55);
      assert.ok(equipment.total > 0);
      const accessories = await ipc("discover_complete_sets", {
        request: { ...query, kind: "ACCESSORY" },
      });
      assert.equal(accessories.evaluated, 49);
      assert.ok(accessories.total > 0);
      const pain = await ipc("explain_complete_set", {
        id: "equipment_set:pain",
        request: { ...query, profiles: ["TANKING"] },
      });
      assert.equal(pain.card.requirements[0].band, "VERY_HIGH");
      assert.equal(
        pain.values.find((v) => v.metric === "DEFENSE_PHYSICAL").general_floor,
        150,
      );
      assert.equal(
        pain.values.find((v) => v.metric === "WEAKEN_ENEMY_ATTACK")
          .general_floor,
        30,
      );
      const truth = await ipc("explain_complete_set", {
        id: "equipment_set:truth_seeking",
        request: { ...query, profiles: ["DAMAGE"] },
      });
      assert.equal(truth.card.requirements[0].band, "EXCEPTIONAL");
      assert.equal(
        truth.values.find((v) => v.metric === "ATTACK").general_floor,
        50,
      );
      const tankAtkDef = await ipc("discover_complete_sets", {
        request: {
          ...query,
          kind: "ACCESSORY",
          profiles: ["TANKING"],
          layer: "ATTACK_DEFENSE",
        },
      });
      const three = tankAtkDef.cards.filter((c) =>
        [
          "accessory_set:flamvell",
          "accessory_set:yaksa",
          "accessory_set:sand_burial",
        ].includes(c.entity.id),
      );
      assert.deepEqual(
        three.map((c) => c.entity.id),
        [
          "accessory_set:flamvell",
          "accessory_set:yaksa",
          "accessory_set:sand_burial",
        ],
      );
      assert.ok(three.every((c) => c.requirements[0].band === "VERY_HIGH"));
      assert.ok(
        Math.abs(three[0].atk_def_tie_break.index - Math.sqrt(100 / 37.5)) <
          1e-9,
      );
      await page
        .getByRole("navigation", { name: "LIBRARY" })
        .getByRole("button", { name: /Guided Discovery/ })
        .click();
      await expect(
        page.getByRole("button", { name: "Current Profiles", exact: true }),
      ).toHaveCount(0);
      await expect(
        page.getByRole("button", { name: "Mechanical Impact", exact: true }),
      ).toHaveCount(0);
      await page.getByLabel("Layer", { exact: true }).selectOption("DR_AIR");
      await page.getByRole("radio", { name: "Equipment", exact: true }).click();
      const gear = page.getByRole("region", {
        name: "Complete set discovery",
        exact: true,
      });
      await expect(
        gear.getByRole("button", { name: "Enemies", exact: true }),
      ).toBeDisabled();
      await gear
        .getByRole("checkbox", { name: "Anti-Control", exact: true })
        .check();
      await gear
        .getByRole("button", { name: "High or better", exact: true })
        .click();
      await expect(gear.locator(".gd-card-title h3").first()).toHaveText(
        equipment.cards[0].entity.name,
      );
      const first = gear.locator(".gd-card").first();
      await expect(first).toContainText("Wearer · Tanking");
      await expect(first).toContainText("Wearer · Anti-Control");
      await first.getByRole("button", { name: /Why\?/ }).click();
      await expect(gear.getByRole("article")).toContainText(
        "Maximum recorded refinement",
      );
      await expect(gear.getByRole("article")).toContainText(
        "Weaken Enemy Attack (wearer suppression)",
      );
      await expect(gear.getByRole("article")).toContainText(
        "Adjusted percentile",
      );
      await page.screenshot({
        path: join(suite, "complete-sets-equipment.png"),
      });
      await gear
        .getByRole("button", { name: "Close Why?", exact: true })
        .click();
      await gear
        .getByRole("checkbox", { name: "State Application", exact: true })
        .check();
      await gear.getByRole("button", { name: "Enemies", exact: true }).click();
      await expect(
        gear.getByRole("button", { name: "Enemies", exact: true }),
      ).toHaveAttribute("aria-pressed", "true");
      await page
        .getByRole("radio", { name: "Accessories", exact: true })
        .click();
      const acc = page.getByRole("region", {
        name: "Complete set discovery",
        exact: true,
      });
      await acc
        .getByLabel("Layer", { exact: true })
        .selectOption("ATTACK_DEFENSE");
      await expect(acc.locator(".gd-card-title h3").first()).toHaveText(
        "Flamvell",
      );
      await acc
        .locator(".gd-card")
        .first()
        .getByRole("button", { name: /Why\?/ })
        .click();
      await expect(acc.getByRole("article")).toContainText(
        "ATK/DEF tie-break: √(2.67 × 1) = 1.63",
      );
      await acc.getByText(/ATK\/DEF tie-break:/).scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "complete-sets-atkdef-tie-break.png"),
      });
      await acc
        .getByRole("button", { name: "Close Why?", exact: true })
        .click();
      await acc
        .getByRole("checkbox", { name: "Tanking", exact: true })
        .uncheck();
      await acc
        .getByRole("checkbox", { name: "State Application", exact: true })
        .check();
      await acc
        .getByRole("button", { name: "Both sides", exact: true })
        .click();
      await acc
        .getByRole("button", { name: "Minor or better", exact: true })
        .click();
      await expect(acc.locator(".gd-card").first()).toContainText(
        "Your side · State Application",
      );
      await expect(acc.locator(".gd-card").first()).toContainText(
        "Enemies · State Application",
      );
      await acc
        .locator(".gd-card")
        .first()
        .getByRole("button", { name: /Why\?/ })
        .click();
      await expect(acc.getByRole("article")).toContainText(
        "State applications",
      );
      const stateHelp = acc
        .locator(".gear-state-evidence strong .status-help-trigger")
        .first();
      await stateHelp.scrollIntoViewIfNeeded();
      await stateHelp.hover();
      await expect(page.getByRole("tooltip")).toBeVisible();
      await page.mouse.move(250, 180);
      await page.screenshot({
        path: join(suite, "complete-sets-accessory-states.png"),
      });
      await page.evaluate(() =>
        document.querySelector('button[aria-label="Español"]').click(),
      );
      await expect(
        page.getByRole("heading", {
          name: "Descubrimiento guiado",
          exact: true,
        }),
      ).toBeVisible();
      await expect(
        page.getByRole("checkbox", {
          name: "Aplicación de estados",
          exact: true,
        }),
      ).toBeChecked();
      await page.screenshot({ path: join(suite, "complete-sets-spanish.png") });
      await page.evaluate(() =>
        document.querySelector('button[aria-label="English"]').click(),
      );
      await acc
        .getByRole("button", { name: "Close Why?", exact: true })
        .click();
      await page.getByRole("radio", { name: "Ninjas", exact: true }).click();
      await expect(
        page
          .getByRole("region", {
            name: "Mechanical Impact discovery",
            exact: true,
          })
          .getByLabel("Layer", { exact: true }),
      ).toHaveValue("DR_AIR");
      await page.getByRole("radio", { name: "Equipment", exact: true }).click();
      await expect(
        page.getByRole("checkbox", { name: "State Application", exact: true }),
      ).toBeChecked();
      await expect(
        page.getByRole("button", { name: "Enemies", exact: true }),
      ).toHaveAttribute("aria-pressed", "true");
      await page
        .getByRole("button", { name: "Advanced Filters →", exact: true })
        .click();
      await page
        .getByRole("navigation", { name: "LIBRARY" })
        .getByRole("button", { name: /Guided Discovery/ })
        .click();
      await expect(
        page.getByRole("checkbox", { name: "State Application", exact: true }),
      ).toBeChecked();
      await expect(
        page.getByRole("button", { name: "Enemies", exact: true }),
      ).toHaveAttribute("aria-pressed", "true");
      await page.setViewportSize({ width: 960, height: 640 });
      await page.screenshot({ path: join(suite, "complete-sets-compact.png") });
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      console.log(`Complete-set discovery screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: EN ES switch preserves live UI state, game text, requests and the saved preference",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "ui-language");
    const profile = "ui-language";
    let app = await start(data, profile);
    try {
      const page = app.page;
      await page.setViewportSize({ width: 1280, height: 850 });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      await page.evaluate(() => {
        window.__languageSmokeCalls = [];
        const invoke = window.__TAURI_INTERNALS__.invoke;
        window.__TAURI_INTERNALS__.invoke = (command, args, options) => {
          window.__languageSmokeCalls.push({ command, args });
          return invoke(command, args, options);
        };
      });
      const calls = () =>
        page.evaluate(() => window.__languageSmokeCalls.length);
      const english = page.getByRole("button", {
        name: "English",
        exact: true,
      });
      const spanish = page.getByRole("button", {
        name: "Español",
        exact: true,
      });
      await expect(english).toHaveAttribute("aria-pressed", "true");
      const pages = page.getByRole("group", { name: "Catalogue pages" });
      const nextPage = pages.getByRole("button", { name: "Next", exact: true });
      const currentPage = (await nextPage.isEnabled()) ? 2 : 1;
      if (currentPage === 2) await nextPage.click();
      const names = await page.locator(".entity-list strong").allTextContents();
      const catalogueCalls = await calls();
      await page.screenshot({ path: join(suite, "language-library-en.png") });
      await spanish.click();
      await expect(page.locator("html")).toHaveAttribute("lang", "es");
      await expect(
        page.getByRole("group", { name: "Páginas del catálogo" }),
      ).toContainText(`Página ${currentPage} de`);
      assert.deepEqual(
        await page.locator(".entity-list strong").allTextContents(),
        names,
      );
      assert.equal(await calls(), catalogueCalls);
      await page.screenshot({ path: join(suite, "language-library-es.png") });
      await page.getByRole("searchbox").fill("Natsu");
      await page.getByRole("button", { name: /Natsu Dragneel/ }).click();
      await expect(
        page.getByRole("heading", { name: "Blaze Dragon King Mode" }),
      ).toBeVisible();
      const originals = await page.locator(".original-text").allTextContents();
      assert.ok(originals.length > 0);
      await page
        .getByRole("button", { name: "Vista previa de habilidad" })
        .click();
      await expect(
        page.getByRole("dialog", { name: "Vista previa de habilidad" }),
      ).toBeVisible();
      const modalCalls = await calls();
      // A native modal blocks pointer access to the topbar. Dispatch the selector's
      // normal event to verify that its handler also preserves an already open modal.
      await page.evaluate(() =>
        document.querySelector('button[aria-label="English"]').click(),
      );
      await expect(
        page.getByRole("dialog", { name: "Skill Preview" }),
      ).toBeVisible();
      assert.equal(await calls(), modalCalls);
      assert.deepEqual(
        await page.locator(".original-text").allTextContents(),
        originals,
      );
      await page.getByRole("button", { name: "Close", exact: true }).click();
      await page.getByRole("tab", { name: "Structured Effects" }).click();
      await page
        .getByRole("combobox", { name: /Rows per page/ })
        .selectOption("25");
      const detailCalls = await calls();
      await spanish.click();
      await expect(
        page.getByRole("tab", { name: "Efectos estructurados" }),
      ).toHaveAttribute("aria-selected", "true");
      await expect(
        page.getByRole("columnheader", { name: "Estadística / Efecto" }),
      ).toBeVisible();
      await expect(
        page.getByRole("combobox", { name: /Filas por página/ }),
      ).toHaveValue("25");
      assert.equal(await calls(), detailCalls);
      await english.click();

      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const library = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      await library.getByRole("searchbox").fill("Izanami Kunai");
      await library
        .getByRole("button", { name: "Add Izanami Kunai", exact: true })
        .click();
      await library
        .getByRole("button", { name: "R1 Izanami Kunai", exact: true })
        .click();
      const weapon = page
        .locator(".slot-card")
        .filter({ hasText: "Izanami Kunai" });
      await expect(weapon).toContainText("Izanami Kunai");
      await expect(weapon.getByRole("combobox")).toHaveValue("R1");
      await expect(page.getByText("Evaluating selections...")).toHaveCount(0);
      await library
        .getByRole("combobox", { name: "Filter by set" })
        .selectOption("Izanami");
      const builderCalls = await calls();
      await spanish.click();
      const translatedLibrary = page.getByRole("region", {
        name: "Biblioteca de equipamiento",
        exact: true,
      });
      await expect(translatedLibrary.getByRole("searchbox")).toHaveValue(
        "Izanami Kunai",
      );
      await expect(
        translatedLibrary.getByRole("combobox", {
          name: "Filtrar por conjunto",
        }),
      ).toHaveValue("Izanami");
      await expect(weapon.getByRole("combobox")).toHaveValue("R1");
      assert.equal(await calls(), builderCalls);
      await page.screenshot({ path: join(suite, "language-builder-es.png") });
      await english.click();

      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await expect(page.getByTestId("pool-scope")).toBeVisible();
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption("stat:attack");
      await page.getByLabel("Value 1", { exact: true }).fill("40");
      await page
        .getByRole("button", { name: "Generate combinations", exact: true })
        .click();
      await expect(
        page.getByText("The whole pool was searched."),
      ).toBeVisible();
      const resultCounts = await page.getByTestId("result-counts").innerText();
      const resultTotal = await page
        .getByRole("listitem", { name: /^Combination \d+$/ })
        .count();
      assert.ok(resultTotal > 0);
      const generatorCalls = await calls();
      await spanish.click();
      await expect(
        page.getByLabel("Estadística 1", { exact: true }),
      ).toHaveValue("stat:attack");
      await expect(
        page
          .getByLabel("Estadística 1", { exact: true })
          .locator("option:checked"),
      ).toHaveText("Ataque");
      await expect(page.getByLabel("Valor 1", { exact: true })).toHaveValue(
        "40",
      );
      await expect(
        page.getByRole("listitem", { name: /^Combinación \d+$/ }),
      ).toHaveCount(resultTotal);
      await expect(
        page.getByRole("button", {
          name: "Generar combinaciones",
          exact: true,
        }),
      ).toBeVisible();
      assert.equal(await calls(), generatorCalls);
      await page.screenshot({ path: join(suite, "language-generator-es.png") });
      await page.setViewportSize({ width: 900, height: 600 });
      await page.screenshot({
        path: join(suite, "language-generator-es-900.png"),
      });
      const selector = page.locator(".language-switch");
      const bounds = await selector.boundingBox();
      assert.ok(bounds && bounds.x >= 0 && bounds.x + bounds.width <= 900);
      await english.click();
      await expect(page.getByTestId("result-counts")).toHaveText(resultCounts);
      assert.equal(await calls(), generatorCalls);
      await spanish.click();
      await page
        .getByRole("button", { name: "Generador de Ninja", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Añadir criterio", exact: true })
        .click();
      await page
        .getByLabel("Estadística 1", { exact: true })
        .selectOption("stat:agility");
      await expect(
        page
          .getByLabel("Estadística 1", { exact: true })
          .locator("option:checked"),
      ).toHaveText("Agilidad");
      await expect(page.getByLabel("Fuego", { exact: true })).toBeVisible();
      const ninjaControlCalls = await calls();
      await english.click();
      await expect(page.getByLabel("Stat 1", { exact: true })).toHaveValue(
        "stat:agility",
      );
      assert.equal(await calls(), ninjaControlCalls);
      await spanish.click();
      await page.screenshot({
        path: join(suite, "language-ninja-generator-es-900.png"),
      });
      await page.setViewportSize({ width: 1280, height: 850 });
      await page.screenshot({
        path: join(suite, "language-ninja-generator-es.png"),
      });
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Descubrimiento guiado/ })
        .click();
      await expect(
        page.getByRole("button", { name: "Alto o superior", exact: true }),
      ).toBeVisible();
      await expect(page.getByLabel("Rol", { exact: true })).toBeVisible();
      await page.screenshot({ path: join(suite, "language-discovery-es.png") });
      await page.reload();
      await expect(spanish).toHaveAttribute("aria-pressed", "true");
      await expect(page.locator("html")).toHaveAttribute("lang", "es");
      await expect(
        page.getByRole("button", {
          name: "Constructor de equipamiento",
          exact: true,
        }),
      ).toBeVisible();
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(app.errors, []);
      await app.close();
      app = await start(data, profile);
      await expect(
        app.page.getByRole("button", { name: "Español", exact: true }),
      ).toHaveAttribute("aria-pressed", "true");
      await expect(
        app.page.getByRole("button", {
          name: "Constructor de equipamiento",
          exact: true,
        }),
      ).toBeVisible();
      await app.page
        .getByRole("button", { name: "English", exact: true })
        .click();
      await expect(
        app.page.getByRole("button", {
          name: "Equipment Builder",
          exact: true,
        }),
      ).toBeVisible();
      assert.deepEqual(app.errors, []);
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      console.log(`EN/ES desktop review: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: Spanish mechanical details preserve selected evidence and original game text",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "mechanical-es");
    await mkdir(data, { recursive: true });
    const importer = spawn(
      join(root, "target/debug/persistence.exe"),
      [
        "apply-package",
        join(data, "catalogue.sqlite"),
        "catalogue.json",
        join(root, "data/intake/package"),
      ],
      { cwd: root, stdio: ["ignore", "pipe", "pipe"], windowsHide: true },
    );
    let output = "";
    importer.stdout.on("data", (b) => (output += b));
    importer.stderr.on("data", (b) => (output += b));
    const [code] = await once(importer, "exit");
    assert.equal(code, 0, output);
    const app = await start(data, "mechanical-es");
    try {
      const page = app.page;
      const before = await readFile(join(data, "catalogue.sqlite"));
      await page.getByRole("button", { name: "Español", exact: true }).click();
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Descubrimiento guiado/ })
        .click();
      await expect(
        page.getByRole("checkbox", { name: "Tanqueo", exact: true }),
      ).toBeChecked();
      await expect(
        page.locator(".mechanical-result-list .gd-card").first(),
      ).toBeVisible({ timeout: 30_000 });
      const policy = page.locator(".mechanical-policy");
      await policy.locator("summary").click();
      await expect(policy).toContainText(
        "Coincidencia flexibiliza la intensidad, nunca la presencia",
      );
      await policy.scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "language-refine-details-es.png"),
      });
      await policy.locator("summary").click();
      await page.locator(".mechanical-result-list .gd-why").first().click();
      const why = page.getByRole("article", {
        name: /Explicación mecánica de/,
      });
      await expect(why).toBeVisible({ timeout: 30_000 });
      await expect(why).toContainText(
        "Los mínimos generales son variaciones nominales garantizadas",
      );
      const selected = why.getByLabel("Caso de destinatario / naturaleza");
      if ((await selected.locator("option").count()) > 1)
        await selected.selectOption("1");
      const selectedValue = await selected.inputValue();
      const headings = await why.locator("th").allTextContents();
      const originals = await why.locator("q").allTextContents();
      await page.evaluate(() => {
        window.__detailsLanguageCalls = [];
        const invoke = window.__TAURI_INTERNALS__.invoke;
        window.__TAURI_INTERNALS__.invoke = (command, args, options) => {
          window.__detailsLanguageCalls.push({ command, args });
          return invoke(command, args, options);
        };
      });
      await page.getByRole("button", { name: "English", exact: true }).click();
      const englishWhy = page.getByRole("article", { name: /Mechanical Why/ });
      await expect(
        englishWhy.getByLabel("Recipient / Nature witness"),
      ).toHaveValue(selectedValue);
      assert.deepEqual(
        await englishWhy.locator("q").allTextContents(),
        originals,
      );
      await page.getByRole("button", { name: "Español", exact: true }).click();
      await expect(selected).toHaveValue(selectedValue);
      assert.deepEqual(await why.locator("th").allTextContents(), headings);
      assert.equal(
        await page.evaluate(() => window.__detailsLanguageCalls.length),
        0,
      );
      await page.getByText("Afinar", { exact: true }).click();
      await page.setViewportSize({ width: 1280, height: 850 });
      await why.evaluate((el) => (el.scrollTop = 0));
      await page.screenshot({
        path: join(suite, "language-why-details-es.png"),
      });
      await page.setViewportSize({ width: 900, height: 600 });
      await page.screenshot({
        path: join(suite, "language-why-details-es-900.png"),
      });
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
      console.log(`Spanish mechanical details review: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: Collections freeze pools across edits, deletion and session rebuild",
  { timeout: 120_000 },
  async () => {
    const data = join(suite, "collections");
    const app = await start(data, "collections");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      const ipc = async (command, args) => {
        const reply = await page.evaluate(
          async ({ command, args }) => {
            try {
              return {
                ok: true,
                value: await window.__TAURI_INTERNALS__.invoke(command, args),
              };
            } catch (error) {
              return { ok: false, error };
            }
          },
          { command, args },
        );
        if (!reply.ok)
          throw Object.assign(new Error(reply.error.message), reply.error);
        return reply.value;
      };

      await page.getByRole("button", { name: /Collections$/ }).click();
      await page.getByRole("tab", { name: "Equipment" }).click();
      await page.getByRole("button", { name: "New Collection" }).click();
      await page.getByLabel("Name", { exact: true }).fill("Smoke owned");
      await page.getByRole("button", { name: "Create", exact: true }).click();
      await expect(
        page.getByRole("heading", { name: "Smoke owned" }),
      ).toBeVisible();
      await page
        .getByLabel("Stages for Izanami", { exact: true })
        .selectOption("E:R1");
      await page
        .getByRole("button", { name: "Add Izanami", exact: true })
        .click();
      await expect(
        page.getByLabel("Stages of Izanami", { exact: true }),
      ).toHaveValue("E:R1");
      const [equipment] = await ipc("list_collections", {
        domain: "EQUIPMENT",
      });
      assert.equal(equipment.members.length, 1);
      assert.deepEqual(equipment.members[0].usable_stages, ["R1"]);
      const source = { type: "COLLECTION", id: equipment.id };

      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await page
        .getByRole("combobox", { name: "Equipment Candidate source" })
        .selectOption(`C:${equipment.id}`);
      await expect(page.getByTestId("source-summary")).toContainText(
        "1/1 members usable",
      );
      await expect(page.getByTestId("pool-scope")).toContainText(
        "Candidates: Collection: Smoke owned",
      );
      await page.getByLabel("Value 1", { exact: true }).fill("0");
      await page
        .getByRole("button", { name: "Generate combinations", exact: true })
        .click();
      await expect(page.getByTestId("frozen-pool")).toContainText(
        "Collection: Smoke owned",
      );
      await page.getByRole("button", { name: /Find maximum for/ }).click();
      await expect(
        page.getByRole("region", { name: "Single-stat maximum" }),
      ).toContainText("Collection: Smoke owned");

      const eqQuery = {
        match_mode: "ALL",
        criteria: [
          {
            stat_id: "stat:damage_rate",
            kind: null,
            comparator: "GTE",
            value: 0,
          },
        ],
        compositions: [[6]],
      };
      let eq = await ipc("start_equipment_search", {
        request: { query: eqQuery, source, limit: 10 },
      });
      while (eq.progress?.status === "RUNNING") {
        eq = await ipc("advance_equipment_search", {
          request: { session: eq.session },
        });
      }
      assert.equal(eq.progress?.status, "COMPLETE");
      assert.ok(eq.combinations.length > 0);
      const accessories = await ipc("create_collection", {
        domain: "ACCESSORY",
        name: "Smoke owned",
      });
      await ipc("add_collection_member", {
        id: accessories.id,
        member: {
          content_id: "accessory_set:izanami",
          stage_policy: { type: "EXACT_STAGE", stage: "R1" },
        },
      });
      const accQuery = {
        match_mode: "ALL",
        criteria: [
          {
            stat_id: "stat:control_resistance",
            kind: null,
            comparator: "GTE",
            value: 0,
          },
        ],
        source: "SET_BONUSES",
        relevance: "ANY_VALID",
      };
      let acc = await ipc("start_accessory_search", {
        request: {
          query: accQuery,
          source: { type: "COLLECTION", id: accessories.id },
          limit: 10,
        },
      });
      while (acc.progress?.status === "RUNNING") {
        acc = await ipc("advance_accessory_search", {
          request: { session: acc.session },
        });
      }
      assert.equal(acc.progress?.status, "COMPLETE");
      assert.ok(acc.combinations.length > 0);
      const ninjas = await ipc("create_collection", {
        domain: "NINJA",
        name: "Smoke owned",
      });
      await ipc("add_collection_member", {
        id: ninjas.id,
        member: { content_id: "ninja:natsu_dragneel" },
      });
      let ng = await ipc("start_ninja_search", {
        request: {
          query: {
            ninjas: {
              source: { type: "COLLECTION", id: ninjas.id },
              roles: [],
              manual: ["ninja:natsu_dragneel"],
              awakenings: ["BASE"],
              natures: ["NONE"],
            },
            equipment_candidates: { type: "ALL" },
            accessory_candidates: { type: "ALL" },
            compositions: [[6]],
            accessory_scope: "ACTIVE_PAIRS",
            accessory_source: "TOTAL_ACCESSORY",
            accessory_relevance: "ANY_VALID",
            match_mode: "ALL",
            criteria: [],
          },
        },
      });
      while (ng.progress.status === "RUNNING") {
        ng = await ipc("advance_ninja_search", {
          request: { session_id: ng.session_id },
        });
      }
      assert.deepEqual(ng.sources.ninja_ids, ["ninja:natsu_dragneel"]);

      await ipc("rename_collection", { id: equipment.id, name: "Renamed" });
      await ipc("remove_collection_member", {
        id: equipment.id,
        contentId: "equipment_set:izanami",
      });
      await assert.rejects(
        ipc("start_equipment_search", {
          request: { query: eqQuery, source, limit: 10 },
        }),
        (error) => error.code === "POOL_EMPTY",
      );
      for (const id of [equipment.id, accessories.id, ninjas.id])
        await ipc("delete_collection", { id });
      // Live pages retain the frozen universe. Lost continuations require Generate again.
      for (const [domain, first, query] of [
        ["equipment", eq, eqQuery],
        ["accessory", acc, accQuery],
      ]) {
        for (const session of [first.session, "expired-smoke"]) {
          if (session === "expired-smoke") {
            await assert.rejects(
              ipc(`get_${domain}_search_page`, {
                request: {
                  query,
                  pool: first.pool.frozen,
                  session,
                  page: 1,
                  limit: 10,
                },
              }),
              (error) => error.code === "INVALID_CURSOR",
            );
            continue;
          }
          const rebuilt = await ipc(`get_${domain}_search_page`, {
            request: {
              query,
              pool: first.pool.frozen,
              session,
              page: 1,
              limit: 10,
            },
          });
          assert.deepEqual(rebuilt.combinations, first.combinations);
        }
        const variants = await ipc(`list_${domain}_profile_variants`, {
          request: {
            query,
            pool: first.pool.frozen,
            profile: first.combinations[0].profiles[0].key,
            page: 1,
            limit: 6,
          },
        });
        assert.ok(variants.variants.length > 0);
        for (const variant of variants.variants) {
          assert.ok(
            Object.values(variant.loadout)
              .filter(Boolean)
              .every((piece) => piece.stage === "R1"),
          );
        }
      }
      const max = await ipc("maximize_equipment_stat", {
        request: {
          objective: {
            stat_id: "stat:damage_rate",
            kind_id: "ADD_PERCENT_POINTS|ADDITIVE",
          },
          pool: { FROZEN: { pool: eq.pool.frozen } },
          scope: { compositions: [[6]] },
        },
      });
      assert.deepEqual(max.pool.frozen, eq.pool.frozen);
      await assert.rejects(
        ipc("start_equipment_search", {
          request: { query: eqQuery, source, limit: 10 },
        }),
        (error) => error.code === "NOT_FOUND",
      );
      if (ng.ninjas.length) {
        const families = await ipc("get_ninja_families", {
          request: {
            session_id: ng.session_id,
            ninja_id: ng.ninjas[0].ninja_id,
            offset: 0,
            limit: 10,
          },
        });
        assert.ok(families.length > 0);
      }
      // Return to a deleted source: new Generate is blocked, old results remain accessible.
      await page.getByRole("button", { name: /Collections$/ }).click();
      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await expect(
        page.getByRole("button", {
          name: "Generate combinations",
          exact: true,
        }),
      ).toBeDisabled();
      await expect(page.getByTestId("frozen-pool")).toContainText(
        "Collection: Smoke owned",
      );
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
      console.log(`Collections smoke evidence: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: Single-Stat Maximum uses current scope and opens canonical witnesses",
  { timeout: 120_000 },
  async () => {
    const data = join(suite, "single-stat-maximum");
    const app = await start(data, "single-stat-maximum");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption("stat:damage_rate");
      await expect(page.getByLabel("Value 1", { exact: true })).toHaveValue("");
      await page
        .getByRole("button", { name: /Find maximum for Damage Rate/ })
        .click();
      const maximum = page.getByRole("region", { name: "Single-stat maximum" });
      await expect(maximum).toContainText("Maximum in current pool:");
      await expect(maximum).toContainText(
        "All Equipment · Standard compositions",
      );
      await maximum
        .getByText("Combination reaching this maximum", { exact: true })
        .click();
      await maximum
        .getByText("Relevant contributions", { exact: true })
        .click();
      await maximum.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "single-stat-equipment.png") });
      await expect(page.getByLabel("Value 1", { exact: true })).toHaveValue("");
      await maximum
        .getByRole("button", { name: "Open maximum in Builder" })
        .click();
      await expect(
        page.getByRole("heading", { name: "Equipment Builder", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByText("6 / 6 equipped · Complete loadout", { exact: true }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption("stat:control_resistance");
      await page
        .getByRole("button", { name: /Find maximum for CC Resistance/ })
        .click();
      await expect(maximum).toContainText("Maximum in current pool:");
      await expect(maximum).toContainText(
        "All Accessories · Active Pairs · Set bonuses",
      );
      await maximum.scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "single-stat-accessories.png"),
      });
      await page.getByLabel("Value 1", { exact: true }).fill("60");
      await expect(maximum).toContainText("Maximum in current pool:");
      await page
        .getByRole("radio", { name: "Every set contributes", exact: true })
        .click();
      await expect(maximum).toHaveCount(0);
      await page
        .getByRole("button", { name: /Find maximum for CC Resistance/ })
        .click();
      await expect(maximum).toContainText(
        "Every set contributes to the selected criteria",
      );
      await maximum
        .getByRole("button", { name: "Open maximum in Builder" })
        .click();
      await expect(
        page.getByRole("heading", { name: "Accessory Builder", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByText("8 / 8 equipped · Complete loadout", { exact: true }),
      ).toBeVisible();
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
      console.log(`Single-Stat Maximum screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: Sort Results re-rank the same results and Ninja Maximum opens its witness",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "sort-and-ninja-maximum");
    const app = await start(data, "sort-and-ninja-maximum");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));

      // Equipment Generator: Generate, then order the same results.
      await page
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption("stat:damage_rate");
      await page.getByLabel("Value 1", { exact: true }).fill("0");
      await page
        .getByRole("button", { name: "Generate combinations", exact: true })
        .click();
      const results = page.getByRole("region", {
        name: "Generated combinations",
      });
      await expect(results.getByTestId("result-counts")).toContainText(
        "Structural Combination",
      );
      const total = await results.getByTestId("result-counts").innerText();
      const order = page.getByRole("region", { name: "Order results" });
      await order.getByRole("button", { name: /Order results/ }).click();
      await order
        .getByRole("button", { name: "Add sort", exact: true })
        .click();
      await order.getByLabel("Direction 1").selectOption("ASC");
      // Composing the order does not search: the results are still the default order.
      await expect(order.getByTestId("sort-status")).toContainText(
        "not applied yet",
      );
      await order
        .getByRole("button", { name: "Apply order", exact: true })
        .click();
      await expect(order.getByTestId("sort-status")).toContainText(
        "Applied order:",
      );
      // Rust re-ranked the same query over the same pool: the same results, in another order.
      await expect(results.getByTestId("result-counts")).toContainText(
        total.split("\n")[0].split(" · ")[0],
      );
      await expect(results.getByTestId("combinations-order")).toContainText(
        "chosen order",
      );
      await order
        .getByRole("button", { name: "Reset to default", exact: true })
        .click();
      await expect(order.getByTestId("sort-status")).toContainText(
        "Default order",
      );
      await page.screenshot({ path: join(suite, "sort-results.png") });

      // Ninja Generator: the exact maximum without any threshold, then its witness in the Builder.
      await page
        .getByRole("button", { name: "Ninja Generator", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Add criterion", exact: true })
        .click();
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption("stat:damage_rate");
      await page
        .getByRole("button", { name: /Find maximum for Damage Rate/ })
        .click();
      const maximum = page.getByRole("region", { name: "Single-stat maximum" });
      await expect(maximum).toContainText("Maximum in this universe:", {
        timeout: 120_000,
      });
      await expect(
        maximum.getByTestId("ninja-maximum-breakdown"),
      ).toContainText("Ninja");
      await expect(maximum.getByTestId("ninja-maximum-witness")).toContainText(
        "Reached by",
      );
      await maximum.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "ninja-maximum.png") });
      // Nothing was generated or written: the threshold field is still empty.
      await expect(page.getByLabel("Value 1", { exact: true })).toHaveValue("");
      await maximum
        .getByRole("button", { name: "Open maximum in Ninja Builder" })
        .click();
      await expect(
        page.getByRole("heading", { name: "Ninja Builder", exact: true }),
      ).toBeVisible();
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
      console.log(`Sort and Ninja Maximum screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: M10 status help preserves parent cards, source text and viewport bounds",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "status-help");
    const app = await start(data, "M10-status-help");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Accessories$/ })
        .click();
      for (const set of ["Izanami", "Guren"]) {
        await page
          .locator(".list-pane")
          .getByRole("button", { name: new RegExp(set) })
          .click();
        await expect(
          page
            .locator(".bonus-card")
            .filter({ hasText: "CC Resistance +30%" })
            .first(),
        ).toBeVisible();
        await expect(
          page
            .locator(".bonus-card .status-help-trigger")
            .filter({ hasText: "CC Resistance" }),
        ).toHaveCount(0);
        await page.getByRole("tab", { name: "Structured Effects" }).click();
        await expect(
          page
            .getByRole("cell", { name: "CC Resistance", exact: true })
            .first(),
        ).toBeVisible();
        await expect(
          page
            .locator(".status-help-trigger")
            .filter({ hasText: "CC Resistance" }),
        ).toHaveCount(0);
        await page.getByRole("tab", { name: "Overview" }).click();
        await page.locator(".piece-trigger").first().hover();
        const preview = page.locator(".item-popover");
        await expect(preview).toContainText("CC Resistance +30%");
        await expect(
          preview
            .locator(".status-help-trigger")
            .filter({ hasText: "CC Resistance" }),
        ).toHaveCount(0);
        const applied = preview
          .locator(".status-help-trigger")
          .filter({
            hasText: set === "Izanami" ? "Bond State" : "CC-free State",
          })
          .first();
        await applied.hover();
        await expect(
          preview.getByRole("region", { name: "Status help" }),
        ).not.toContainText("Point to an underlined status");
        await page.screenshot({
          path: join(suite, `M10-${set}-passive-cc.png`),
        });
        await preview.focus();
        await page.keyboard.press("Escape");
      }
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Equipment$/ })
        .click();
      await page.getByRole("button", { name: /Yin-Yang/ }).click();
      await page.getByRole("combobox", { name: "Variant" }).selectOption("R2");
      const bonus = page
        .locator(".bonus-card")
        .filter({ hasText: "Wind Release" })
        .first();
      await bonus
        .locator(".status-help-trigger")
        .filter({ hasText: "Wind Release" })
        .first()
        .hover();
      await expect(page.getByRole("tooltip")).toContainText(
        "Weakens enemy Attack by 10%",
      );
      await page.screenshot({ path: join(suite, "M10-ordinary-tooltip.png") });
      await page.keyboard.press("Escape");
      await page.getByRole("button", { name: "Kunai — Item details" }).hover();
      const panel = page.locator(".item-popover");
      await expect(panel).toBeVisible();
      const trigger = panel
        .locator(".status-help-trigger")
        .filter({ hasText: "Wind Release" })
        .first();
      await trigger.hover();
      const footer = panel.getByRole("region", { name: "Status help" });
      await expect(footer).toContainText("Weakens enemy Attack by 10%");
      await expect(page.getByRole("tooltip")).toHaveCount(0);
      const box = await footer.boundingBox();
      await footer.hover();
      await delay(200);
      await expect(panel).toBeVisible();
      assert.deepEqual(await footer.boundingBox(), box);
      await expect
        .poll(() => footer.locator("img").evaluate((img) => img.naturalWidth))
        .toBeGreaterThan(0);
      const original = panel
        .getByText("Original source", { exact: true })
        .first();
      await original.click();
      await expect(original.locator("..")).toHaveAttribute("open", "");
      await page.screenshot({ path: join(suite, "M10-embedded-help.png") });
      const bounds = await panel.boundingBox();
      const viewport = await page.evaluate(() => ({
        width: innerWidth,
        height: innerHeight,
      }));
      assert(
        bounds.x >= 0 &&
          bounds.y >= 0 &&
          bounds.x + bounds.width <= viewport.width &&
          bounds.y + bounds.height <= viewport.height,
      );
      await trigger.focus();
      await page.keyboard.press("Escape");
      await expect(panel).toBeVisible();
      await expect(footer).toContainText("Point to an underlined status");
      await panel.focus();
      await page.keyboard.press("Escape");
      await expect(panel).toHaveCount(0);
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const library = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      await library.getByRole("searchbox").fill("Yin-Yang");
      await library.locator(".preview-trigger").first().hover();
      await expect(page.locator(".item-popover")).toBeVisible();
      await expect(
        page.locator(".item-popover .status-help-trigger").first(),
      ).toBeVisible();
      await page.locator(".item-popover .status-help-trigger").first().hover();
      await expect(
        page.getByRole("region", { name: "Status help" }),
      ).not.toContainText("Point to an underlined status");
      await page.screenshot({ path: join(suite, "M10-builder-help.png") });
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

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

test(
  "real desktop: six-entry library pages, global search and no list scrolling",
  { timeout: 180_000 },
  async () => {
    // Synthetic content lives only in this test's freshly created SQLite profile.
    const data = join(suite, "library-pagination");
    const seed = await start(data, "library-pagination-seed");
    await expect(
      seed.page.getByRole("button", { name: /Natsu Dragneel/ }),
    ).toBeVisible();
    await seed.close();
    const { DatabaseSync } = await import("node:sqlite");
    const db = new DatabaseSync(join(data, "catalogue.sqlite"));
    try {
      const sources = db
        .prepare("SELECT * FROM catalogue_content ORDER BY position")
        .all();
      const entities = db.prepare("SELECT * FROM catalogue_entities").all();
      const links = db.prepare("SELECT * FROM catalogue_entity_assets").all();
      db.exec(
        "PRAGMA foreign_keys = ON; BEGIN; DELETE FROM catalogue_entity_assets; DELETE FROM catalogue_entities; DELETE FROM catalogue_content;",
      );
      let position = 0;
      let mediaPosition = 0;
      for (const kind of [
        "ninja_definition",
        "equipment_set_definition",
        "accessory_set_definition",
      ]) {
        const source = sources.find((row) => row.kind === kind);
        const owned = entities.filter((row) => row.owner_id === source.id);
        for (let index = 1; index <= 14; index++) {
          const suffix = `__pagination_${String(index).padStart(2, "0")}`;
          const identities = new Map(
            [source.id, ...owned.map((row) => row.id)].map((id) => [
              id,
              `${id}${suffix}`,
            ]),
          );
          const document = JSON.parse(
            JSON.stringify(JSON.parse(source.document), (_key, value) =>
              typeof value === "string"
                ? (identities.get(value) ?? value)
                : value,
            ),
          );
          document.name = `Pagination ${String(index).padStart(2, "0")}${index === 14 ? " with a very long catalogue name that must still fit inside the library" : ""}`;
          db.prepare(
            "INSERT INTO catalogue_content (id,kind,name,position,document) VALUES (?,?,?,?,?)",
          ).run(
            document.id,
            kind,
            document.name,
            position++,
            JSON.stringify(document),
          );
          for (const entity of owned) {
            db.prepare(
              "INSERT INTO catalogue_entities (id,owner_id,kind) VALUES (?,?,?)",
            ).run(identities.get(entity.id), document.id, entity.kind);
            for (const link of links.filter(
              (row) => row.entity_id === entity.id,
            )) {
              db.prepare(
                "INSERT INTO catalogue_entity_assets (position,entity_id,role,asset_id) VALUES (?,?,?,?)",
              ).run(
                mediaPosition++,
                identities.get(entity.id),
                link.role,
                link.asset_id,
              );
            }
          }
        }
      }
      db.exec("COMMIT");
    } finally {
      db.close();
    }
    const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
    const app = await start(data, "library-pagination");
    try {
      const { page } = app;
      for (const category of ["Ninjas", "Equipment", "Accessories"]) {
        await page
          .getByRole("navigation", { name: "Library" })
          .getByRole("button", { name: new RegExp(category) })
          .click();
        const library = page.getByRole("region", {
          name: category,
          exact: true,
        });
        const pager = library.getByRole("group", { name: "Catalogue pages" });
        await expect(library.getByRole("listitem")).toHaveCount(6);
        await expect(pager).toContainText("Page 1 of 3");
        await expect(
          pager.getByRole("button", { name: "Previous" }),
        ).toBeDisabled();
        for (const viewport of [
          { width: 1280, height: 810 },
          { width: 900, height: 560 },
        ]) {
          await page.setViewportSize(viewport);
          assert.equal(
            await library.evaluate(
              (pane) => pane.scrollHeight <= pane.clientHeight,
            ),
            true,
          );
          const paneBox = await library.boundingBox();
          for (const button of await library.getByRole("button").all()) {
            const box = await button.boundingBox();
            assert.ok(
              box.y >= paneBox.y &&
                box.y + box.height <= paneBox.y + paneBox.height + 1,
              "all six entries and paging controls fit within the library",
            );
          }
          await page.screenshot({
            path: join(suite, `library-${category}-${viewport.height}.png`),
          });
        }
        await pager.getByRole("button", { name: "Next" }).click();
        await expect(
          library.getByRole("button", { name: /Pagination 07/ }),
        ).toBeVisible();
        const namesBeforeSwitch = await library
          .locator(".entity-list strong")
          .allTextContents();
        await page
          .getByRole("button", { name: "Español", exact: true })
          .click();
        const translatedPane = page.locator(".list-pane");
        await expect(
          translatedPane.getByRole("group", { name: "Páginas del catálogo" }),
        ).toContainText("Página 2 de 3");
        assert.deepEqual(
          await translatedPane.locator(".entity-list strong").allTextContents(),
          namesBeforeSwitch,
        );
        await expect(translatedPane.getByRole("listitem")).toHaveCount(6);
        await page
          .getByRole("button", { name: "English", exact: true })
          .click();
        await expect(pager).toContainText("Page 2 of 3");
        await pager.getByRole("button", { name: "Next" }).click();
        await expect(library.getByRole("listitem")).toHaveCount(2);
        await expect(
          pager.getByRole("button", { name: "Next" }),
        ).toBeDisabled();
        await library.getByRole("searchbox").fill("pAgInAtIoN 14");
        await expect(library.getByRole("listitem")).toHaveCount(1);
        await expect(pager).toContainText("Page 1 of 1");
        await library.getByRole("button", { name: /Pagination 14/ }).click();
        await expect(
          page
            .getByRole("region", { name: "Catalogue entry" })
            .getByRole("heading", { name: /Pagination 14/ }),
        ).toBeVisible();
        await library.getByRole("searchbox").fill("");
        await expect(pager).toContainText("Page 1 of 3");
        await pager.getByRole("button", { name: "Next" }).click();
      }
      for (const category of ["Ninjas", "Equipment", "Accessories"]) {
        await page
          .getByRole("navigation", { name: "Library" })
          .getByRole("button", { name: new RegExp(category) })
          .click();
        await expect(
          page.getByText("Loading catalogue…", { exact: true }),
        ).toHaveCount(0);
        await expect(
          page.getByRole("group", { name: "Catalogue pages" }),
        ).toContainText("Page 2 of 3");
      }
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: search, three details, Rust ledger and persistent reopen",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "catalogue");
    let app = await start(data, "catalogue");
    try {
      const { page } = app;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      await page.getByRole("searchbox").fill("natsu");
      await expect(page.getByRole("status")).toHaveText("1 results");
      await page.getByRole("button", { name: /Natsu Dragneel/ }).click();
      await expect(
        page.getByRole("heading", { name: "Natsu Dragneel" }),
      ).toBeVisible();
      await expect(
        page.getByRole("heading", { name: "Blaze Dragon King Mode" }),
      ).toBeVisible();
      await expect(
        page.getByText("ADD_PERCENT_POINTS", { exact: true }),
      ).toHaveCount(0);
      const portrait = page.locator("img.portrait");
      await expect(portrait).toBeVisible();
      await expect
        .poll(() => portrait.evaluate((img) => img.naturalWidth))
        .toBeGreaterThan(0);
      await expect(
        page.getByText("24500", { exact: false }).first(),
      ).toBeVisible();
      await expect(page.locator('img[src*="skill_preview"]')).toHaveCount(0);
      await page.getByRole("button", { name: /Skill Preview/ }).click();
      const gif = page.getByRole("dialog").getByRole("img");
      await expect(gif).toBeVisible();
      await expect
        .poll(() => gif.evaluate((img) => img.naturalWidth))
        .toBeGreaterThan(0);
      await page.getByRole("button", { name: "Close", exact: true }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await page
        .getByRole("button", { name: "Enlarge Stats Card", exact: true })
        .click();
      await expect(
        page.getByRole("dialog", { name: "Stats Card" }),
      ).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await page.screenshot({ path: join(suite, "natsu-overview.png") });
      await page.getByRole("tab", { name: "Structured Effects" }).click();
      await expect(page.getByRole("table").getByRole("row")).toHaveCount(11);
      await page.getByText("Columns", { exact: true }).click();
      await page.getByLabel("Operation", { exact: true }).check();
      await page
        .getByRole("columnheader", { name: "Stat / Effect" })
        .getByRole("button")
        .click();
      await page.getByLabel("Rows per page").selectOption("25");
      await expect(page.getByRole("table").getByRole("row")).toHaveCount(26);
      await page
        .getByRole("region", { name: "Catalogue entry" })
        .getByRole("button", { name: "Next", exact: true })
        .click();
      await page.screenshot({ path: join(suite, "structured.png") });
      await page
        .getByRole("tab", { name: "Technical / Developer Details" })
        .click();
      const inspector = page.locator("details.technical");
      await expect(inspector).not.toHaveAttribute("open");
      await inspector.locator(":scope > summary").click();
      await expect(inspector).toContainText(join(data, "catalogue.sqlite"));
      await expect(inspector).toContainText(join(root, "target/debug/assets"));
      await expect(
        page.getByText("ninja:natsu_dragneel", { exact: true }),
      ).toBeVisible();
      await page
        .locator("summary")
        .filter({ hasText: /^Talent$/ })
        .click();
      await expect(
        page.getByText("effect:natsu:self_core", { exact: true }),
      ).toBeVisible();
      // Pack 0.6.0: Nezuko, Shodai and Jigen have their Stats Card data and real portraits.
      for (const [name, force, power] of [
        ["Kamado Nezuko", "22000", "420000"],
        ["Shodai Hokage", "42000", "500000"],
        ["Otsutsuki Jigen", "44000", "420000"],
      ]) {
        await page.getByRole("searchbox").fill(name);
        await page.getByRole("button", { name: new RegExp(name) }).click();
        await expect(
          page.getByRole("heading", { name, exact: true }),
        ).toBeVisible();
        const ninjaPortrait = page.locator("img.portrait");
        await expect(ninjaPortrait).toBeVisible();
        await expect(page.locator(".portrait.media-placeholder")).toHaveCount(
          0,
        );
        await expect
          .poll(() => ninjaPortrait.evaluate((img) => img.naturalWidth))
          .toBeGreaterThan(0);
        await expect(page.locator(".prose-card")).not.toHaveCount(0);
        await expect(
          page.getByText(force, { exact: false }).first(),
        ).toBeVisible();
        await expect(
          page.getByText(power, { exact: false }).first(),
        ).toBeVisible();
        await expect(page.getByText("Not recorded")).toHaveCount(0);
        if (name === "Otsutsuki Jigen") {
          // The normal attack has its own section, distinct from the skill.
          await expect(
            page.locator(".prose-card").filter({ hasText: "Sealed Cauldron" }),
          ).toContainText("Normal Attack");
          await expect(
            page.locator(".prose-card").filter({ hasText: "Wedge·Mahakala" }),
          ).not.toContainText("Normal Attack");
          await page.screenshot({ path: join(suite, "jigen-overview.png") });
          await page.getByRole("button", { name: /Skill Preview/ }).click();
          const jigenGif = page.getByRole("dialog").getByRole("img");
          await expect(jigenGif).toBeVisible();
          await expect
            .poll(() => jigenGif.evaluate((img) => img.naturalWidth))
            .toBeGreaterThan(0);
          await page
            .getByRole("button", { name: "Close", exact: true })
            .click();
          await expect(page.getByRole("dialog")).toHaveCount(0);
        }
      }
      for (const [category, name] of [
        ["Equipment", "Yin-Yang"],
        ["Accessories", "Senju"],
      ]) {
        await page
          .getByRole("navigation")
          .getByRole("button", { name: new RegExp(`${category}$`) })
          .click();
        await page.getByRole("button", { name: new RegExp(name) }).click();
        await expect(page.locator(".piece-card")).toHaveCount(8);
        if (category === "Accessories") {
          await expect(page.locator(".piece-card img")).toHaveCount(8);
          await expect
            .poll(() =>
              page
                .locator(".piece-card img")
                .evaluateAll((imgs) =>
                  imgs.every((img) => img.naturalWidth > 0),
                ),
            )
            .toBe(true);
          await expect(
            page.getByText("8-piece full-set bonus", { exact: false }),
          ).toBeVisible();
          const pendant = page.getByRole("button", {
            name: "Senju Pendant — Item details",
          });
          await pendant.focus();
          await expect(page.locator(".item-popover")).toContainText(
            "Chakra pair",
          );
          await expect(page.locator(".item-popover")).toContainText(
            "Pendant / Amulet",
          );
          await expect(page.locator(".item-popover")).not.toContainText(
            "Force pair",
          );
          await page.keyboard.press("Escape");
          await pendant.click();
          await expect(page.locator(".item-popover")).toContainText(
            "Avoid-Injury Rate +40%",
          );
          await page.screenshot({
            path: join(suite, "Accessories-popover.png"),
          });
          await page.keyboard.press("Escape");
          await expect(page.locator(".item-popover")).toHaveCount(0);
          await page.locator(".bonus-card").first().scrollIntoViewIfNeeded();
          await page.screenshot({
            path: join(suite, "Accessories-bonuses.png"),
          });
        } else {
          await expect(page.locator(".piece-card img")).toHaveCount(8);
          await expect
            .poll(() =>
              page
                .locator(".piece-card img")
                .evaluateAll((imgs) =>
                  imgs.every((img) => img.naturalWidth > 0),
                ),
            )
            .toBe(true);
          await expect(
            page.getByText("6-piece bonus", { exact: false }).first(),
          ).toBeVisible();
          const variants = page.getByRole("combobox", { name: "Variant" });
          await expect(variants).toHaveValue("BASE");
          await expect(page.locator(".piece-card").first()).toContainText(
            "78500",
          );
          await expect(page.locator(".bonus-card").first()).toContainText(
            "Damage rate +20%",
          );
          await variants.selectOption("R2");
          await expect(page.locator(".piece-card").first()).toContainText(
            "86500",
          );
          await expect(page.locator(".bonus-card").first()).toContainText(
            "Damage rate +30%",
          );
          await page.getByRole("tab", { name: "Structured Effects" }).click();
          await expect(
            page.getByRole("cell", { name: "Self", exact: true }).first(),
          ).toBeVisible();
          await expect(
            page.getByRole("cell", { name: "+30%", exact: true }).first(),
          ).toBeVisible();
          await page.getByRole("tab", { name: "Overview" }).click();
          const item = page.getByRole("button", {
            name: "Kunai — Item details",
          });
          await item.hover();
          await expect(page.locator(".item-popover")).toContainText("86500");
          for (const count of [2, 4, 6]) {
            await expect(page.locator(".item-popover")).toContainText(
              `${count}-piece bonus`,
            );
          }
          await expect(page.locator(".item-popover")).toContainText(
            "Damage rate +30%",
          );
          await expect(page.locator(".item-popover")).toContainText("R2");
          await page.screenshot({
            path: join(suite, "Equipment-piece-popover.png"),
          });
          await page
            .getByRole("button", { name: "Set Details", exact: true })
            .click();
          await expect(page.locator(".item-popover")).toHaveCount(1);
          for (const count of [2, 4, 6]) {
            await expect(page.locator(".item-popover")).toContainText(
              `${count}-piece bonus`,
            );
          }
          await expect(page.locator(".item-popover")).toContainText(
            "Damage rate +30%",
          );
          await item.hover();
          await expect(page.locator(".item-popover")).toHaveCount(1);
          await expect(page.locator(".item-popover")).toHaveAttribute(
            "aria-label",
            "Set Details",
          );

          await page.screenshot({ path: join(suite, "Equipment-popover.png") });
          await page.keyboard.press("Escape");
          await expect(page.locator(".item-popover")).toHaveCount(0);
          await variants.selectOption("BASE");
        }
        await page.screenshot({ path: join(suite, `${category}.png`) });
      }
      for (const [category, name] of [
        ["Equipment", "Izanami"],
        ["Equipment", "Iron Will"],
        ["Accessories", "Radiance"],
        ["Accessories", "Guren"],
        ["Accessories", "Izanami"],
      ]) {
        await page
          .getByRole("navigation")
          .getByRole("button", { name: new RegExp(`${category}$`) })
          .click();
        await page.getByRole("searchbox").fill(name);
        await page.getByRole("button", { name: new RegExp(name) }).click();
        await expect(page.locator(".piece-card")).toHaveCount(8);
        await expect(page.locator(".piece-card img")).toHaveCount(8);
        await expect
          .poll(() =>
            page
              .locator(".piece-card img")
              .evaluateAll((imgs) => imgs.every((img) => img.naturalWidth > 0)),
          )
          .toBe(true);
        if (name === "Izanami" && category === "Accessories") {
          const variant = page.getByRole("combobox", { name: "Variant" });
          assert.deepEqual(await variant.locator("option").allTextContents(), [
            "BASE",
            "R1",
          ]);
          const pieceStats = async () =>
            (await page.locator(".piece-card").allTextContents()).join(" | ");
          const base = await pieceStats();
          assert.match(base, /\b68000\b/);
          assert.match(base, /\b680000\b/);
          await expect(page.locator(".editorial-notes")).toHaveCount(0);
          await expect(
            page
              .locator(".bonus-card")
              .first()
              .locator(":scope > .original-text"),
          ).toContainText("HP +25%");
          await variant.selectOption("R1");
          const r1 = await pieceStats();
          assert.match(r1, /\b69500\b/);
          assert.match(r1, /\b695000\b/);
          assert.doesNotMatch(r1, /\b68000\b|\b680000\b/);
          await expect(page.locator(".editorial-notes")).toContainText(
            "BASE piece stats",
          );
          await expect(
            page
              .locator(".bonus-card")
              .first()
              .locator(":scope > .original-text"),
          ).toContainText("HP +30%");
          await page.getByRole("tab", { name: "Structured Effects" }).click();
          await page.getByText("Columns", { exact: true }).click();
          await page.getByRole("checkbox", { name: "Chance" }).check();
          await expect(
            page.getByRole("cell", { name: "40% · per target" }),
          ).toHaveCount(2);
          await page.screenshot({
            path: join(suite, "Izanami-accessories.png"),
          });
        } else if (name === "Izanami") {
          const variant = page.getByRole("combobox", { name: "Variant" });
          await expect(variant.locator("option")).toHaveCount(3);
          const bonus = page.locator(".bonus-card").nth(2);
          await expect(bonus.locator(":scope > .original-text")).toContainText(
            "Attack +21%",
          );
          await bonus.locator("summary").click();
          await expect(bonus.locator("details")).toContainText("Attack +22%");
          await variant.selectOption("R1");
          await expect(bonus.locator(":scope > .original-text")).toContainText(
            "Attack +22%",
          );
          await variant.selectOption("R2");
          await expect(page.locator(".bonus-card").first()).toContainText(
            "Avoid Injury Rate +30%",
          );
          await page
            .getByRole("button", { name: "Kunai — Item details" })
            .click();
          await expect(page.locator(".item-popover")).toHaveCount(1);
          await expect(page.locator(".item-popover")).toContainText(
            "Ignore Defense +30%",
          );
          await page.screenshot({ path: join(suite, "M5A-Izanami.png") });
          await page.keyboard.press("Escape");
        } else if (name === "Iron Will") {
          await expect(
            page.getByRole("combobox", { name: "Variant" }).locator("option"),
          ).toHaveCount(2);
          await expect(page.locator(".bonus-card").first()).toContainText(
            "Crit Damage +15%",
          );
        } else if (name === "Radiance") {
          await expect(
            page
              .locator(".bonus-card")
              .first()
              .locator(":scope > .original-text"),
          ).toContainText("Final Damage +20%");
        } else {
          await expect(
            page
              .locator(".bonus-card")
              .first()
              .locator(":scope > .original-text"),
          ).toContainText("CC Resistance +30%");
        }
      }
      await page.getByRole("button", { name: /Static Evaluator/ }).click();
      await page.getByRole("button", { name: "Run evaluation" }).click();
      await expect(page.getByRole("status")).toHaveText(
        "All reference assertions pass.",
      );
      await expect(page.getByRole("table")).toContainText(
        "effect:natsu:aw2:element_allies",
      );
      await expect(page.getByRole("table")).toContainText("stat:speed");
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
    const before = await readFile(join(data, "catalogue.sqlite"));
    app = await start(data, "reopened");
    try {
      await expect(
        app.page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const page = app.page;
      await page.getByRole("button", { name: /Natsu Dragneel/ }).click();
      await expect
        .poll(() =>
          page.locator("img.portrait").evaluate((img) => img.naturalWidth),
        )
        .toBeGreaterThan(0);
      await expect
        .poll(() =>
          page.locator("img.stats-card").evaluate((img) => img.naturalWidth),
        )
        .toBeGreaterThan(0);
      await expect(page.locator(".facts")).toContainText("24500");
      await expect(page.locator(".prose-sections")).not.toContainText(
        "Original description not recorded",
      );
      await page.getByRole("button", { name: /Skill Preview/ }).click();
      await expect
        .poll(() =>
          page
            .getByRole("dialog")
            .getByRole("img")
            .evaluate((img) => img.naturalWidth),
        )
        .toBeGreaterThan(0);
      await page.getByRole("button", { name: "Close", exact: true }).click();
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Accessories/ })
        .click();
      await page.getByRole("button", { name: /Senju/ }).click();
      await expect(page.locator(".piece-card img")).toHaveCount(8);
      await expect
        .poll(() =>
          page
            .locator(".piece-card img")
            .evaluateAll((imgs) => imgs.every((img) => img.naturalWidth > 0)),
        )
        .toBe(true);
      await expect(page.locator(".detail-pane")).not.toContainText(
        "UNSPECIFIED",
      );
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: Game Data Manager audits the catalogue read-only",
  { timeout: 120_000 },
  async () => {
    const data = join(suite, "game-data");
    const app = await start(data, "game-data");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogue = join(data, "catalogue.sqlite");
      const before = await readFile(catalogue);
      await page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await expect(
        page.getByRole("heading", { name: "Game Data Manager" }),
      ).toBeVisible();
      // A first run: the seed is revision 1 and every bundled image is there and what it says.
      await expect(page.getByTestId("audit-catalogue")).toContainText(
        "unlimited-ninja-reference@0.6.0+r1",
      );
      await expect(page.getByTestId("count-ERROR")).toHaveText("0");
      const findings = page.getByRole("list", { name: "Findings" });
      await findings.getByText("CATALOGUE_SUMMARY").click();
      await expect(
        page.getByRole("complementary", { name: "Finding" }),
      ).toContainText("revision 1");
      // Read-only: data editing is off by default, so no action that could change game data
      // exists in the view (only the switch that would enable it).
      const labels = (
        await page.getByRole("main").getByRole("button").allTextContents()
      ).filter((label) => label !== "Enable data editing");
      for (const forbidden of [
        /fix/i,
        /edit/i,
        /delete/i,
        /archive/i,
        /apply/i,
        /import/i,
        /export/i,
      ])
        assert.deepEqual(
          labels.filter((label) => forbidden.test(label)),
          [],
          String(forbidden),
        );
      await page.getByRole("button", { name: "Refresh audit" }).click();
      await expect(page.getByTestId("count-ERROR")).toHaveText("0");
      // Auditing wrote nothing.
      assert.deepEqual(await readFile(catalogue), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: Game Data Manager Drafts (Import JSON, edit, validate, preview, cancel) write nothing",
  { timeout: 240_000 },
  async () => {
    const data = join(suite, "game-data-drafts");
    const app = await start(data, "game-data-drafts");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const files = async () => [
        await readFile(join(data, "catalogue.sqlite")),
        await readFile(join(data, "user-data.sqlite")),
      ];
      const before = await files();
      const tab = (name) =>
        page
          .getByRole("tablist", { name: "Game data" })
          .getByRole("tab", { name, exact: true })
          .click();
      const status = page.getByTestId("draft-status");
      await page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      // Data editing is off by default; turning it on is a preference, not a catalogue write.
      await page.getByRole("button", { name: "Enable data editing" }).click();
      await page
        .getByRole("button", { name: "I understand, enable data editing" })
        .click();

      // 1. An AI produced a canonical Ninja document: import it as a Draft.
      const natsu = JSON.parse(
        await readFile(
          join(root, "data/examples/ninjas/natsu_dragneel.json"),
          "utf8",
        ),
      );
      const ai = { ...natsu, id: "ninja:custom:ai_natsu", name: "AI Natsu" };
      await tab("Ninjas");
      await page.getByRole("button", { name: "Import JSON" }).click();
      await page.getByLabel("JSON to import").fill(JSON.stringify(ai, null, 2));
      await page
        .getByRole("button", { name: "Create Draft from JSON" })
        .click();
      await expect(page.getByText("Draft · New · Ninja")).toBeVisible();
      await expect(status).toHaveText(/Has warnings|Ready/);
      // 2. The form shows it; change a value there.
      const name = page.getByLabel("Name", { exact: true });
      await expect(name).toHaveValue("AI Natsu");
      await name.fill("AI Natsu Prime");
      await expect(status).toHaveText("Not validated");
      // 3. The JSON follows without losing anything.
      await page.getByRole("tab", { name: "JSON" }).click();
      const json = JSON.parse(
        await page.getByLabel("Draft document (JSON)").inputValue(),
      );
      assert.equal(json.name, "AI Natsu Prime");
      assert.deepEqual(
        { ...json, name: ai.name },
        ai,
        "every other field is the imported one",
      );
      // 4. Validate and Preview: the Draft, rendered by the Library view.
      await page.getByRole("button", { name: "Validate", exact: true }).click();
      await expect(status).toHaveText(/Has warnings|Ready/);
      await page.getByRole("tab", { name: "Preview" }).click();
      await expect(
        page.getByText("New definition ninja:custom:ai_natsu."),
      ).toBeVisible();
      await expect(
        page
          .getByRole("region", { name: "Preview", exact: true })
          .getByRole("heading", { name: "AI Natsu Prime" }),
      ).toBeVisible();
      // 5. Cancel: confirmed, discarded.
      await page.getByRole("button", { name: "Close Draft" }).click();
      await page.getByRole("button", { name: "Discard changes" }).click();
      await expect(page.getByText("Draft · New · Ninja")).toHaveCount(0);

      // An Edit opened and left as it is means no change at all (canonical round-trip).
      await page
        .getByRole("button", { name: /Natsu Dragneel/ })
        .last()
        .click();
      await page.getByRole("button", { name: "Edit Draft" }).click();
      await expect(status).toHaveText("No changes");
      await page.getByRole("tab", { name: "Preview" }).click();
      await expect(page.getByTestId("no-changes")).toBeVisible();
      await expect(page.getByTestId("impact-line")).toContainText(
        "0 Collections",
      );
      await page.getByRole("button", { name: "Close Draft" }).click();

      // Equipment: a Duplicate gets new identities and pending images; Accessories: a New Draft.
      await tab("Equipment");
      await page
        .getByRole("button", { name: /Izanami/ })
        .last()
        .click();
      await page.getByRole("button", { name: "Duplicate Draft" }).click();
      await expect(
        page.getByText("Draft · Duplicate · Equipment set"),
      ).toBeVisible();
      await expect(status).toHaveText(/Has warnings|Ready/);
      await page.getByRole("tab", { name: "Preview" }).click();
      await expect(
        page.getByText(/New definition equipment_set:custom:izanami_copy/),
      ).toBeVisible();
      await expect(
        page.getByText("Pending (no image yet)").first(),
      ).toBeVisible();
      await page.getByRole("button", { name: "Close Draft" }).click();
      // View opens the entry read-only in its Library list; the tool keeps its tab.
      await page.getByRole("button", { name: "View", exact: true }).click();
      await expect(
        page.getByRole("heading", { name: "Izanami" }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await tab("Accessories");
      await page.getByRole("button", { name: "New Draft" }).click();
      await expect(page.getByText("Draft · New · Accessory set")).toBeVisible();
      await expect(status).toHaveText(/Has warnings|Ready/);
      await page.getByRole("button", { name: "Close Draft" }).click();

      // Nothing was written: same files, same revision, same Ninja in the Library.
      assert.deepEqual(await files(), before);
      await tab("Audit");
      await expect(page.getByTestId("audit-catalogue")).toContainText(
        "unlimited-ninja-reference@0.6.0+r1",
      );
      await page
        .locator("aside")
        .getByRole("navigation")
        .getByRole("button", { name: /Ninjas$/ })
        .click();
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      await expect(page.getByRole("button", { name: /AI Natsu/ })).toHaveCount(
        0,
      );
      assert.deepEqual(await files(), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: Game Data Manager applies, archives, restores and deletes with images, and every view sees it at once",
  { timeout: 600_000 },
  async () => {
    const data = join(suite, "game-data-writes");
    const pick = join(suite, "game-data-writes-pick.txt");
    await writeFile(pick, "");
    const app = await start(data, "game-data-writes", {
      UNLIMITED_NINJA_TEST_PICK_FILE: pick,
    });
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      const nav = page.locator("aside");
      const goTo = (name) =>
        nav.getByRole("button", { name, exact: true }).click();
      const library = (category) =>
        nav
          .getByRole("navigation")
          .getByRole("button", { name: new RegExp(`${category}$`) })
          .click();
      const tab = (name) =>
        page
          .getByRole("tablist", { name: "Game data" })
          .getByRole("tab", { name, exact: true })
          .click();
      // The native picker cannot be driven by a test: the debug build reads its answer here.
      const choose = async (slot, file) => {
        await writeFile(pick, file);
        await slot
          .getByRole("button", { name: /Choose image|Replace/ })
          .click();
        await expect(
          slot.getByText("New image (applied with the Draft)"),
        ).toBeVisible();
      };
      const success = page.getByTestId("write-success");
      const applyDraft = async (from, to) => {
        await page.getByRole("tab", { name: "Preview" }).click();
        await page.getByRole("button", { name: "Apply…" }).click();
        const summary = page.getByRole("alertdialog", {
          name: "Apply this Draft to the catalogue?",
        });
        await expect(summary).toContainText(`${from} → ${to}`);
        const reviewed = summary.getByLabel("I have reviewed the warnings");
        if (await reviewed.count()) await reviewed.check();
        await summary
          .getByRole("button", { name: "Apply", exact: true })
          .click();
        await expect(success).toContainText(
          `from revision ${from} to revision ${to}`,
        );
      };
      const images = join(root, "assets/images/ninjas");
      // A PNG behind a .gif name: its type is read from its bytes, not its name.
      const disguised = join(suite, "portrait-disguised.gif");
      await writeFile(
        disguised,
        await readFile(join(images, "natsu-face.png")),
      );

      await goTo("Manage Game Data");
      await page.getByRole("button", { name: "Enable data editing" }).click();
      await expect(
        page.getByRole("alertdialog", { name: "Enable data editing?" }),
      ).toContainText("backup of the catalogue");
      await page
        .getByRole("button", { name: "I understand, enable data editing" })
        .click();

      // 1. Ninja: Import JSON -> Draft, a Portrait chosen and staged, Validate, Preview, Apply.
      const natsu = JSON.parse(
        await readFile(
          join(root, "data/examples/ninjas/natsu_dragneel.json"),
          "utf8",
        ),
      );
      await tab("Ninjas");
      await page.getByRole("button", { name: "Import JSON" }).click();
      await page
        .getByLabel("JSON to import")
        .fill(
          JSON.stringify(
            { ...natsu, id: "ninja:custom:ai_natsu", name: "AI Natsu" },
            null,
            2,
          ),
        );
      await page
        .getByRole("button", { name: "Create Draft from JSON" })
        .click();
      await expect(page.getByText("Draft · New · Ninja")).toBeVisible();
      await page.getByRole("tab", { name: "Images" }).click();
      await choose(page.getByTestId("image-slot-PORTRAIT"), disguised);
      await expect(page.getByTestId("image-slot-PORTRAIT")).toContainText(
        "image/png",
      );
      // Staged, not an asset: nothing in the media folder before Apply.
      await assert.rejects(readdir(join(data, "assets", "user")));
      await page.getByRole("button", { name: "Validate", exact: true }).click();
      await applyDraft(1, 2);
      // The image is now a content-addressed asset of the profile.
      const userImages = await readdir(join(data, "assets", "user"));
      assert.equal(userImages.length, 1);
      assert.match(userImages[0], /^[0-9a-f]{64}\.png$/);
      // Library and Ninja Builder see it at once, with its portrait (no restart).
      await library("Ninjas");
      const listed = page.getByRole("button", { name: /AI Natsu/ });
      await expect(listed).toBeVisible();
      await expect
        .poll(() =>
          listed
            .locator("img")
            .evaluate((img) => img.complete && img.naturalWidth > 0),
        )
        .toBe(true);
      await goTo("Ninja Builder");
      await page
        .getByRole("button", { name: "Select Ninja", exact: true })
        .click();
      const selector = page.getByRole("dialog", { name: "Select a Ninja" });
      await expect(
        selector.getByRole("button", { name: /^Select / }),
      ).toHaveCount(5);
      await selector
        .getByRole("button", { name: "Select AI Natsu", exact: true })
        .click();
      await expect(
        page
          .getByRole("region", { name: "Selected Ninja", exact: true })
          .getByRole("heading", { name: "AI Natsu" }),
      ).toBeVisible();

      // 2. Equipment: Duplicate a set, give a piece its ITEM_IMAGE, Apply; the Builder offers it.
      const equipmentLibrary = async () => {
        await goTo("Equipment Builder");
        const region = page.getByRole("region", {
          name: "Equipment Library",
          exact: true,
        });
        await region.getByRole("searchbox").fill("Kunai");
        return region.getByRole("button", { name: /^(Add|Replace) .*Kunai$/ });
      };
      const kunaisBefore = await (await equipmentLibrary()).count();
      await goTo("Manage Game Data");
      await tab("Equipment");
      await page
        .getByRole("button", { name: /Izanami/ })
        .last()
        .click();
      await page.getByRole("button", { name: "Duplicate Draft" }).click();
      await expect(
        page.getByText("Draft · Duplicate · Equipment set"),
      ).toBeVisible();
      await page.getByRole("tab", { name: "Images" }).click();
      await choose(
        page.getByTestId("image-slot-ITEM_IMAGE").first(),
        join(images, "natsu-face.png"),
      );
      await applyDraft(2, 3);
      await expect(await equipmentLibrary()).toHaveCount(kunaisBefore + 1);

      // 3. Accessory: the minimal equivalent.
      const accessoryLibrary = async () => {
        await goTo("Accessory Builder");
        const region = page.getByRole("region", {
          name: "Accessory Library",
          exact: true,
        });
        await region.getByRole("searchbox").fill("Senju");
        // The list is paged: its results counter says how many pieces match.
        return region.getByText(/^\d+ results$/);
      };
      const accessoriesBefore = Number(
        (await (await accessoryLibrary()).textContent()).split(" ")[0],
      );
      await goTo("Manage Game Data");
      await tab("Accessories");
      await page.getByRole("button", { name: /Senju/ }).last().click();
      await page.getByRole("button", { name: "Duplicate Draft" }).click();
      await page.getByRole("tab", { name: "Images" }).click();
      await choose(
        page.getByTestId("image-slot-ITEM_IMAGE").first(),
        join(images, "natsu-face.png"),
      );
      await applyDraft(3, 4);
      // The copy brings its eight pieces.
      await expect(await accessoryLibrary()).toHaveText(
        `${accessoriesBefore + 8} results`,
      );

      // 4. Edit an existing Ninja (a non-destructive field), Apply, then Restore the backup.
      await goTo("Manage Game Data");
      await tab("Ninjas");
      await page
        .getByRole("button", { name: /Natsu Dragneel/ })
        .last()
        .click();
      await page.getByRole("button", { name: "Edit Draft" }).click();
      const rating = page.getByLabel("Rating");
      await expect(rating).toHaveValue("SSR");
      await rating.fill("UR");
      await applyDraft(4, 5);
      const natsuCard = async () => {
        await goTo("Ninja Builder");
        const card = page.getByRole("region", {
          name: "Selected Ninja",
          exact: true,
        });
        await card
          .getByRole("button", { name: "Change Ninja", exact: true })
          .click();
        await page
          .getByRole("dialog", { name: "Select a Ninja" })
          .getByRole("button", { name: "Select Natsu Dragneel", exact: true })
          .click();
        return card;
      };
      await expect(await natsuCard()).toContainText("Support · Genjutsu · UR");
      await goTo("Manage Game Data");
      await tab("Backups");
      const backups = page.getByRole("table", { name: "Backups" });
      const beforeEdit = backups.getByRole("row", { name: /EDIT/ });
      await expect(beforeEdit).toContainText("Natsu Dragneel");
      await beforeEdit.getByRole("button", { name: "Restore" }).click();
      await page
        .getByRole("alertdialog", { name: "Restore this backup?" })
        .getByRole("button", { name: "Restore" })
        .click();
      await expect(success).toContainText("from revision 5 to revision 6");
      await expect(await natsuCard()).toContainText("Support · Genjutsu · SSR");

      // 5. Archive: out of the Library and the selectors; the Builder's Natsu keeps resolving.
      await goTo("Manage Game Data");
      await tab("Ninjas");
      await page
        .getByRole("button", { name: /Natsu Dragneel/ })
        .last()
        .click();
      await page.getByRole("button", { name: "Archive", exact: true }).click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Archive", exact: true })
        .click();
      await expect(success).toContainText("from revision 6 to revision 7");
      await library("Ninjas");
      await expect(
        page.getByRole("button", { name: /AI Natsu/ }),
      ).toBeVisible();
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toHaveCount(0);
      await goTo("Ninja Builder");
      const card = page.getByRole("region", {
        name: "Selected Ninja",
        exact: true,
      });
      await expect(
        card.getByRole("heading", { name: "Natsu Dragneel" }),
      ).toBeVisible();
      await card
        .getByRole("button", { name: "Change Ninja", exact: true })
        .click();
      const archivedSelector = page.getByRole("dialog", {
        name: "Select a Ninja",
      });
      await expect(
        archivedSelector.getByRole("button", { name: /^Select / }),
      ).toHaveCount(4);
      await page.keyboard.press("Escape");
      // Unarchive: back everywhere.
      await goTo("Manage Game Data");
      await tab("Ninjas");
      await page.getByLabel("Show").selectOption("ARCHIVED");
      await page
        .getByRole("button", { name: /Natsu Dragneel/ })
        .last()
        .click();
      await page
        .getByRole("button", { name: "Unarchive", exact: true })
        .click();
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Unarchive", exact: true })
        .click();
      await expect(success).toContainText("from revision 7 to revision 8");
      await library("Ninjas");
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();

      // 6. Delete the custom Ninja (nothing refers to it).
      await goTo("Manage Game Data");
      await tab("Ninjas");
      await page
        .getByRole("button", { name: /AI Natsu/ })
        .last()
        .click();
      await page.getByRole("button", { name: "Delete", exact: true }).click();
      const deleting = page.getByRole("alertdialog");
      await expect(deleting).toContainText("Nothing refers to it.");
      await deleting
        .getByRole("button", { name: "Delete permanently" })
        .click();
      await expect(success).toContainText("from revision 8 to revision 9");
      await library("Ninjas");
      await expect(page.getByRole("button", { name: /AI Natsu/ })).toHaveCount(
        0,
      );

      // The Audit sees the same catalogue; user data never changed; one backup per write.
      await goTo("Manage Game Data");
      await tab("Audit");
      await expect(page.getByTestId("audit-catalogue")).toContainText(
        "unlimited-ninja-reference@0.6.0+r9",
      );
      await expect(page.getByTestId("count-ERROR")).toHaveText("0");
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      const files = await readdir(join(data, "backups"));
      assert.equal(files.filter((f) => f.endsWith(".sqlite")).length, 8);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop renders corrupted SQLite without replacing it",
  { timeout: 90_000 },
  async () => {
    const data = join(suite, "corrupt");
    await mkdir(data);
    await writeFile(join(data, "catalogue.sqlite"), "broken SQLite");
    const app = await start(data, "corrupt");
    try {
      await expect(app.page.getByRole("alert")).toContainText(
        "Invalid catalogue data",
      );
      assert.equal(
        await readFile(join(data, "catalogue.sqlite"), "utf8"),
        "broken SQLite",
      );
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop renders unavailable database directory",
  { timeout: 90_000 },
  async () => {
    const file = join(suite, "unavailable");
    await writeFile(file, "occupied");
    const app = await start(join(file, "data"), "unavailable");
    try {
      await expect(app.page.getByRole("alert")).toContainText(
        "Database unavailable",
      );
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: manual Equipment Builder evaluates mixed progression without persistence",
  { timeout: 120_000 },
  async () => {
    const data = join(suite, "builder");
    const app = await start(data, "M5B-builder");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const library = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      await expect(library).toBeVisible();
      // Catalogue-first flow: search a piece, Add it (or Replace the slot's piece), choose a stage.
      const addPiece = async (title, stage) => {
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        await library
          .getByRole("button", { name: `${stage} ${title}`, exact: true })
          .click();
      };
      for (const [piece, stage] of [
        ["Kunai", "R2"],
        ["Armor", "R2"],
        ["Headband", "R1"],
        ["Cloak", "R1"],
        ["Boots", "BASE"],
        ["Belt", "BASE"],
      ])
        await addPiece(`Izanami ${piece}`, stage);
      const bonuses = page.getByRole("tabpanel", { name: /Active Bonuses/ });
      await expect(
        bonuses.getByRole("heading", { name: /Izanami.*2-piece.*R2/ }),
      ).toBeVisible();
      await expect(
        bonuses.getByRole("heading", { name: /Izanami.*4-piece.*R1/ }),
      ).toBeVisible();
      await expect(
        bonuses.getByRole("heading", { name: /Izanami.*6-piece.*BASE/ }),
      ).toBeVisible();
      await bonuses
        .getByText("Original source", { exact: true })
        .last()
        .click();
      await expect(bonuses.getByText(/Screenshot shows Attack/)).toBeVisible();
      await page
        .getByRole("heading", { name: "Equipment Builder", exact: true })
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M5B-mixed-progression.png"),
        fullPage: false,
      });
      await page
        .getByRole("tablist", { name: "Build result views" })
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M5B-result-tabs.png"),
        fullPage: false,
      });
      // A stage can be changed from the equipped card without removing the piece.
      const armorStage = page
        .getByRole("group", { name: "Armor", exact: true })
        .getByRole("combobox", { name: "Armor stage", exact: true });
      await armorStage.selectOption("R1");
      await expect(
        bonuses.getByRole("heading", { name: /Izanami.*2-piece.*R1/ }),
      ).toBeVisible();
      await armorStage.selectOption("R2");
      await expect(
        bonuses.getByRole("heading", { name: /Izanami.*2-piece.*R2/ }),
      ).toBeVisible();
      await page.getByRole("tab", { name: /^Static Summary/ }).click();
      const summary = page.getByRole("tabpanel", { name: /Static Summary/ });
      await expect(
        summary.getByRole("cell", { name: "+164000", exact: true }),
      ).toBeVisible();
      // A summary row expands into the ledger contributions Rust aggregated for it.
      await summary.getByRole("button", { name: "Expand row" }).first().click();
      await expect(
        summary.getByText("Contributions forming this total").first(),
      ).toBeVisible();
      await expect(summary.getByRole("listitem").first()).toBeVisible();
      // Sections collapse manually; their headings keep a summary and the results stay reachable.
      const libraryHeading = page.getByRole("button", {
        name: /^Equipment Library/,
      });
      const loadoutHeading = page.getByRole("button", {
        name: /^Current Loadout/,
      });
      await libraryHeading.click();
      await loadoutHeading.click();
      await expect(loadoutHeading).toContainText("6 / 6 equipped");
      await expect(libraryHeading).toHaveAttribute("aria-expanded", "false");
      await page
        .getByRole("tablist", { name: "Build result views" })
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M5B-collapsed.png"),
        fullPage: false,
      });
      await libraryHeading.click();
      await loadoutHeading.click();
      await expect(library.getByRole("searchbox")).toHaveValue("Izanami Belt");
      await page.getByRole("tab", { name: /^Conditional Effects/ }).click();
      await expect(
        page
          .getByRole("tabpanel", { name: /Conditional Effects/ })
          .getByText(/AFTER_SKILL/),
      ).toBeVisible();
      // Replacing the weapon keeps a single weapon and re-evaluates through Rust.
      await addPiece("Izanami Scroll", "R2");
      await page.getByRole("tab", { name: /^Static Summary/ }).click();
      await expect(
        summary.getByRole("cell", { name: "Strategy Attack", exact: true }),
      ).toBeVisible();
      await library.getByRole("searchbox").fill("Iron Will Kunai");
      await library
        .getByRole("button", { name: "Replace Iron Will Kunai", exact: true })
        .click();
      assert.deepEqual(
        await library
          .getByRole("group", { name: "Choose stage for Iron Will Kunai" })
          .getByRole("button")
          .allTextContents(),
        ["BASE", "R2", "✕"],
      );
      await page.keyboard.press("Escape");
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      await expect(
        page.getByText("0 / 6 equipped", { exact: false }),
      ).toBeVisible();
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: manual Accessory Builder resolves pairs and 8-piece with mixed stages",
  { timeout: 150_000 },
  async () => {
    const data = join(suite, "accessory-builder");
    const app = await start(data, "M5C-builder");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("button", { name: "Accessory Builder", exact: true })
        .click();
      const library = page.getByRole("region", {
        name: "Accessory Library",
        exact: true,
      });
      await expect(library).toBeVisible();
      await expect(
        page.getByRole("button", { name: /^Accessory Library/ }),
      ).toContainText("32 results");
      const addPiece = async (title, stage) => {
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        if (stage)
          await library
            .getByRole("button", { name: `${stage} ${title}`, exact: true })
            .click();
      };
      const pair = (family) =>
        page.getByRole("group", { name: `${family} pair`, exact: true });
      // R1 headband + BASE necklace: the Force pair is limited by the lowest piece.
      await addPiece("Izanami Headband", "R1");
      await addPiece("Izanami Necklace", "BASE");
      await expect(pair("Force")).toContainText("Active · Izanami BASE");
      // Pieces of different sets never form a pair.
      await addPiece("Radiance Pendant");
      await addPiece("Izanami Amulet", "BASE");
      await expect(pair("Chakra")).toContainText("different sets");
      // Replace with a same-set piece, then complete the loadout: 7 R1 + 1 BASE.
      await addPiece("Izanami Pendant", "R1");
      for (const piece of ["Amulet", "Bangle", "Bracelet", "Gloves", "Ring"])
        await addPiece(`Izanami ${piece}`, "R1");
      await expect(pair("Chakra")).toContainText("Active · Izanami R1");
      await expect(pair("Power")).toContainText("Active · Izanami R1");
      await expect(pair("Force")).toContainText("Active · Izanami BASE");
      const bonuses = page.getByRole("tabpanel", { name: /Active Bonuses/ });
      await expect(bonuses.getByText("8-piece bonus").first()).toBeVisible();
      await expect(
        bonuses.getByRole("heading", { name: /Izanami · 8-piece.*BASE/ }),
      ).toBeVisible();
      await expect(
        bonuses.getByRole("heading", { name: /Izanami · Force pair.*BASE/ }),
      ).toBeVisible();
      await expect(
        bonuses.getByRole("heading", { name: /Izanami · Chakra pair.*R1/ }),
      ).toBeVisible();
      await page
        .getByRole("heading", { name: "Accessory Builder", exact: true })
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M5C-mixed-stages.png"),
        fullPage: false,
      });
      await page
        .getByRole("tablist", { name: "Build result views" })
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M5C-result-tabs.png"),
        fullPage: false,
      });
      await page.getByRole("tab", { name: /^Static Summary/ }).click();
      const summary = page.getByRole("tabpanel", { name: /Static Summary/ });
      await expect(
        summary.getByRole("cell", { name: "+1390000", exact: true }),
      ).toBeVisible();
      await page.getByRole("tab", { name: /^Conditional Effects/ }).click();
      await expect(
        page
          .getByRole("tabpanel", { name: /Conditional Effects/ })
          .getByText("40% · per target")
          .first(),
      ).toBeVisible();
      // Changing the stage of a piece re-resolves the bonus in Rust: all R1 gives the R1 8-piece.
      await page
        .getByRole("group", { name: "Necklace", exact: true })
        .getByRole("combobox", { name: "Necklace stage", exact: true })
        .selectOption("R1");
      await page.getByRole("tab", { name: /^Active Bonuses/ }).click();
      await expect(
        bonuses.getByRole("heading", { name: /Izanami · 8-piece.*R1/ }),
      ).toBeVisible();
      // Collapsing is presentation only.
      const libraryHeading = page.getByRole("button", {
        name: /^Accessory Library/,
      });
      const loadoutHeading = page.getByRole("button", {
        name: /^Current Loadout/,
      });
      await libraryHeading.click();
      await loadoutHeading.click();
      await expect(loadoutHeading).toContainText("8 / 8 equipped");
      await libraryHeading.click();
      await loadoutHeading.click();
      await expect(library.getByRole("searchbox")).toHaveValue("Izanami Ring");
      // Senju has one unrecorded stage: it is never presented or resolved as BASE.
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      for (const piece of [
        "Headband",
        "Necklace",
        "Pendant",
        "Amulet",
        "Bangle",
        "Bracelet",
        "Gloves",
        "Ring",
      ])
        await addPiece(`Senju ${piece}`);
      await expect(
        bonuses.getByRole("heading", {
          name: /Senju · 8-piece.*Stage not recorded/,
        }),
      ).toBeVisible();
      await expect(
        page
          .getByRole("group", { name: "Ring", exact: true })
          .getByRole("combobox", { name: "Ring stage", exact: true }),
      ).toHaveValue("UNSPECIFIED");
      await page
        .getByRole("heading", { name: "Accessory Builder", exact: true })
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M5C-senju.png"),
        fullPage: false,
      });
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      await expect(
        page.getByText("0 / 8 equipped", { exact: false }).first(),
      ).toBeVisible();
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: contextual builder previews (Library vs Current Loadout) through hover and pin",
  { timeout: 150_000 },
  async () => {
    const data = join(suite, "previews");
    const app = await start(data, "M5C1-previews");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      const anyPreview = page.getByRole("region", { name: / preview$/ });
      const add = async (library, title, stage) => {
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        if (stage)
          await library
            .getByRole("button", { name: `${stage} ${title}`, exact: true })
            .click();
      };
      // ---- Accessories
      await page
        .getByRole("button", { name: "Accessory Builder", exact: true })
        .click();
      const lib = page.getByRole("region", {
        name: "Accessory Library",
        exact: true,
      });
      await expect(lib).toBeVisible();
      await lib.getByRole("searchbox").fill("Izanami Headband");
      // Library preview: catalogue data with a selectable stage, independent of the build.
      await page
        .getByRole("button", { name: "Izanami Headband — Library preview" })
        .hover();
      const libraryPanel = page.getByRole("region", {
        name: "Izanami Headband — Library preview",
      });
      await expect(libraryPanel).toContainText("Slot: Headband (Force)");
      await expect(libraryPanel).toContainText("Force pair");
      await expect(libraryPanel).toContainText("8-piece bonus");
      await expect(libraryPanel).not.toContainText("ACTIVE");
      await libraryPanel
        .getByRole("button", { name: "R1", exact: true })
        .click();
      await expect(libraryPanel).toContainText("HP +30%");
      await page.screenshot({ path: join(suite, "M5C1-library-preview.png") });
      // Focus moved into the panel with the stage button, so Escape closes it.
      await page.keyboard.press("Escape");
      await expect(anyPreview).toHaveCount(0);
      // Current Loadout preview: build-aware states resolved by Rust.
      await add(lib, "Izanami Headband", "R1");
      const loadoutTrigger = (name) =>
        page.getByRole("button", { name: `${name} — Loadout preview` });
      const loadoutPanel = (name) =>
        page.getByRole("region", { name: `${name} — Loadout preview` });
      await loadoutTrigger("Izanami Headband").hover();
      await expect(loadoutPanel("Izanami Headband")).toContainText(
        "Force pair1/2◐INCOMPLETE",
      );
      await expect(loadoutPanel("Izanami Headband")).toContainText(
        "Potential bonus · R1",
      );
      await expect(loadoutPanel("Izanami Headband")).not.toContainText(
        "Active bonus",
      );
      await page.screenshot({
        path: join(suite, "M5C1-loadout-incomplete.png"),
      });
      await page.mouse.move(5, 5);
      await add(lib, "Izanami Necklace", "BASE");
      await loadoutTrigger("Izanami Headband").click(); // pin
      await page.mouse.move(5, 5);
      await expect(loadoutPanel("Izanami Headband")).toContainText(
        "Force pair2/2 · BASE✓ACTIVE",
      );
      await expect(loadoutPanel("Izanami Headband")).toContainText(
        "Effective stage limited by Necklace (BASE)",
      );
      await expect(loadoutPanel("Izanami Headband")).toContainText(
        "Active bonus · BASE",
      );
      await page.screenshot({
        path: join(suite, "M5C1-loadout-mixed-active.png"),
      });
      // Clicking another trigger changes the pinned preview; Escape closes it.
      await loadoutTrigger("Izanami Necklace").click();
      await expect(loadoutPanel("Izanami Necklace")).toBeVisible();
      await expect(anyPreview).toHaveCount(1);
      await page.keyboard.press("Escape");
      await expect(anyPreview).toHaveCount(0);
      // Sets that differ block the pair.
      await add(lib, "Radiance Necklace");
      await loadoutTrigger("Izanami Headband").hover();
      await expect(loadoutPanel("Izanami Headband")).toContainText("BLOCKED");
      await expect(loadoutPanel("Izanami Headband")).toContainText(
        "Incompatible sets: Izanami and Radiance",
      );
      await page.screenshot({ path: join(suite, "M5C1-loadout-blocked.png") });
      await page.mouse.move(5, 5);
      // ---- Equipment: the preview explains only the inspected piece's set.
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const elib = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      for (const [title, stage] of [
        ["Iron Will Kunai", "R2"],
        ["Iron Will Armor", "R2"],
        ["Izanami Headband", "R1"],
        ["Izanami Cloak", "R1"],
        ["Yin-Yang Boots", "BASE"],
      ])
        await add(elib, title, stage);
      await loadoutTrigger("Iron Will Kunai").hover();
      const iron = loadoutPanel("Iron Will Kunai");
      await expect(iron).toContainText("Iron Will · 2/6");
      await expect(iron).toContainText("2-piece bonus2/2 · R2✓ACTIVE");
      await expect(iron).toContainText("4-piece bonus2/4◐INCOMPLETE");
      await expect(iron).toContainText("Potential bonus · R2");
      await expect(iron).not.toContainText("Izanami");
      await page.screenshot({
        path: join(suite, "M5C1-equipment-loadout.png"),
      });
      await page.mouse.move(5, 5);
      await loadoutTrigger("Yin-Yang Boots").hover();
      await expect(loadoutPanel("Yin-Yang Boots")).toContainText(
        "Yin-Yang · 1/6",
      );
      await expect(loadoutPanel("Yin-Yang Boots")).not.toContainText(
        "Iron Will",
      );
      await page.mouse.move(5, 5);
      await elib.getByRole("searchbox").fill("Izanami Armor");
      await page
        .getByRole("button", { name: "Izanami Armor — Library preview" })
        .click();
      await expect(
        page.getByRole("region", { name: "Izanami Armor — Library preview" }),
      ).toContainText("Type: Armor");
      await page.screenshot({
        path: join(suite, "M5C1-equipment-library.png"),
      });
      await page.keyboard.press("Escape");
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: semantic filters query existing Equipment and Accessory sets through Rust",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "semantic");
    const app = await start(data, "M5D-semantic");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const before = await readFile(join(data, "catalogue.sqlite"));
      const drawer = page.getByRole("dialog", { name: "Advanced filters" });
      const summary = (library) =>
        library.getByRole("region", { name: "Applied advanced filters" });
      // ---- Equipment: 6-piece cumulative Attack >= 40% (Yin-Yang 40, Izanami 41/42, Iron Will 28/33)
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const elib = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      await expect(elib).toContainText("24 results");
      await elib.getByRole("button", { name: "Advanced Filters" }).click();
      await expect(drawer).toBeVisible();
      await drawer.getByLabel("Scope").selectOption({ label: "6-piece" });
      await expect(drawer.getByLabel("Aggregation")).toBeVisible();
      await drawer
        .getByLabel("Aggregation")
        .selectOption({ label: "Cumulative" });
      await drawer.getByLabel("Stat 1").selectOption({ label: "Attack" });
      await drawer.getByLabel("Value 1").fill("40");
      await page.waitForTimeout(400);
      await page.screenshot({ path: join(suite, "M5D-equipment-drawer.png") });
      // The draft has not touched the Library yet.
      await expect(elib).toContainText("24 results");
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(drawer).toHaveCount(0);
      await expect(summary(elib)).toContainText(
        "6-piece · Cumulative · Any registered stage · Match ALL",
      );
      await expect(summary(elib)).toContainText("Attack >= 40%");
      await expect(summary(elib)).toContainText(
        "2 matching sets · 16 visible pieces",
      );
      await expect(
        elib.getByRole("article").filter({ hasText: "Iron Will" }),
      ).toHaveCount(0);
      await page.screenshot({ path: join(suite, "M5D-equipment-summary.png") });
      await elib.getByRole("searchbox").fill("Izanami Kunai");
      const tag = elib.getByRole("button", {
        name: "Izanami Kunai — semantic match",
      });
      await expect(tag).toContainText("MATCH · BASE, R1, R2");
      await tag.click();
      const explanation = page.getByRole("region", {
        name: "Izanami Kunai — semantic match",
      });
      await expect(explanation).toContainText("SEMANTIC MATCH");
      await expect(explanation).toContainText("Attack +42% >= 40%");
      await expect(explanation).toContainText("2-piece bonus +20%");
      await expect(explanation).toContainText("6-piece bonus +22%");
      await page.screenshot({ path: join(suite, "M5D-equipment-match.png") });
      await page.keyboard.press("Escape");
      await page.mouse.move(5, 5);
      // Specific stage that only Izanami records; Iron Will has no R1.
      await summary(elib).getByRole("button", { name: "Edit filters" }).click();
      await drawer.getByLabel("Stage").selectOption({ label: "R1" });
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(summary(elib)).toContainText("1 matching set");
      await expect(tag).toContainText("MATCH · R1");
      // The hover preview opens on the stage that justifies the match (R1), not on BASE.
      await elib
        .getByRole("button", { name: "Izanami Kunai — Library preview" })
        .hover();
      const matchPreview = page.getByRole("region", {
        name: "Izanami Kunai — Library preview",
      });
      await expect(
        matchPreview.getByRole("button", { name: "R1" }),
      ).toHaveAttribute("aria-pressed", "true");
      await page.screenshot({
        path: join(suite, "M9-1-preview-matching-stage.png"),
      });
      await page.mouse.move(5, 5);
      await expect(matchPreview).toHaveCount(0);
      // Clear all keeps Search.
      await summary(elib).getByRole("button", { name: "Clear all" }).click();
      await expect(summary(elib)).toHaveCount(0);
      await expect(elib.getByRole("searchbox")).toHaveValue("Izanami Kunai");
      // ---- Accessories: independent filter groups per zone of the loadout
      await page
        .getByRole("button", { name: "Accessory Builder", exact: true })
        .click();
      const alib = page.getByRole("region", {
        name: "Accessory Library",
        exact: true,
      });
      await expect(alib).toContainText("32 results");
      const cards = alib.getByRole("article");
      const group = (name) =>
        drawer.getByRole("group", { name: `${name} filter`, exact: true });
      const openFilters = async () =>
        alib.getByRole("button", { name: /^Advanced Filters/ }).click();
      // Case 1: Force pair, CC Resistance >= 25, matching pair (default).
      await openFilters();
      await drawer.getByRole("button", { name: "+ Force pair" }).click();
      await expect(
        drawer.getByRole("button", { name: "+ Force pair" }),
      ).toBeDisabled();
      const force = group("Force pair");
      await expect(force.getByLabel("Results")).toHaveValue("MATCHING_PAIR");
      await force
        .getByLabel("Force Stat 1")
        .selectOption({ label: "CC Resistance" });
      await force.getByLabel("Force Value 1").fill("25");
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(drawer).toHaveCount(0);
      await expect(summary(alib)).toContainText(
        "3 matching pairs · 6 visible pieces",
      );
      await expect(summary(alib)).toContainText("FORCE");
      await expect(alib).toContainText("6 results");
      // Only the two Force slots of each matching set, on the single page.
      await expect(cards).toHaveCount(6);
      for (const text of await cards.locator("strong").allTextContents())
        assert.match(text, /Headband|Necklace/);
      await page.screenshot({
        path: join(suite, "M5D-accessory-force-pair.png"),
      });
      // Case 2: add Chakra Pair (Attack >= 30) next to Force.
      await summary(alib).getByRole("button", { name: "Edit filters" }).click();
      await drawer.getByRole("button", { name: "+ Chakra pair" }).click();
      const chakra = group("Chakra pair");
      await chakra
        .getByLabel("Chakra Stat 1")
        .selectOption({ label: "Attack" });
      await chakra.getByLabel("Chakra Value 1").fill("30");
      await page.waitForTimeout(400);
      await page.screenshot({ path: join(suite, "M5D-accessory-drawer.png") });
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(summary(alib)).toContainText(
        "5 matching pairs · 10 visible pieces",
      );
      await expect(summary(alib).getByRole("listitem")).toHaveCount(2);
      await alib.getByRole("searchbox").fill("Guren");
      // Guren matches Force and Chakra: four pieces, not its other four.
      await expect(cards).toHaveCount(4);
      await expect(
        alib.getByRole("button", { name: "Guren Pendant — CHAKRA MATCH" }),
      ).toBeVisible();
      await expect(
        alib.getByRole("button", { name: "Guren Headband — FORCE MATCH" }),
      ).toBeVisible();
      await alib.getByRole("searchbox").fill("Radiance");
      await expect(cards).toHaveCount(2);
      await alib.getByRole("searchbox").fill("");
      await page.screenshot({
        path: join(suite, "M5D-accessory-two-scopes.png"),
      });
      // Simple filters act after the semantic candidates: only the candidate Necklaces.
      await alib
        .getByLabel("Filter by slot")
        .selectOption({ label: "Necklace" });
      await expect(cards).toHaveCount(3);
      await alib
        .getByLabel("Filter by slot")
        .selectOption({ label: "All slots" });
      // Case 3: Force projects the entire matching set (matching itself does not change).
      await summary(alib).getByRole("button", { name: "Edit filters" }).click();
      await group("Force pair")
        .getByLabel("Results")
        .selectOption({ label: "Entire matching set" });
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(summary(alib)).toContainText(
        "5 matching pairs · 26 visible pieces",
      );
      await expect(summary(alib)).toContainText("entire set");
      await alib.getByRole("searchbox").fill("Izanami");
      await expect(alib).toContainText("8 results"); // two pages of six
      await alib.getByRole("searchbox").fill("");
      // A piece that two groups project stays a single card with both reasons.
      await alib.getByRole("searchbox").fill("Guren Pendant");
      await expect(cards).toHaveCount(1);
      await expect(
        alib.getByRole("button", { name: "Guren Pendant — FORCE MATCH" }),
      ).toBeVisible();
      await expect(
        alib.getByRole("button", { name: "Guren Pendant — CHAKRA MATCH" }),
      ).toBeVisible();
      await alib
        .getByRole("button", { name: "Guren Pendant — CHAKRA MATCH" })
        .click();
      const accessoryExplanation = page.getByRole("region", {
        name: "Guren Pendant — CHAKRA MATCH",
      });
      await expect(accessoryExplanation).toContainText("Chakra pair");
      await expect(accessoryExplanation).toContainText("Attack +30% >= 30%");
      await page.screenshot({ path: join(suite, "M5D-accessory-match.png") });
      await page.keyboard.press("Escape");
      await page.mouse.move(5, 5);
      await alib.getByRole("searchbox").fill("");
      // UNSPECIFIED is not BASE: Force at BASE leaves Senju out, Force at "Stage not recorded" is Senju only.
      await summary(alib).getByRole("button", { name: "Edit filters" }).click();
      await group("Force pair")
        .getByLabel("Stage")
        .selectOption({ label: "Stage not recorded" });
      await drawer
        .getByRole("button", { name: "Remove Chakra filter" })
        .click();
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(summary(alib)).toContainText(
        "1 matching pair · 8 visible pieces",
      );
      await alib.getByRole("searchbox").fill("Senju Ring");
      await expect(
        alib.getByRole("button", { name: "Senju Ring — FORCE MATCH" }),
      ).toContainText("FORCE MATCH · Stage not recorded");
      await alib.getByRole("searchbox").fill("");
      // Case 4: Full Set (cumulative CC Resistance >= 100%) projects the eight pieces of Izanami.
      await summary(alib).getByRole("button", { name: "Edit filters" }).click();
      await drawer.getByRole("button", { name: "Remove Force filter" }).click();
      await drawer
        .getByRole("button", { name: "+ Full Set / 8-piece" })
        .click();
      const full = group("Full Set / 8-piece");
      await expect(full.getByLabel("Results")).toHaveCount(0);
      await full.getByLabel("Evaluation").selectOption("CUMULATIVE");
      await full
        .getByLabel("Full Set Stat 1")
        .selectOption({ label: "CC Resistance" });
      await full.getByLabel("Full Set Value 1").fill("100");
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(summary(alib)).toContainText(
        "1 matching full set · 8 visible pieces",
      );
      await alib.getByRole("searchbox").fill("Izanami Ring");
      await expect(
        alib.getByRole("button", { name: "Izanami Ring — FULL SET MATCH" }),
      ).toContainText("FULL SET MATCH · BASE, R1");
      await alib.getByRole("searchbox").fill("");
      await page.screenshot({
        path: join(suite, "M5D-accessory-full-set.png"),
      });
      // The 8-piece bonus alone gives only 5, so bonus only finds nothing.
      await summary(alib).getByRole("button", { name: "Edit filters" }).click();
      await group("Full Set / 8-piece")
        .getByLabel("Evaluation")
        .selectOption("BONUS_ONLY");
      await drawer.getByRole("button", { name: "Apply" }).click();
      await expect(summary(alib)).toContainText("0 matching full sets");
      await summary(alib).getByRole("button", { name: "Clear all" }).click();
      await expect(summary(alib)).toHaveCount(0);
      await expect(alib).toContainText("32 results");
      assert.deepEqual(await readFile(join(data, "catalogue.sqlite")), before);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

// ---- M5E: Saved Equipment and Accessory Loadouts (user-data.sqlite, apart from the catalogue) ----
const openSaved = async (page, title) => {
  await page
    .getByRole("button", { name: "Saved loadouts", exact: true })
    .click();
  const drawer = page.getByRole("dialog", { name: title, exact: true });
  await expect(drawer).toBeVisible();
  return drawer;
};
const savedCard = (drawer, name) =>
  drawer.getByRole("article", { name, exact: true });
const cardMenu = async (page, card, item) => {
  await card.getByRole("button", { name: /^More actions for / }).click();
  await page.getByRole("menuitem", { name: item, exact: true }).click();
};
const saveCurrent = async (page, name) => {
  await page.getByRole("button", { name: "Save current", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Save current loadout" });
  await dialog.getByRole("textbox").fill(name);
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText(`Saved “${name}”.`)).toBeVisible();
};
const stageOf = (page, slot) =>
  page
    .getByRole("group", { name: slot, exact: true })
    .getByRole("combobox", { name: `${slot} stage`, exact: true });

test(
  "real desktop: Saved Equipment Loadouts are created, applied, edited, duplicated, deleted and survive a restart",
  { timeout: 300_000 },
  async () => {
    const data = join(suite, "saved-equipment");
    let app = await start(data, "M5E-equipment");
    const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
    try {
      let page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const library = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      await expect(library).toBeVisible();
      const addPiece = async (title, stage) => {
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        await library
          .getByRole("button", { name: `${stage} ${title}`, exact: true })
          .click();
      };
      // Nothing to save yet.
      await expect(
        page.getByRole("button", { name: "Save current", exact: true }),
      ).toBeDisabled();
      for (const [piece, stage] of [
        ["Kunai", "R2"],
        ["Armor", "R1"],
        ["Headband", "BASE"],
        ["Cloak", "BASE"],
      ])
        await addPiece(`Izanami ${piece}`, stage);
      await expect(page.getByText("4 / 6 equipped").first()).toBeVisible();
      // Save current: a NEW saved loadout, partial 4/6.
      await page
        .getByRole("button", { name: "Save current", exact: true })
        .click();
      await page.screenshot({
        path: join(suite, "M5E-equipment-save-dialog.png"),
      });
      const dialog = page.getByRole("dialog", { name: "Save current loadout" });
      await expect(
        dialog.getByRole("button", { name: "Save", exact: true }),
      ).toBeDisabled();
      await dialog.getByRole("textbox").fill("  Iron Will Test ");
      await dialog.getByRole("button", { name: "Save", exact: true }).click();
      await expect(page.getByText("Saved “Iron Will Test”.")).toBeVisible();
      let drawer = await openSaved(page, "Saved Equipment Loadouts");
      let card = savedCard(drawer, "Iron Will Test");
      await expect(card).toContainText("4/6 · Partial");
      await expect(card).toContainText("Izanami ×4");
      await page.screenshot({ path: join(suite, "M5E-equipment-drawer.png") });
      await page.keyboard.press("Escape");
      // Clear the draft, apply the saved loadout: exactly its pieces and stages, nothing merged.
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      await expect(page.getByText("0 / 6 equipped").first()).toBeVisible();
      drawer = await openSaved(page, "Saved Equipment Loadouts");
      await savedCard(drawer, "Iron Will Test")
        .getByRole("button", { name: "Apply Iron Will Test", exact: true })
        .click();
      await expect(drawer).toHaveCount(0);
      await expect(page.getByText("4 / 6 equipped").first()).toBeVisible();
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await expect(stageOf(page, "Armor")).toHaveValue("R1");
      await expect(stageOf(page, "Headband")).toHaveValue("BASE");
      await expect(stageOf(page, "Cloak")).toHaveValue("BASE");
      await expect(
        page.getByRole("group", { name: "Boots", exact: true }),
      ).toContainText("Empty");
      await expect(
        page.getByRole("group", { name: "Belt", exact: true }),
      ).toContainText("Empty");
      // The result is the same evaluation as a hand-built loadout.
      await expect(
        page
          .getByRole("tabpanel", { name: /Active Bonuses/ })
          .getByRole("heading", { name: /Izanami.*2-piece/ }),
      ).toBeVisible();
      // No live link: changing the draft never changes the saved loadout.
      await stageOf(page, "Armor").selectOption("BASE");
      drawer = await openSaved(page, "Saved Equipment Loadouts");
      card = savedCard(drawer, "Iron Will Test");
      await card.getByText("Saved pieces").click();
      await expect(card).toContainText(/Armor.*Izanami Armor · R1/);
      // Applying over a different draft asks first, and Cancel changes nothing.
      await card
        .getByRole("button", { name: "Apply Iron Will Test", exact: true })
        .click();
      const replace = page.getByRole("alertdialog", {
        name: "Replace current loadout?",
      });
      await expect(replace).toContainText(
        "Applying “Iron Will Test” will replace your current Equipment selections.",
      );
      await replace.getByRole("button", { name: "Cancel" }).click();
      await expect(stageOf(page, "Armor")).toHaveValue("BASE");
      // Explicit update from current (confirmed) is the only way the saved loadout changes.
      await cardMenu(page, card, "Update from current");
      await page
        .getByRole("alertdialog", { name: "Update “Iron Will Test”?" })
        .getByRole("button", { name: "Update", exact: true })
        .click();
      await expect(
        page.getByText("Updated “Iron Will Test” from the current loadout."),
      ).toBeVisible();
      await expect(card).toContainText(/Armor.*Izanami Armor · BASE/);
      // Rename, duplicate (new identity, proposed name) and delete (confirmed).
      await cardMenu(page, card, "Rename");
      const rename = page.getByRole("dialog", { name: "Rename loadout" });
      await rename.getByRole("textbox").fill("Speed Test");
      await rename.getByRole("button", { name: "Rename", exact: true }).click();
      card = savedCard(drawer, "Speed Test");
      await expect(card).toBeVisible();
      await cardMenu(page, card, "Duplicate");
      const duplicate = page.getByRole("dialog", { name: "Duplicate loadout" });
      await expect(duplicate.getByRole("textbox")).toHaveValue(
        "Speed Test (copy)",
      );
      await duplicate
        .getByRole("button", { name: "Duplicate", exact: true })
        .click();
      await expect(savedCard(drawer, "Speed Test (copy)")).toBeVisible();
      await cardMenu(page, savedCard(drawer, "Speed Test (copy)"), "Delete");
      const confirm = page.getByRole("alertdialog", {
        name: "Delete “Speed Test (copy)”?",
      });
      await confirm.getByRole("button", { name: "Cancel" }).click();
      await expect(savedCard(drawer, "Speed Test (copy)")).toBeVisible();
      await cardMenu(page, savedCard(drawer, "Speed Test (copy)"), "Delete");
      await page
        .getByRole("alertdialog", { name: "Delete “Speed Test (copy)”?" })
        .getByRole("button", { name: "Delete", exact: true })
        .click();
      await expect(savedCard(drawer, "Speed Test (copy)")).toHaveCount(0);
      // Deleting never touched the current loadout.
      await expect(page.getByText("4 / 6 equipped").first()).toBeVisible();
      await page.keyboard.press("Escape");
      // A complete loadout reads 6/6 · Complete.
      for (const [piece, stage] of [
        ["Boots", "BASE"],
        ["Belt", "R2"],
      ])
        await addPiece(`Iron Will ${piece}`, stage);
      await saveCurrent(page, "Mixed six");
      drawer = await openSaved(page, "Saved Equipment Loadouts");
      await expect(savedCard(drawer, "Mixed six")).toContainText(
        "6/6 · Complete",
      );
      await expect(savedCard(drawer, "Mixed six")).toContainText("Izanami ×4");
      await expect(savedCard(drawer, "Mixed six")).toContainText(
        "Iron Will ×2",
      );
      await page.keyboard.press("Escape");
      // The catalogue was never touched by any of this; user data has its own file.
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.ok((await readFile(join(data, "user-data.sqlite"))).length > 0);
      assert.deepEqual(app.errors, []);
      await app.close();
      // Restart in isolation: the loadouts persisted.
      app = await start(data, "M5E-equipment-reopened");
      page = app.page;
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      await expect(page.getByText("0 / 6 equipped").first()).toBeVisible();
      drawer = await openSaved(page, "Saved Equipment Loadouts");
      await expect(drawer.getByRole("article")).toHaveCount(2);
      card = savedCard(drawer, "Speed Test");
      await expect(card).toContainText("4/6 · Partial");
      await expect(savedCard(drawer, "Mixed six")).toContainText(
        "6/6 · Complete",
      );
      await card.getByText("Saved pieces").click();
      await expect(card).toContainText(/Armor.*Izanami Armor · BASE/);
      await card
        .getByRole("button", { name: "Apply Speed Test", exact: true })
        .click();
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await expect(stageOf(page, "Armor")).toHaveValue("BASE");
      await app.close();
      // A stale saved loadout (a stage the catalogue no longer records) is kept and flagged.
      const { DatabaseSync } = await import("node:sqlite");
      const db = new DatabaseSync(join(data, "user-data.sqlite"));
      db.exec(
        `INSERT INTO saved_equipment_loadouts(name, created_at, updated_at) VALUES ('Stale', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
         INSERT INTO saved_equipment_loadout_slots SELECT last_insert_rowid(), 'armor', 'equipment_set:iron_will', 'equipment_piece:iron_will_armor', 'R1';`,
      );
      db.close();
      app = await start(data, "M5E-needs-attention");
      page = app.page;
      await page
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      drawer = await openSaved(page, "Saved Equipment Loadouts");
      card = savedCard(drawer, "Stale");
      await expect(card).toContainText("Needs attention");
      await expect(card).toContainText(/stage R1 is no longer recorded/);
      await expect(
        card.getByRole("button", { name: "Apply Stale", exact: true }),
      ).toBeDisabled();
      await page.screenshot({
        path: join(suite, "M5E-equipment-needs-attention.png"),
      });
      await cardMenu(page, card, "Delete");
      await page
        .getByRole("alertdialog", { name: "Delete “Stale”?" })
        .getByRole("button", { name: "Delete", exact: true })
        .click();
      await expect(savedCard(drawer, "Stale")).toHaveCount(0);
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

test(
  "real desktop: Saved Accessory Loadouts keep mixed sets, stages and UNSPECIFIED through a restart",
  { timeout: 300_000 },
  async () => {
    const data = join(suite, "saved-accessories");
    let app = await start(data, "M5E-accessory");
    try {
      let page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      await page
        .getByRole("button", { name: "Accessory Builder", exact: true })
        .click();
      const library = page.getByRole("region", {
        name: "Accessory Library",
        exact: true,
      });
      await expect(library).toBeVisible();
      const addPiece = async (title, stage) => {
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        if (stage)
          await library
            .getByRole("button", { name: `${stage} ${title}`, exact: true })
            .click();
      };
      await expect(
        page.getByRole("button", { name: "Save current", exact: true }),
      ).toBeDisabled();
      // Mixed sets and stages: Force = Izanami R1 + Izanami R1, Chakra = Radiance + Izanami.
      await addPiece("Izanami Headband", "R1");
      await addPiece("Izanami Necklace", "R1");
      await addPiece("Radiance Pendant");
      await addPiece("Izanami Amulet", "BASE");
      await expect(page.getByText("4 / 8 equipped").first()).toBeVisible();
      await saveCurrent(page, "Mixed CC build");
      let drawer = await openSaved(page, "Saved Accessory Loadouts");
      let card = savedCard(drawer, "Mixed CC build");
      await expect(card).toContainText("4/8 · Partial");
      await expect(card).toContainText("FORCE");
      await expect(card).toContainText("Izanami R1");
      await expect(card).toContainText("Different sets: no pair bonus");
      await expect(card).not.toContainText(/Active/);
      await page.screenshot({ path: join(suite, "M5E-accessory-drawer.png") });
      await page.keyboard.press("Escape");
      // Clear, apply: the exact pieces and stages come back.
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      await expect(page.getByText("0 / 8 equipped").first()).toBeVisible();
      drawer = await openSaved(page, "Saved Accessory Loadouts");
      await savedCard(drawer, "Mixed CC build")
        .getByRole("button", { name: "Apply Mixed CC build", exact: true })
        .click();
      await expect(page.getByText("4 / 8 equipped").first()).toBeVisible();
      await expect(stageOf(page, "Headband")).toHaveValue("R1");
      await expect(stageOf(page, "Necklace")).toHaveValue("R1");
      await expect(stageOf(page, "Amulet")).toHaveValue("BASE");
      await expect(
        page.getByRole("group", { name: "Ring", exact: true }),
      ).toContainText("Empty");
      const pair = (family) =>
        page.getByRole("group", { name: `${family} pair`, exact: true });
      await expect(pair("Force")).toContainText("Active · Izanami R1");
      await expect(pair("Chakra")).toContainText("different sets");
      // Change the draft, then explicitly update the saved loadout from it.
      await stageOf(page, "Necklace").selectOption("BASE");
      drawer = await openSaved(page, "Saved Accessory Loadouts");
      card = savedCard(drawer, "Mixed CC build");
      await card.getByText("Saved pieces").click();
      await expect(card).toContainText(/Necklace.*Izanami Necklace · R1/);
      await cardMenu(page, card, "Update from current");
      await page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Update", exact: true })
        .click();
      await expect(card).toContainText(/Necklace.*Izanami Necklace · BASE/);
      await page.keyboard.press("Escape");
      // A Senju loadout keeps its unrecorded stage exactly (never BASE).
      await page
        .getByRole("button", { name: "Clear All", exact: true })
        .click();
      for (const piece of ["Headband", "Necklace", "Ring"])
        await addPiece(`Senju ${piece}`);
      await saveCurrent(page, "Senju bits");
      drawer = await openSaved(page, "Saved Accessory Loadouts");
      await expect(savedCard(drawer, "Senju bits")).toContainText(
        "3/8 · Partial",
      );
      await expect(savedCard(drawer, "Senju bits")).toContainText(
        "Senju (stage not recorded)",
      );
      await page.keyboard.press("Escape");
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(app.errors, []);
      await app.close();
      // Restart in isolation and apply both.
      app = await start(data, "M5E-accessory-reopened");
      page = app.page;
      await page
        .getByRole("button", { name: "Accessory Builder", exact: true })
        .click();
      await expect(page.getByText("0 / 8 equipped").first()).toBeVisible();
      drawer = await openSaved(page, "Saved Accessory Loadouts");
      await expect(drawer.getByRole("article")).toHaveCount(2);
      await savedCard(drawer, "Senju bits")
        .getByRole("button", { name: "Apply Senju bits", exact: true })
        .click();
      await expect(stageOf(page, "Ring")).toHaveValue("UNSPECIFIED");
      drawer = await openSaved(page, "Saved Accessory Loadouts");
      await savedCard(drawer, "Mixed CC build")
        .getByRole("button", { name: "Apply Mixed CC build", exact: true })
        .click();
      await page
        .getByRole("alertdialog", { name: "Replace current loadout?" })
        .getByRole("button", { name: "Replace", exact: true })
        .click();
      await expect(page.getByText("4 / 8 equipped").first()).toBeVisible();
      await expect(stageOf(page, "Necklace")).toHaveValue("BASE");
      await expect(
        page.getByRole("group", { name: "Ring", exact: true }),
      ).toContainText("Empty");
      // The Technical view shows where user data lives.
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Ninjas$/ })
        .click();
      await page.getByRole("button", { name: /Natsu Dragneel/ }).click();
      await page
        .getByRole("tab", { name: "Technical / Developer Details" })
        .click();
      await page.locator("details.technical > summary").click();
      await expect(page.locator("details.technical")).toContainText(
        join(data, "user-data.sqlite"),
      );
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

// ---- M6: the Ninja Builder (one Ninja with its own Equipment and Accessories) ---------------------
test(
  "real desktop: Ninja Builder selects a Ninja, keeps two tabs, applies Saved Loadouts, flags weapons and keeps its draft",
  { timeout: 420_000 },
  async () => {
    const data = join(suite, "ninja-builder");
    let app = await start(data, "M6-ninja-builder");
    try {
      let page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      const builders = page.locator("aside");
      const goTo = (name) =>
        builders.getByRole("button", { name, exact: true }).click();
      const pieceAdder = (region) => async (title, stage) => {
        const library = page.getByRole("region", { name: region, exact: true });
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        if (stage)
          await library
            .getByRole("button", { name: `${stage} ${title}`, exact: true })
            .click();
      };
      const addEquipment = pieceAdder("Equipment Library");
      const addAccessory = pieceAdder("Accessory Library");

      // Saved Loadouts made in the standalone builders are the bridge to the Ninja Builder.
      await goTo("Equipment Builder");
      await expect(
        page.getByRole("region", { name: "Equipment Library", exact: true }),
      ).toBeVisible();
      await addEquipment("Izanami Kunai", "R2");
      await addEquipment("Izanami Armor", "R2");
      await saveCurrent(page, "Kunai test");
      await goTo("Accessory Builder");
      await expect(
        page.getByRole("region", { name: "Accessory Library", exact: true }),
      ).toBeVisible();
      await addAccessory("Senju Gloves");
      await addAccessory("Senju Ring");
      await saveCurrent(page, "Power pair");

      // 1-2. Open the Ninja Builder: nothing is selected until a Ninja is chosen.
      await goTo("Ninja Builder");
      await expect(
        page.getByRole("heading", { name: "No Ninja selected" }),
      ).toBeVisible();
      await expect(page.getByRole("tablist")).toHaveCount(0);
      await page
        .getByRole("button", { name: "Select Ninja", exact: true })
        .click();
      const selector = page.getByRole("dialog", { name: "Select a Ninja" });
      await expect(
        selector.getByRole("button", { name: /^Select / }),
      ).toHaveCount(4);
      await selector.getByRole("searchbox").fill("natsu");
      await expect(selector.getByText("1 results")).toBeVisible();
      await selector
        .getByRole("button", { name: "Select Natsu Dragneel", exact: true })
        .click();
      const card = page.getByRole("region", {
        name: "Selected Ninja",
        exact: true,
      });
      await expect(
        card.getByRole("heading", { name: "Natsu Dragneel" }),
      ).toBeVisible();
      await expect(card).toContainText("Support · Genjutsu · SSR");
      await expect(card).toContainText("24,500");
      await expect(card).toContainText("growth 24.5");
      await expect(card).toContainText("Power");
      // 3-4. Nature and Awakening: only the stages of this Ninja.
      const nature = card
        .locator("label", { hasText: "Nature" })
        .locator("select");
      const awakening = card
        .locator("label", { hasText: "Awakening" })
        .locator("select");
      await expect(awakening.locator("option")).toHaveText([
        "No awakening",
        "Awakening 1",
        "Awakening 2",
      ]);
      await expect(card).toContainText(
        "No effect of this Ninja selects targets by Nature",
      );
      await nature.selectOption("FIRE");
      await awakening.selectOption("AW2");
      await expect(card).toContainText(
        "1 effect of this Ninja selects targets by Nature.",
      );
      // The details drawer shows what is in force at Awakening 2 (resolved by Rust).
      await card
        .getByRole("button", { name: "Ninja details", exact: true })
        .click();
      const details = page.getByRole("dialog", { name: "Ninja details" });
      await expect(
        details.getByRole("heading", { name: /Talent Awakening AW2/ }),
      ).toBeVisible();
      await expect(details).not.toContainText("effect:natsu:aw1");
      await page.keyboard.press("Escape");
      await expect(details).toHaveCount(0);

      // 5. Equipment by hand: a Scroll (Genjutsu) and two more pieces.
      const equipmentTab = page.getByRole("tab", { name: /^Equipment/ });
      const accessoriesTab = page.getByRole("tab", { name: /^Accessories/ });
      await expect(
        page.getByRole("region", { name: "Equipment Library", exact: true }),
      ).toBeVisible();
      // A Kunai cannot be added for a Genjutsu Ninja: it stays visible and labelled.
      const library = page.getByRole("region", {
        name: "Equipment Library",
        exact: true,
      });
      await library.getByRole("searchbox").fill("Izanami Kunai");
      await expect(
        library.getByRole("button", { name: "Add Izanami Kunai", exact: true }),
      ).toBeDisabled();
      await expect(library).toContainText(
        "Kunai is incompatible with this Genjutsu Ninja",
      );
      await addEquipment("Izanami Scroll", "R2");
      await addEquipment("Izanami Armor", "R2");
      await addEquipment("Izanami Headband", "R1");
      await expect(equipmentTab).toContainText("3/6");
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await expect(stageOf(page, "Headband")).toHaveValue("R1");
      await expect(
        page.getByRole("region", { name: "Build issues" }),
      ).toHaveCount(0);

      // 6-7. Accessories tab: only its editor is visible.
      await accessoriesTab.click();
      await expect(
        page.getByRole("region", { name: "Accessory Library", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("region", { name: "Equipment Library", exact: true }),
      ).toHaveCount(0);
      await addAccessory("Senju Headband");
      await addAccessory("Senju Necklace");
      await expect(accessoriesTab).toContainText("2/8");
      await expect(
        page.getByRole("group", { name: "Force pair", exact: true }),
      ).toContainText("Active · Senju");
      // 8. Back to Equipment: untouched, search text included.
      await equipmentTab.click();
      await expect(equipmentTab).toContainText("3/6");
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await expect(library.getByRole("searchbox")).toHaveValue(
        "Izanami Headband",
      );
      await expect(
        page.getByRole("tab", { name: /^Accessories/ }),
      ).toContainText("2/8");

      // 11. The composed result: Ninja + Equipment + Accessories, no final stats.
      const results = page.getByRole("region", {
        name: "Ninja Build results",
        exact: true,
      });
      const overview = results.getByRole("tabpanel", { name: /Overview/ });
      await expect(overview).toContainText("Valid");
      await expect(
        overview.getByRole("region", { name: "Equipment", exact: true }),
      ).toContainText("3 / 6 equipped · Partial");
      await expect(
        overview.getByRole("region", { name: "Accessories", exact: true }),
      ).toContainText("2 / 8 equipped · Partial");
      const force = overview.getByRole("row", { name: /^Force/ });
      await expect(force).toContainText("24,500");
      await expect(force).toContainText("+");
      await expect(overview).not.toContainText(
        /Final (Physical|Strategy) Attack/,
      );
      await overview.getByText("Final values not calculated").click();
      await expect(overview).toContainText("Physical Attack");
      await results.getByRole("tab", { name: /^Static Contributions/ }).click();
      await expect(
        results
          .getByRole("tabpanel", { name: /Static Contributions/ })
          .getByRole("row"),
      ).not.toHaveCount(1);
      await results.getByRole("tab", { name: /^Conditional/ }).click();
      const context = results.getByRole("tabpanel", { name: /Conditional/ });
      await expect(context).toContainText("FORMATION_CONTEXT_REQUIRED");
      await expect(context).toContainText(
        "Needs allies, enemies or a formation; a single-Ninja build has none.",
      );
      await results.getByRole("tab", { name: /^Detailed Ledger/ }).click();
      const ledger = results.getByRole("tabpanel", { name: /Detailed Ledger/ });
      await ledger.getByLabel("Rows per page").selectOption("50");
      const origins = await ledger
        .getByRole("row")
        .locator("td:first-child")
        .allTextContents();
      for (const origin of ["Ninja", "Equipment", "Accessories"])
        assert.ok(origins.includes(origin), `${origin} in ${origins}`);
      await expect(ledger).toContainText(
        "Natsu Dragneel · Talent Awakening AW2",
      );
      await page.screenshot({ path: join(suite, "M6-ninja-overview.png") });

      // 9-10, 12. Saved Loadouts are applied by copy. A Kunai for a Genjutsu Ninja is copied, kept
      // exactly and flagged: Needs attention, never corrected.
      await page
        .getByRole("button", { name: "Saved loadouts", exact: true })
        .click();
      let drawer = page.getByRole("dialog", {
        name: "Saved Equipment Loadouts",
        exact: true,
      });
      await savedCard(drawer, "Kunai test")
        .getByRole("button", { name: "Apply Kunai test", exact: true })
        .click();
      await page
        .getByRole("alertdialog", { name: "Replace current loadout?" })
        .getByRole("button", { name: "Replace", exact: true })
        .click();
      await expect(equipmentTab).toContainText("2/6");
      const issues = page.getByRole("region", { name: "Build issues" });
      await expect(issues).toContainText("Needs attention");
      await expect(issues).toContainText(
        "Kunai is incompatible with this Genjutsu Ninja",
      );
      await expect(
        page.getByRole("group", { name: "Weapon", exact: true }),
      ).toContainText("Izanami Kunai");
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      // The Accessories were not touched by applying an Equipment loadout.
      await expect(accessoriesTab).toContainText("2/8");
      await page.screenshot({
        path: join(suite, "M6-ninja-needs-attention.png"),
      });
      // 13. Correct it by hand: replace the Kunai with a Scroll.
      await addEquipment("Izanami Scroll", "R2");
      await expect(
        page.getByRole("region", { name: "Build issues" }),
      ).toHaveCount(0);
      // The Accessory Saved Loadout replaces the Accessory draft only.
      await accessoriesTab.click();
      await page
        .getByRole("button", { name: "Saved loadouts", exact: true })
        .click();
      drawer = page.getByRole("dialog", {
        name: "Saved Accessory Loadouts",
        exact: true,
      });
      await savedCard(drawer, "Power pair")
        .getByRole("button", { name: "Apply Power pair", exact: true })
        .click();
      await page
        .getByRole("alertdialog", { name: "Replace current loadout?" })
        .getByRole("button", { name: "Replace", exact: true })
        .click();
      await expect(accessoriesTab).toContainText("2/8");
      await expect(
        page.getByRole("group", { name: "Power pair", exact: true }),
      ).toContainText("Active · Senju");
      await expect(
        page.getByRole("group", { name: "Force pair", exact: true }),
      ).not.toContainText("Active");
      await equipmentTab.click();
      await expect(equipmentTab).toContainText("2/6");

      // A second way to get an incompatible weapon: change the Ninja. Nothing is converted.
      await card
        .getByRole("button", { name: "Change Ninja", exact: true })
        .click();
      await page
        .getByRole("dialog", { name: "Select a Ninja" })
        .getByRole("button", { name: "Select Shodai Hokage", exact: true })
        .click();
      await expect(
        card.getByRole("heading", { name: "Shodai Hokage" }),
      ).toBeVisible();
      await expect(nature).toHaveValue("NONE");
      await expect(awakening).toHaveValue("BASE");
      await expect(
        page.getByRole("region", { name: "Build issues" }),
      ).toContainText("Scroll is incompatible with this Taijutsu Ninja");
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await expect(equipmentTab).toContainText("2/6");
      await expect(accessoriesTab).toContainText("2/8");
      await addEquipment("Izanami Shuriken", "R2");
      await expect(
        page.getByRole("region", { name: "Build issues" }),
      ).toHaveCount(0);

      // 14-15. Leave the Ninja Builder and come back: the draft is there.
      await nature.selectOption("WATER");
      await page
        .getByRole("navigation")
        .getByRole("button", { name: /Ninjas$/ })
        .click();
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      await goTo("Ninja Builder");
      await expect(
        card.getByRole("heading", { name: "Shodai Hokage" }),
      ).toBeVisible();
      await expect(nature).toHaveValue("WATER");
      await expect(equipmentTab).toContainText("2/6");
      await expect(accessoriesTab).toContainText("2/8");
      // The standalone builders have drafts of their own, untouched by the Ninja Build.
      await goTo("Equipment Builder");
      await expect(page.getByText("2 / 6 equipped").first()).toBeVisible();
      await goTo("Accessory Builder");
      await expect(page.getByText("2 / 8 equipped").first()).toBeVisible();

      // Nothing of the Ninja Build was written anywhere.
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      const { DatabaseSync } = await import("node:sqlite");
      const db = new DatabaseSync(join(data, "user-data.sqlite"));
      const tables = db
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
        .all()
        .map((r) => r.name);
      // Saved Ninja Builds exist since M6.1, but the draft itself is never written.
      const savedBuilds = db
        .prepare("SELECT count(*) AS n FROM saved_ninja_builds")
        .get().n;
      db.close();
      assert.ok(tables.includes("saved_ninja_builds"), tables.join());
      assert.equal(savedBuilds, 0, "an unsaved Ninja Build is never written");
      assert.deepEqual(app.errors, []);
      await app.close();
      // A restart starts a new session: the build was temporary.
      app = await start(data, "M6-ninja-builder-reopened");
      page = app.page;
      await page
        .locator("aside")
        .getByRole("button", { name: "Ninja Builder", exact: true })
        .click();
      await expect(
        page.getByRole("heading", { name: "No Ninja selected" }),
      ).toBeVisible();
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);

// ---- M6.1: Save Ninja ---------------------------------------------------------------------------
test(
  "real desktop: Save Ninja stores a copy of the whole Ninja Build, loads it back after a restart and touches neither the catalogue nor Saved Loadouts",
  { timeout: 420_000 },
  async () => {
    const data = join(suite, "save-ninja");
    let app = await start(data, "M6-1-save-ninja");
    try {
      let page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      const goTo = (name) =>
        page
          .locator("aside")
          .getByRole("button", { name, exact: true })
          .click();
      const pieceAdder = (region) => async (title, stage) => {
        const library = page.getByRole("region", { name: region, exact: true });
        await library.getByRole("searchbox").fill(title);
        await library
          .getByRole("button", { name: new RegExp(`^(Add|Replace) ${title}$`) })
          .click();
        if (stage)
          await library
            .getByRole("button", { name: `${stage} ${title}`, exact: true })
            .click();
      };
      const addEquipment = pieceAdder("Equipment Library");
      const addAccessory = pieceAdder("Accessory Library");
      // Locators belong to one page: they are bound again after the app restarts.
      let card, nature, awakening, equipmentTab, accessoriesTab;
      const bind = () => {
        card = page.getByRole("region", {
          name: "Selected Ninja",
          exact: true,
        });
        nature = card.locator("label", { hasText: "Nature" }).locator("select");
        awakening = card
          .locator("label", { hasText: "Awakening" })
          .locator("select");
        equipmentTab = page.getByRole("tab", { name: /^Equipment/ });
        accessoriesTab = page.getByRole("tab", { name: /^Accessories/ });
      };
      bind();
      const pick = async (name) => {
        const selector = page.getByRole("dialog", { name: "Select a Ninja" });
        await selector.getByRole("searchbox").fill(name);
        await selector
          .getByRole("button", { name: `Select ${name}`, exact: true })
          .click();
      };
      const openSaved = async () => {
        await page
          .getByRole("button", { name: "Saved Ninjas", exact: true })
          .click();
        return page.getByRole("dialog", { name: "Saved Ninja Builds" });
      };
      const menu = async (drawer, name, action) => {
        await drawer
          .getByRole("button", {
            name: `More actions for ${name}`,
            exact: true,
          })
          .click();
        await drawer.getByRole("menuitem", { name: action }).click();
      };

      // Nothing to save before a Ninja is selected.
      await goTo("Ninja Builder");
      await expect(
        page.getByRole("button", { name: "Save Ninja", exact: true }),
      ).toBeDisabled();
      await page
        .getByRole("button", { name: "Select Ninja", exact: true })
        .click();
      await pick("Natsu Dragneel");
      await expect(
        card.getByRole("heading", { name: "Natsu Dragneel" }),
      ).toBeVisible();

      // A configured Ninja: Nature, Awakening, Equipment and Accessories.
      await nature.selectOption("FIRE");
      await awakening.selectOption("AW2");
      await addEquipment("Izanami Scroll", "R2");
      await addEquipment("Izanami Armor", "R2");
      await accessoriesTab.click();
      await addAccessory("Senju Headband");
      await addAccessory("Senju Necklace");
      await expect(accessoriesTab).toContainText("2/8");
      await equipmentTab.click();
      await expect(equipmentTab).toContainText("2/6");

      // Save Ninja: an explicit name, then it is listed with everything it keeps.
      await page
        .getByRole("button", { name: "Save Ninja", exact: true })
        .click();
      const saveDialog = page.getByRole("dialog", { name: "Save Ninja" });
      await expect(saveDialog).toContainText("Equipment (2/6)");
      await expect(saveDialog).toContainText("Accessories (2/8)");
      await saveDialog.getByLabel("Name").fill("Fire Natsu");
      await saveDialog
        .getByRole("button", { name: "Save", exact: true })
        .click();
      await expect(page.getByText("Saved Ninja “Fire Natsu”.")).toBeVisible();
      let drawer = await openSaved();
      const saved = drawer.getByRole("article", {
        name: "Fire Natsu",
        exact: true,
      });
      await expect(saved).toContainText("Natsu Dragneel");
      await expect(saved).toContainText("Support · Genjutsu");
      await expect(saved).toContainText("Nature Fire · Awakening 2");
      await expect(saved).toContainText("Equipment 2/6");
      await expect(saved).toContainText("Accessories 2/8");
      await page.screenshot({ path: join(suite, "M6-1-saved-ninjas.png") });
      await page.keyboard.press("Escape");
      await expect(drawer).toHaveCount(0);

      // Change the draft completely: another Ninja (Nature and Awakening reset), then load it back.
      await card.getByRole("button", { name: "Change Ninja" }).click();
      await pick("Shodai Hokage");
      await expect(
        card.getByRole("heading", { name: "Shodai Hokage" }),
      ).toBeVisible();
      await expect(nature).toHaveValue("NONE");
      drawer = await openSaved();
      await drawer
        .getByRole("button", { name: "Load Fire Natsu", exact: true })
        .click();
      await page
        .getByRole("alertdialog", { name: "Replace the current Ninja Build?" })
        .getByRole("button", { name: "Replace" })
        .click();
      await expect(
        card.getByRole("heading", { name: "Natsu Dragneel" }),
      ).toBeVisible();
      await expect(nature).toHaveValue("FIRE");
      await expect(awakening).toHaveValue("AW2");
      await expect(equipmentTab).toContainText("2/6");
      await expect(accessoriesTab).toContainText("2/8");
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await expect(
        page.getByRole("region", { name: "Build issues" }),
      ).toHaveCount(0);

      // Update from current (Nature changed) and Duplicate, both explicit.
      await nature.selectOption("WATER");
      drawer = await openSaved();
      await menu(drawer, "Fire Natsu", "Update from current");
      await page
        .getByRole("alertdialog", { name: "Update “Fire Natsu”?" })
        .getByRole("button", { name: "Update" })
        .click();
      await expect(
        page.getByText("Updated “Fire Natsu” from the current Ninja Build."),
      ).toBeVisible();
      await menu(drawer, "Fire Natsu", "Duplicate");
      await page
        .getByRole("dialog", { name: "Duplicate saved Ninja" })
        .getByRole("button", { name: "Duplicate" })
        .click();
      await expect(
        page.getByText("Duplicated as “Fire Natsu (copy)”."),
      ).toBeVisible();
      await page.keyboard.press("Escape");

      // The standalone builders and their Saved Loadouts were never involved.
      await goTo("Equipment Builder");
      await expect(page.getByText("0 / 6 equipped").first()).toBeVisible();
      await goTo("Accessory Builder");
      await expect(page.getByText("0 / 8 equipped").first()).toBeVisible();

      const { DatabaseSync } = await import("node:sqlite");
      const readUser = () => {
        const db = new DatabaseSync(join(data, "user-data.sqlite"));
        const count = (table) =>
          db.prepare(`SELECT count(*) AS n FROM ${table}`).get().n;
        const result = {
          builds: db
            .prepare(
              "SELECT name, character_id, nature, awakening_stage FROM saved_ninja_builds ORDER BY id",
            )
            .all()
            .map((r) => ({ ...r })),
          equipmentSlots: count("saved_ninja_build_equipment_slots"),
          accessorySlots: count("saved_ninja_build_accessory_slots"),
          loadouts:
            count("saved_equipment_loadouts") +
            count("saved_accessory_loadouts"),
          history: db
            .prepare("SELECT version FROM user_migrations ORDER BY version")
            .all()
            .map((r) => r.version),
        };
        db.close();
        return result;
      };
      assert.deepEqual(app.errors, []);
      await app.close();
      let stored = readUser();
      assert.deepEqual(stored.builds, [
        {
          name: "Fire Natsu",
          character_id: "ninja:natsu_dragneel",
          nature: "WATER",
          awakening_stage: "AW2",
        },
        {
          name: "Fire Natsu (copy)",
          character_id: "ninja:natsu_dragneel",
          nature: "WATER",
          awakening_stage: "AW2",
        },
      ]);
      assert.equal(stored.equipmentSlots, 4, "two pieces per saved build");
      assert.equal(stored.accessorySlots, 4);
      assert.equal(stored.loadouts, 0, "no Saved Loadout was created");
      // The user-data migrations applied so far: 001 Saved Loadouts ... 005 Collections.
      assert.deepEqual(stored.history, [1, 2, 3, 4, 5]);
      // The catalogue is exactly as it was: a saved Ninja is user data, not a definition.
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );

      // A restart: the session draft is gone, the saved Ninjas are not.
      app = await start(data, "M6-1-save-ninja-reopened");
      page = app.page;
      bind();
      await goTo("Ninja Builder");
      await expect(
        page.getByRole("heading", { name: "No Ninja selected" }),
      ).toBeVisible();
      drawer = await openSaved();
      await expect(drawer.getByRole("article")).toHaveCount(2);
      await drawer
        .getByRole("button", { name: "Load Fire Natsu", exact: true })
        .click();
      // No Ninja was selected, so nothing needed to be replaced.
      await expect(
        card.getByRole("heading", { name: "Natsu Dragneel" }),
      ).toBeVisible();
      await expect(nature).toHaveValue("WATER");
      await expect(awakening).toHaveValue("AW2");
      await expect(equipmentTab).toContainText("2/6");
      await expect(accessoriesTab).toContainText("2/8");
      await expect(stageOf(page, "Weapon")).toHaveValue("R2");
      await accessoriesTab.click();
      await expect(
        page.getByRole("group", { name: "Force pair", exact: true }),
      ).toContainText("Active · Senju");
      await expect(
        page.getByRole("region", { name: "Build issues" }),
      ).toHaveCount(0);
      // Delete the copy; the original stays.
      drawer = await openSaved();
      await menu(drawer, "Fire Natsu (copy)", "Delete");
      await page
        .getByRole("alertdialog", { name: "Delete “Fire Natsu (copy)”?" })
        .getByRole("button", { name: "Delete" })
        .click();
      await expect(
        page.getByText("Deleted “Fire Natsu (copy)”."),
      ).toBeVisible();
      await expect(drawer.getByRole("article")).toHaveCount(1);
      assert.deepEqual(app.errors, []);
      await app.close();
      stored = readUser();
      assert.deepEqual(
        stored.builds.map((b) => b.name),
        ["Fire Natsu"],
      );
      assert.equal(stored.equipmentSlots, 2);
      assert.equal(stored.accessorySlots, 2, "deleting removes its slots too");
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
    } finally {
      // The last run was already closed to read its database; closing twice only has to be safe.
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: the Ninja selector's Advanced Filters search static effects by target and own stats, combined with the simple filters, without writing anything",
  { timeout: 300_000 },
  async () => {
    const data = join(suite, "ninja-filters");
    const app = await start(data, "M7-ninja-filters");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      await page
        .locator("aside")
        .getByRole("button", { name: "Ninja Builder", exact: true })
        .click();
      await page
        .getByRole("button", { name: "Select Ninja", exact: true })
        .click();
      const drawer = page.getByRole("dialog", { name: "Select a Ninja" });
      const listed = async () =>
        (
          await drawer
            .getByRole("button", { name: /^Select / })
            .evaluateAll((buttons) =>
              buttons.map((b) => b.getAttribute("aria-label").slice(7)),
            )
        ).sort();
      await expect(drawer.getByText("4 results")).toBeVisible();

      // The section is collapsed and the simple filters are untouched.
      await expect(drawer.getByLabel("Role")).toBeVisible();
      await drawer.getByText("Advanced filters", { exact: true }).click();
      await drawer.getByRole("button", { name: "Add static effect" }).click();

      // Self | Control Resistance | >= | 50%: Rust answers from the real catalogue.
      const row = (n) =>
        drawer.getByRole("group", { name: `Static effect ${n}`, exact: true });
      await row(1).getByLabel("Target 1").selectOption("SELF");
      await row(1).getByLabel("Stat 1").selectOption("stat:control_resistance");
      await row(1).getByLabel("Value 1").fill("50");
      const apply = drawer.getByRole("button", { name: "Apply filters" });
      // Apply collapses the editor so the answer is in view; the summary reopens it.
      const edit = () =>
        drawer.getByRole("button", { name: "Edit filters" }).click();
      await apply.click();
      await expect(apply).toBeHidden();
      await expect(drawer.getByText("2 results")).toBeVisible();
      assert.deepEqual(await listed(), ["Otsutsuki Jigen", "Shodai Hokage"]);
      await expect(
        drawer.getByRole("button", { name: "Select Otsutsuki Jigen" }),
      ).toContainText("Self · CC Resistance +55%");

      // The same stat for ALL allies is a different question: only Natsu gives 25% to everyone.
      await edit();
      await row(1).getByLabel("Target 1").selectOption("ALLY");
      await row(1).getByLabel("Value 1").fill("25");
      await apply.click();
      await expect(drawer.getByText("1 results")).toBeVisible();
      assert.deepEqual(await listed(), ["Natsu Dragneel"]);

      // Enemies are reduced: "Reduce Attack by at least 30%" is LTE -30 for Rust. Every awakening
      // is searched on its own.
      await edit();
      await row(1).getByLabel("Target 1").selectOption("ENEMY");
      await row(1).getByLabel("Stat 1").selectOption("stat:attack");
      await row(1).getByLabel("Value 1").fill("30");
      await apply.click();
      await expect(drawer.getByText("4 results")).toBeVisible();
      await expect(
        drawer.getByRole("button", { name: "Select Natsu Dragneel" }),
      ).toContainText("Awakening 2: All enemies · Attack -30%");
      // Natsu only reaches -30% at Awakening 2 (the group is replaced, not added).
      await edit();
      await drawer.getByLabel("Awakening", { exact: true }).selectOption("AW1");
      await apply.click();
      await expect(drawer.getByText("3 results")).toBeVisible();
      assert.deepEqual(await listed(), [
        "Kamado Nezuko",
        "Otsutsuki Jigen",
        "Shodai Hokage",
      ]);

      // Own stats and effects together, then the simple filters on top of the answer.
      await edit();
      await drawer.getByRole("button", { name: "Add own stat" }).click();
      await page.screenshot({ path: join(suite, "M7-selector-editor.png") });
      const own = drawer.getByRole("group", {
        name: "Own stat 1",
        exact: true,
      });
      await own.getByLabel("Attribute 1").selectOption("POWER");
      await own.getByLabel("Measure 1").selectOption("VALUE");
      await own.getByLabel("Value 1").fill("450000");
      await apply.click();
      await expect(drawer.getByText("1 results")).toBeVisible();
      assert.deepEqual(await listed(), ["Shodai Hokage"]);
      await edit();
      await drawer.getByLabel("Match", { exact: true }).selectOption("ANY");
      await apply.click();
      await expect(drawer.getByText("3 results")).toBeVisible();
      await drawer.getByLabel("Role").selectOption("SUPPORT");
      assert.deepEqual(await listed(), ["Kamado Nezuko"]);
      await drawer.getByLabel("Role").selectOption("");

      // A chip removes its criterion; the page reflects what is left.
      const summary = drawer.getByRole("region", {
        name: "Applied advanced filters",
      });
      await expect(summary).toContainText("3 Ninjas match");
      await page.screenshot({ path: join(suite, "M7-selector-advanced.png") });
      await summary
        .getByRole("button", { name: /^Remove filter Power/ })
        .click();
      await expect(drawer.getByText("3 results")).toBeVisible();

      // Choosing from the filtered list sets the Ninja of the build as usual.
      await drawer
        .getByRole("button", { name: "Select Kamado Nezuko", exact: true })
        .click();
      await expect(drawer).toHaveCount(0);
      await expect(
        page
          .getByRole("region", { name: "Selected Ninja", exact: true })
          .getByRole("heading", { name: "Kamado Nezuko" }),
      ).toBeVisible();

      // Reopening the selector starts clean, and nothing was written to the catalogue.
      await page
        .getByRole("button", { name: "Change Ninja", exact: true })
        .click();
      await expect(
        page
          .getByRole("dialog", { name: "Select a Ninja" })
          .getByText("4 results"),
      ).toBeVisible();
      await page.keyboard.press("Escape");
      assert.deepEqual(app.errors, []);
      await app.close();
      const catalogueAfter = await readFile(join(data, "catalogue.sqlite"));
      assert.ok(catalogueBefore.equals(catalogueAfter));
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

// ---- M8: Equipment Generator (whole-catalogue pool, exact search, three result levels) ----
test(
  "real desktop: the Equipment Generator groups loadouts into structural combinations, stage profiles and concrete variants, filters by composition, opens the chosen variant in the Equipment Builder with the same six selections and saves one as a Saved Loadout without touching the catalogue",
  { timeout: 300_000 },
  async () => {
    const data = join(suite, "equipment-generator");
    const app = await start(data, "M8-equipment-generator");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      const nav = page.locator("aside");
      await nav
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await expect(page.getByTestId("pool-scope")).toContainText(
        "the whole catalogue — 56 pieces",
      );
      await expect(page.getByTestId("pool-scope")).toContainText(
        "352,947 possible loadouts",
      );
      // The compositions are derived from the three sets of the pool.
      const composition = page.getByRole("group", {
        name: "Composition",
        exact: true,
      });
      // Only the standard compositions are on screen and selected; the rest wait under Advanced.
      const standardCompositions = ["6", "4 + 2", "2 + 2 + 2"];
      const advancedCompositions = ["5 + 1", "4 + 1 + 1", "3 + 3", "3 + 2 + 1"];
      const advancedToggle = composition.getByRole("button", {
        name: /Advanced compositions/,
      });
      await expect(composition.getByRole("checkbox")).toHaveCount(4);
      await expect(
        composition.getByRole("checkbox", { name: "Standard compositions" }),
      ).toBeChecked();
      await composition.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M9-1-compositions.png") });
      await advancedToggle.click();
      await expect(composition.getByRole("checkbox")).toHaveCount(8);
      await expect(
        composition.getByText(
          "Additional compositions can greatly increase the search space and search time.",
        ),
      ).toBeVisible();
      await page.screenshot({
        path: join(suite, "M9-1-compositions-advanced.png"),
      });
      // Chooses exactly these compositions, whichever section they live in.
      const chooseCompositions = async (wanted) => {
        if ((await advancedToggle.getAttribute("aria-expanded")) !== "true")
          await advancedToggle.click();
        for (const label of [...standardCompositions, ...advancedCompositions])
          await composition
            .getByRole("checkbox", { name: label, exact: true })
            .setChecked(wanted.includes(label));
      };
      // The whole pool, as every composition used to be searched before the standard ones.
      const everyComposition = [
        ...standardCompositions,
        ...advancedCompositions,
      ];
      await chooseCompositions(everyComposition);

      // Attack% >= 40 and Damage rate% >= 30: 49,359 concrete loadouts that Rust groups into 41
      // stage profiles of only 8 structural combinations.
      await page.getByLabel("Stat 1").selectOption("stat:attack");
      await page.getByLabel("Comparator 1").selectOption("GTE");
      await page.getByLabel("Value 1").fill("40");
      await page.getByRole("button", { name: "Add criterion" }).click();
      await page.getByLabel("Stat 2").selectOption("stat:damage_rate");
      await page.getByLabel("Comparator 2").selectOption("GTE");
      await page.getByLabel("Value 2").fill("30");
      await page.getByRole("button", { name: "Generate combinations" }).click();
      const cards = page.getByRole("listitem", { name: /^Combination \d+$/ });
      await expect(cards).toHaveCount(8);
      await expect(
        page.getByText("The whole pool was searched."),
      ).toBeVisible();
      await expect(page.getByTestId("result-counts")).toContainText(
        "8 Structural Combinations",
      );
      await expect(page.getByTestId("page-counts")).toHaveText(
        "On this page: 41 stage profiles · 49,359 concrete variants",
      );
      const titles = await cards.evaluateAll((items) =>
        items.map((item) => item.getAttribute("aria-label")),
      );
      assert.equal(new Set(titles).size, 8);
      // Five structures appear, none of them hidden by the frontend, and a combination is one
      // structure: each appears once under its sets, whatever stages its profiles use.
      const structures = await cards.evaluateAll((items) => [
        ...new Set(
          items.map((item) => item.querySelector(".composition").textContent),
        ),
      ]);
      assert.deepEqual(structures.sort(), [
        "2 + 2 + 2",
        "3 + 2 + 1",
        "3 + 3",
        "4 + 2",
        "6",
      ]);
      const sets = await cards.evaluateAll((items) =>
        items.map(
          (item) => item.querySelector(".combination-sets").textContent,
        ),
      );
      assert.equal(new Set(sets).size, 8);
      // Listed by the query's criteria in the order defined: the best (Attack, Damage Rate) any
      // profile of a combination reaches is 50/30, 42/35, 40/50 and then a tie at 40/30 for the
      // rest, which a fixed key (set ids, then pieces) settles: neither stages nor the number of
      // profiles or variants order combinations.
      assert.deepEqual(sets, [
        "Iron Will ×2 · Izanami ×2 · Yin-Yang ×2",
        "Izanami ×6",
        "Yin-Yang ×6",
        "Yin-Yang ×3 · Izanami ×2 · Iron Will ×1",
        "Izanami ×3 · Yin-Yang ×2 · Iron Will ×1",
        "Yin-Yang ×4 · Izanami ×2",
        "Izanami ×3 · Yin-Yang ×3",
        "Izanami ×4 · Yin-Yang ×2",
      ]);
      await expect(page.getByTestId("combinations-order")).toContainText(
        "stages and reincarnations never order combinations",
      );
      await page.getByTestId("combinations-order").scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M8-generator-ordering.png") });
      // Nothing concrete is on screen until the user goes deeper.
      await expect(page.locator(".generated-slots li")).toHaveCount(0);
      await expect(page.locator(".stage-profile")).toHaveCount(0);

      // The composition filter is part of the search: only 2 + 2 + 2, from the first page.
      await chooseCompositions(["2 + 2 + 2"]);
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(cards).toHaveCount(1);
      await expect(page.getByTestId("result-counts")).toContainText(
        "1 Structural Combination",
      );
      await expect(page.getByTestId("page-counts")).toHaveText(
        "On this page: 6 stage profiles · 9,720 concrete variants",
      );
      const only = await cards.evaluateAll((items) =>
        items.map((item) => item.querySelector(".composition").textContent),
      );
      assert.deepEqual(only, ["2 + 2 + 2"]);
      // Several at once.
      await chooseCompositions(["2 + 2 + 2", "6"]);
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(
        page.getByText("The whole pool was searched."),
      ).toBeVisible();
      const both = await cards.evaluateAll((items) => [
        ...new Set(
          items.map((item) => item.querySelector(".composition").textContent),
        ),
      ]);
      assert.deepEqual(both.sort(), ["2 + 2 + 2", "6"]);
      await chooseCompositions(["2 + 2 + 2"]);
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(cards).toHaveCount(1);
      await expect(page.getByTestId("result-counts")).toContainText(
        "1 Structural Combination",
      );
      await expect(page.getByTestId("page-counts")).toHaveText(
        "On this page: 6 stage profiles · 9,720 concrete variants",
      );

      // Level 1: the structural combination.
      const first = cards.first();
      await expect(first).toContainText("2 + 2 + 2");
      await expect(first.getByTestId("combination-counts")).toHaveText(
        "6 stage profiles · 9,720 concrete variants",
      );
      await first.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M8-generator-results.png") });

      // Level 2: its stage profiles, each with its effective bonuses and totals.
      await first.getByRole("button", { name: "Show stage profiles" }).click();
      const profiles = first.getByRole("listitem", {
        name: /^Stage profile \d+$/,
      });
      await expect(profiles).toHaveCount(1);
      await expect(profiles.first()).toHaveAccessibleName("Stage profile 1");
      await expect(first.getByTestId("first-profile-criteria")).toHaveCount(0);
      await expect(first.getByTestId("compact-structure")).toContainText(
        "Iron Will ×2",
      );
      const profilePager = first
        .getByRole("navigation", { name: "Stage profile navigation" })
        .first();
      await expect(
        profilePager.getByRole("button", { name: "Previous profile" }),
      ).toBeDisabled();
      const counts = [],
        identities = [],
        effective = [];
      for (let i = 0; i < 6; i++) {
        await expect(profiles).toHaveCount(1);
        await expect(profilePager).toContainText(`Profile ${i + 1} of 6`);
        counts.push(
          Number(
            (
              await profiles
                .first()
                .getByTestId("profile-variants")
                .textContent()
            ).replace(/[^\d]/g, ""),
          ),
        );
        identities.push(
          await profiles
            .first()
            .evaluate(
              (item) =>
                item.querySelector(".generated-bonuses").textContent +
                "|" +
                item.querySelector(".generated-criteria").textContent,
            ),
        );
        effective.push(
          await profiles
            .first()
            .locator(".generated-bonuses li")
            .evaluateAll((items) =>
              items.map((li) => li.textContent.replace(/^.*·\s*/, "")),
            ),
        );
        if (i < 5)
          await profilePager
            .getByRole("button", { name: "Next profile" })
            .click();
      }
      assert.equal(
        counts.reduce((sum, n) => sum + n, 0),
        9720,
      );
      assert.equal(new Set(identities).size, 6);
      await expect(
        profilePager.getByRole("button", { name: "Next profile" }),
      ).toBeDisabled();
      // Attack 50 and Damage Rate 30 in all six, so the query cannot tell them apart and the most
      // advanced effective stages list first: every bonus at R2 is Profile 1 (270 variants) and
      // the one with only Yin-Yang at R2 is the last (4,050).
      assert.deepEqual(counts, [270, 810, 810, 1350, 2430, 4050]);
      assert.deepEqual(effective[0].sort(), ["R2", "R2", "R2"]);
      assert.deepEqual(effective[5].sort(), ["BASE", "BASE", "R2"]);
      await expect(first.getByTestId("profiles-order")).toContainText(
        "Ordered by your criteria; ties use progression",
      );
      await page.setViewportSize({ width: 1280, height: 900 });
      await first.scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M9-1-equipment-compact-wide.png"),
      });
      await page.setViewportSize({ width: 760, height: 900 });
      await page.screenshot({
        path: join(suite, "M9-1-equipment-compact-narrow.png"),
      });
      await page.setViewportSize({ width: 1280, height: 900 });
      // Still nothing concrete.
      await expect(first.locator(".generated-slots li")).toHaveCount(0);
      await profiles.first().scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M8-generator-profiles.png") });

      // Level 3: the concrete variants of one profile, four per page, in Rust's listing order.
      const profile = profiles.first();
      await profile
        .getByRole("button", { name: "Show concrete variants" })
        .click();
      const rows = profile.getByRole("listitem", { name: /^Variant \d+$/ });
      await expect(rows).toHaveCount(4);
      await expect(profile.getByTestId("variants-range")).toHaveText(
        "Showing 1–4 of 4,050",
      );
      const pagesNav = profile.getByRole("navigation", {
        name: "Concrete variants pages",
      });
      await expect(pagesNav).toContainText("Page 1 of 1,013");
      await expect(
        page.getByRole("button", { name: /Load more variants/ }),
      ).toHaveCount(0);
      // Ordered by stage advancement (nothing in the query separates them): the first variant has
      // the most pieces at the highest stage the profile allows (four at R2 here).
      const stagesOf = (row) =>
        row
          .locator(".generated-slots li .tag")
          .evaluateAll((tags) => tags.map((tag) => tag.textContent));
      const ranks = (stages) =>
        stages
          .map((stage) => (stage === "BASE" ? 0 : Number(stage.slice(1))))
          .sort((a, b) => b - a);
      const firstPage = [];
      for (let i = 0; i < 4; i++)
        firstPage.push(ranks(await stagesOf(rows.nth(i))));
      assert.deepEqual(firstPage[0], [2, 2, 2, 2, 0, 0]);
      const atLeastAsAdvanced = (a, b) => {
        for (let i = 0; i < a.length; i++)
          if (a[i] !== b[i]) return a[i] > b[i];
        return true;
      };
      for (let i = 1; i < 4; i++)
        assert.ok(
          atLeastAsAdvanced(firstPage[i - 1], firstPage[i]),
          `variant ${i} lists before a more advanced variant`,
        );
      await profile.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M8-generator-variants.png") });

      // Contextual preview of a piece, for exactly this variant (hover, as in the builder).
      const weapon = rows
        .first()
        .getByRole("button", {
          name: /^Variant 1: .* — contextual preview$/,
        })
        .first();
      await weapon.hover();
      const preview = page.locator(".item-popover.builder-preview");
      await expect(preview).toBeVisible();
      await expect(preview).toContainText("Piece contribution");
      await expect(
        preview.getByRole("region", { name: "2-piece bonus" }),
      ).toHaveClass(/state-active/);
      await expect(
        preview.getByRole("region", { name: "4-piece bonus" }),
      ).toHaveClass(/state-incomplete/);
      await expect(
        preview.getByRole("region", { name: "6-piece bonus" }),
      ).toHaveClass(/state-incomplete/);
      await expect(preview).toContainText("/6");
      await page.screenshot({ path: join(suite, "M8-generator-preview.png") });
      await page.keyboard.press("Escape");
      await expect(preview).toHaveCount(0);

      // Next replaces the four rows; Last goes to the end without a button per page.
      await pagesNav.getByRole("button", { name: "Next" }).click();
      await expect(profile.getByTestId("variants-range")).toHaveText(
        "Showing 5–8 of 4,050",
      );
      await expect(rows).toHaveCount(4);
      await expect(rows.first()).toHaveAccessibleName("Variant 5");
      await pagesNav.scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "M8-generator-pagination.png"),
      });
      await expect(pagesNav.getByRole("button")).toHaveCount(4);
      await pagesNav.getByRole("button", { name: "Last" }).click();
      await expect(profile.getByTestId("variants-range")).toHaveText(
        "Showing 4,049–4,050 of 4,050",
      );
      await expect(pagesNav).toContainText("Page 1,013 of 1,013");
      await expect(rows).toHaveCount(2);
      await pagesNav.getByRole("button", { name: "First" }).click();
      await expect(pagesNav).toContainText("Page 1 of 1,013");
      await pagesNav.getByRole("button", { name: "Next" }).click();
      await expect(rows.first()).toHaveAccessibleName("Variant 5");

      // Open variant 6 (page 2) in the Equipment Builder: exactly its six pieces.
      const variant = rows.nth(1);
      await expect(variant).toHaveAccessibleName("Variant 6");
      const shown = await variant
        .locator(".generated-slots li")
        .evaluateAll((items) =>
          items.map((item) => ({
            name: item.querySelector("b").textContent,
            set: item
              .querySelector("small")
              .firstChild.textContent.replace(/·\s*$/, "")
              .trim(),
            stage: item.querySelector(".tag").textContent,
          })),
        );
      assert.equal(shown.length, 6);
      await variant
        .getByRole("button", { name: "Open variant 6 in Equipment Builder" })
        .click();
      await expect(
        page.getByRole("heading", { name: "Equipment Builder", level: 1 }),
      ).toBeVisible();
      await expect(page.getByText("6 / 6 equipped")).toBeVisible();
      const slotNames = [
        "Weapon",
        "Armor",
        "Headband",
        "Cloak",
        "Boots",
        "Belt",
      ];
      for (const [index, slot] of slotNames.entries()) {
        const group = page.getByRole("group", { name: slot, exact: true });
        await expect(group.locator("strong")).toHaveText(
          `${shown[index].set} ${shown[index].name}`,
        );
        await expect(
          group.getByRole("combobox", { name: `${slot} stage`, exact: true }),
        ).toHaveValue(shown[index].stage);
      }
      await page.screenshot({ path: join(suite, "M8-opened-in-builder.png") });

      // The search is still there after the round trip, with the combination and the profile
      // open and on the same page of variants (a session draft, no live link).
      await nav
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await expect(cards).toHaveCount(1);
      const back = cards
        .first()
        .getByRole("listitem", { name: /^Stage profile \d+$/ })
        .first();
      await expect(back.getByTestId("variants-range")).toHaveText(
        "Showing 5–8 of 4,050",
      );
      await expect(
        back.getByRole("listitem", { name: /^Variant \d+$/ }),
      ).toHaveCount(4);

      // Save as Loadout through the existing Saved Loadouts, from the second stage profile.
      // Replace the inspected profile, preserving its independent variant page.
      const returnedPager = cards
        .first()
        .getByRole("navigation", { name: "Stage profile navigation" })
        .first();
      for (let i = 0; i < 4; i++)
        await returnedPager
          .getByRole("button", { name: "Previous profile" })
          .click();
      await expect(returnedPager).toContainText("Profile 2 of 6");
      const second = profiles.first();
      await second
        .getByRole("button", { name: "Show concrete variants" })
        .click();
      await expect(
        second.getByRole("navigation", { name: "Concrete variants pages" }),
      ).toContainText("Page 1 of");
      await second
        .getByRole("button", { name: "Save variant 1 as Loadout" })
        .click();
      const dialog = page.getByRole("dialog", { name: "Save current loadout" });
      await dialog.getByRole("textbox").fill("M8 combination");
      await dialog.getByRole("button", { name: "Save", exact: true }).click();
      await expect(
        second.getByText("Saved “M8 combination” to Saved Loadouts."),
      ).toBeVisible();
      await nav
        .getByRole("button", { name: "Equipment Builder", exact: true })
        .click();
      const drawer = await openSaved(page, "Saved Equipment Loadouts");
      const card = savedCard(drawer, "M8 combination");
      await expect(card).toContainText("Complete");
      await page.keyboard.press("Escape");

      // Structural pages replace one another over the same Rust cursor contract (20/page).
      await nav
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await chooseCompositions(everyComposition);
      await page.getByLabel("Value 1").fill("0");
      await page.getByLabel("Value 2").fill("0");
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(cards).toHaveCount(20);
      const structuralPager = page
        .getByRole("navigation", { name: "Structural combinations pages" })
        .first();
      // The ranking is made once: its two pages are known from the first answer.
      await expect(structuralPager).toContainText("Page 1 of 2");
      await expect(
        structuralPager.getByRole("button", { name: "Previous", exact: true }),
      ).toBeDisabled();
      await expect(
        page.getByRole("button", { name: "Load more", exact: true }),
      ).toHaveCount(0);
      await cards
        .first()
        .getByRole("button", { name: "Show stage profiles" })
        .click();
      await expect(
        cards
          .first()
          .getByRole("listitem", { name: "Stage profile 1", exact: true }),
      ).toHaveCount(1);
      await structuralPager
        .getByRole("button", { name: "Next", exact: true })
        .click();
      await expect(cards).toHaveCount(1);
      await expect(cards.first()).toHaveAccessibleName("Combination 21");
      await expect(structuralPager).toContainText("Page 2 of 2");
      await expect(
        structuralPager.getByRole("button", { name: "Next", exact: true }),
      ).toBeDisabled();
      await structuralPager
        .getByRole("button", { name: "Previous", exact: true })
        .click();
      await expect(cards).toHaveCount(20);
      await expect(cards.first()).toHaveAccessibleName("Combination 1");
      await expect(
        cards
          .first()
          .getByRole("listitem", { name: "Stage profile 1", exact: true }),
      ).toHaveCount(1);
      await cards
        .first()
        .getByRole("button", { name: "Hide stage profiles" })
        .click();
      await expect(
        cards.first().getByTestId("first-profile-criteria"),
      ).toBeVisible();
      await page.screenshot({
        path: join(suite, "M9-1-equipment-structural-pages.png"),
      });

      // A criterion nobody reaches is an honest empty answer, not an error.
      await nav
        .getByRole("button", { name: "Equipment Generator", exact: true })
        .click();
      await page.getByLabel("Value 1").fill("60");
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(
        page.getByText("No combination of the pool satisfies these criteria."),
      ).toBeVisible();
      await expect(cards).toHaveCount(0);

      assert.deepEqual(app.errors, []);
      await app.close();
      // Nothing was written to the catalogue: only the explicit save reached user data.
      const catalogueAfter = await readFile(join(data, "catalogue.sqlite"));
      assert.ok(catalogueBefore.equals(catalogueAfter));
      const { DatabaseSync } = await import("node:sqlite");
      const db = new DatabaseSync(join(data, "user-data.sqlite"));
      assert.equal(
        db.prepare("SELECT COUNT(*) AS n FROM saved_equipment_loadouts").get()
          .n,
        1,
      );
      db.close();
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

// ---- M9: Accessory Generator (whole-catalogue pool, exact search, four active pairs) ----
test(
  "real desktop: the Accessory Generator lists structural combinations by the set of each pair, shows Full Set and stage profiles, pages concrete variants six at a time, opens one in the Accessory Builder with the same eight selections and saves one as a Saved Accessory Loadout without touching the catalogue",
  { timeout: 300_000 },
  async () => {
    const data = join(suite, "accessory-generator");
    const app = await start(data, "M9-accessory-generator");
    try {
      const page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      const nav = page.locator("aside");
      await nav
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await expect(page.getByTestId("pool-scope")).toContainText(
        "the whole catalogue — 40 pieces of 4 sets",
      );
      await expect(page.getByTestId("pool-scope")).toContainText(
        "390,625 possible loadouts",
      );
      // Nothing about mixed pairs is offered; the source and the relevance are visible choices.
      await expect(page.getByText(/Active pairs only/)).toBeVisible();
      await expect(
        page.getByRole("radio", { name: /Set bonuses/ }),
      ).toBeChecked();
      await expect(
        page.getByRole("radio", { name: /Any valid combination/ }),
      ).toBeChecked();

      // The native radios have compact clickable labels and accessible descriptions.
      const settings = page.getByRole("region", { name: "Search settings" });
      await page.setViewportSize({ width: 1280, height: 900 });
      const cardColumns = () =>
        settings.locator(".generator-choice").evaluateAll((groups) =>
          groups.map((g) => {
            const cards = [...g.querySelectorAll(".generator-choice-option")];
            return cards[0].getBoundingClientRect().top ===
              cards[1].getBoundingClientRect().top
              ? 2
              : 1;
          }),
        );
      assert.deepEqual(await cardColumns(), [2, 2]);
      await page.screenshot({
        path: join(suite, "M9-search-settings-wide.png"),
      });
      await settings
        .getByText("Piece stats + active Pair bonuses + active Full Set bonus.")
        .click();
      await expect(
        settings.getByRole("radio", { name: "Total accessory contribution" }),
      ).toBeChecked();
      await expect(
        settings.getByRole("radio", { name: "Any valid combination" }),
      ).toBeChecked();
      await settings
        .getByRole("radio", { name: "Set bonuses", exact: true })
        .focus();
      await page.keyboard.press("Space");
      await expect(
        settings.getByRole("radio", { name: "Set bonuses", exact: true }),
      ).toBeChecked();
      await page.setViewportSize({ width: 760, height: 900 });
      assert.deepEqual(await cardColumns(), [1, 1]);
      await page.screenshot({
        path: join(suite, "M9-search-settings-narrow.png"),
      });
      await page.setViewportSize({ width: 1280, height: 900 });

      // Control resistance >= 120 from the set bonuses: only Izanami's Chakra and Power pairs
      // reach 30, together with Guren, Izanami or Senju on Force and Agility.
      await page.getByLabel("Stat 1").selectOption("stat:control_resistance");
      await page.getByLabel("Comparator 1").selectOption("GTE");
      await page.getByLabel("Value 1").fill("120");
      await page.getByRole("button", { name: "Generate combinations" }).click();
      const cards = page.getByRole("listitem", { name: /^Combination \d+$/ });
      await expect(cards).toHaveCount(9);
      const criteriaSummaries = cards.getByRole("group", {
        name: "Criteria · Profile 1",
      });
      await expect(criteriaSummaries).toHaveCount(9);
      for (const summary of await criteriaSummaries.all()) {
        await expect(summary.locator("li")).toHaveCount(1);
        await expect(summary).toContainText("CC Resistance");
        await expect(summary).toContainText(">= 120%");
      }
      await expect(
        page.getByText("The whole pool was searched."),
      ).toBeVisible();
      await expect(page.getByTestId("result-counts")).toContainText(
        "9 Structural Combinations",
      );
      await expect(page.getByTestId("combinations-range")).toHaveText(
        "Showing 1–9 of 9",
      );
      await expect(page.getByTestId("page-counts")).toHaveText(
        "On this page: 64 stage profiles · 576 concrete variants",
      );
      await expect(page.getByTestId("combinations-order")).toContainText(
        "stages never order combinations",
      );
      // A combination is the set of each of the four pairs, in the order of the families.
      const structures = await cards.evaluateAll((items) =>
        items.map((item) =>
          [...item.querySelectorAll(".pair-set")].map((li) =>
            [
              li.querySelector(".pair-family").textContent,
              li.querySelector("b").textContent,
            ].join(":"),
          ),
        ),
      );
      assert.equal(new Set(structures.map((s) => s.join("|"))).size, 9);
      for (const s of structures) {
        assert.deepEqual(
          s.map((x) => x.split(":")[0]),
          ["Force", "Chakra", "Agility", "Power"],
        );
        assert.equal(s[1], "Chakra:Izanami");
        assert.equal(s[3], "Power:Izanami");
      }
      // Izanami on all four pairs is the one that can carry the Full Set bonus.
      const izanami = cards.filter({
        has: page.locator(".full-set-badge"),
      });
      await expect(izanami).toHaveCount(1);
      await expect(izanami.locator(".pair-set b")).toHaveText([
        "Izanami",
        "Izanami",
        "Izanami",
        "Izanami",
      ]);
      const firstProfileTotal = await izanami
        .getByTestId("first-profile-criteria")
        .locator("strong")
        .textContent();
      await izanami.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M9-generator-results.png") });

      // Level 2 replaces one profile at a time; the structural header compacts while open.
      await izanami
        .getByRole("button", { name: "Show stage profiles" })
        .click();
      await expect(izanami.locator(".pair-sets")).toHaveCount(0);
      await expect(izanami.getByTestId("compact-structure")).toHaveText(
        "Izanami ×4 pairs",
      );
      const profiles = izanami.getByRole("listitem", {
        name: /^Stage profile \d+$/,
      });
      const profilePager = izanami.getByRole("navigation", {
        name: "Stage profile navigation",
      });
      await expect(profiles).toHaveCount(1);
      await expect(profiles).toHaveAccessibleName("Stage profile 1");
      await expect(izanami.getByTestId("first-profile-criteria")).toHaveCount(
        0,
      );
      await expect(profiles.locator(".generated-criteria strong")).toHaveText(
        firstProfileTotal,
      );
      await expect(profilePager).toHaveCount(2);
      await expect(profilePager.first()).toContainText("Profile 1 of 16");
      await expect(
        profilePager.first().getByRole("button", { name: "Previous profile" }),
      ).toBeDisabled();
      const chips = await profiles
        .locator(".generated-bonuses li")
        .allTextContents();
      assert.equal(chips.length, 5);
      assert.ok(chips[4].startsWith("Full Set · Izanami"));
      await profiles.scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M9-generator-profiles.png") });

      // Confirmed singletons are visible immediately and remain collapsible; their preview
      // travels in the representative DTO (no profile-variants IPC request).
      const single = profiles
        .filter({
          has: page
            .locator('[data-testid="profile-variants"]')
            .filter({ hasText: /^1 concrete variant$/ }),
        })
        .first();
      const singleRows = single.getByRole("listitem", {
        name: "Variant 1",
        exact: true,
      });
      await expect(singleRows).toHaveCount(1);
      await single
        .getByRole("button", { name: "Hide variant", exact: true })
        .click();
      await expect(singleRows).toHaveCount(0);
      await single
        .getByRole("button", { name: "Show variant", exact: true })
        .click();
      await expect(singleRows).toHaveCount(1);
      await singleRows
        .getByRole("button", { name: /contextual preview$/ })
        .first()
        .hover();
      await expect(page.locator(".item-popover.builder-preview")).toBeVisible();
      await page.keyboard.press("Escape");

      // Rust lists the all-BASE profile last. Each bottom-pager click replaces the profile
      // without requiring the app to reposition the viewport.
      for (let n = 2; n <= 16; n++) {
        await profilePager
          .last()
          .getByRole("button", { name: "Next profile" })
          .click();
        await expect(profiles).toHaveCount(1);
        await expect(profiles).toHaveAccessibleName(`Stage profile ${n}`);
      }
      await expect(
        profilePager.last().getByRole("button", { name: "Next profile" }),
      ).toBeDisabled();
      await expect(profiles.getByTestId("profile-variants")).toHaveText(
        "81 concrete variants",
      );
      await izanami
        .getByRole("button", { name: "Hide stage profiles" })
        .click();
      await expect(izanami.locator(".pair-set")).toHaveCount(4);
      await expect(
        izanami.getByTestId("first-profile-criteria").locator("strong"),
      ).toHaveText(firstProfileTotal);
      await izanami
        .getByRole("button", { name: "Show stage profiles" })
        .click();
      await expect(profiles).toHaveAccessibleName("Stage profile 16");

      // Level 3: only one physical variant is visible, backed by windows of six.
      const largest = profiles;
      await largest
        .getByRole("button", { name: "Show concrete variants" })
        .click();
      const rows = largest.getByRole("listitem", { name: /^Variant \d+$/ });
      await expect(rows).toHaveCount(1);
      await expect(largest.getByTestId("variants-range")).toHaveText(
        "Showing 1–1 of 81",
      );
      const variantPager = largest.getByRole("navigation", {
        name: "Concrete variant navigation",
      });
      await expect(variantPager).toHaveCount(2);
      await expect(variantPager.first()).toContainText("Variant 1 of 81");
      await expect(
        variantPager.first().getByRole("button", { name: "Previous variant" }),
      ).toBeDisabled();
      // Each variant shows the Accessory Builder's four pair blocks with eight exact pieces.
      await expect(rows.first().locator(".pair-block")).toHaveCount(4);
      await expect(rows.first().locator(".generated-slots li")).toHaveCount(8);
      await expect(rows.first().locator(".pair-block.active")).toHaveCount(4);
      await expect(rows.first()).toContainText("8-piece bonus");
      await rows.first().scrollIntoViewIfNeeded();
      await page.screenshot({ path: join(suite, "M9-generator-variants.png") });

      // Contextual preview of a piece, for exactly this variant (hover, as in the builder).
      await rows
        .first()
        .getByRole("button", { name: /^Variant 1: .* — contextual preview$/ })
        .first()
        .hover();
      const preview = page.locator(".item-popover.builder-preview");
      await expect(preview).toBeVisible();
      await expect(preview).toContainText("Piece contribution");
      await expect(
        preview.getByRole("region", { name: "Force pair" }),
      ).toHaveClass(/state-active/);
      await page.screenshot({ path: join(suite, "M9-generator-preview.png") });
      await page.keyboard.press("Escape");
      await expect(preview).toHaveCount(0);

      // Cross 6 -> 7 -> 13, then go backwards through cached windows to variant 8.
      for (let n = 2; n <= 13; n++) {
        await variantPager
          .last()
          .getByRole("button", { name: "Next variant" })
          .click();
        await expect(rows).toHaveCount(1);
        await expect(rows).toHaveAccessibleName(`Variant ${n}`);
      }
      for (let n = 12; n >= 8; n--) {
        await variantPager
          .first()
          .getByRole("button", { name: "Previous variant" })
          .click();
        await expect(rows).toHaveAccessibleName(`Variant ${n}`);
      }
      // Switching profiles remembers the selected variant and does not inherit its index.
      await profilePager
        .last()
        .getByRole("button", { name: "Previous profile" })
        .click();
      await expect(profiles).toHaveAccessibleName("Stage profile 15");
      await expect(
        profiles.getByRole("button", { name: "Show concrete variants" }),
      ).toBeVisible();
      await profilePager
        .first()
        .getByRole("button", { name: "Next profile" })
        .click();
      await expect(rows).toHaveAccessibleName("Variant 8");
      await page.screenshot({
        path: join(suite, "M9-inspector-navigation.png"),
      });

      // Open the visible variant 8 in the Accessory Builder: exactly its eight pieces.
      const variant = rows;
      await expect(variant).toHaveAccessibleName("Variant 8");
      const shown = await variant
        .locator(".generated-slots li")
        .evaluateAll((items) =>
          items.map((item) => ({
            name: item.querySelector("b").textContent,
            stage: item.querySelector(".tag").textContent,
          })),
        );
      assert.equal(shown.length, 8);
      await variant
        .getByRole("button", { name: "Open variant 8 in Accessory Builder" })
        .click();
      await expect(
        page.getByRole("heading", { name: "Accessory Builder", level: 1 }),
      ).toBeVisible();
      await expect(page.getByText("8 / 8 equipped").first()).toBeVisible();
      const slotNames = [
        "Headband",
        "Necklace",
        "Pendant",
        "Amulet",
        "Bangle",
        "Bracelet",
        "Gloves",
        "Ring",
      ];
      for (const slot of slotNames) {
        const group = page.getByRole("group", { name: slot, exact: true });
        const piece = shown.find((s) => s.name.endsWith(slot));
        await expect(group.locator("strong")).toHaveText(piece.name);
        await expect(
          group.getByRole("combobox", { name: `${slot} stage`, exact: true }),
        ).toHaveValue(piece.stage);
      }
      await page.screenshot({ path: join(suite, "M9-opened-in-builder.png") });

      // The search is still there after the round trip, on the same page of variants.
      await nav
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await expect(cards).toHaveCount(9);
      const back = cards
        .filter({ has: page.locator(".full-set-badge") })
        .getByRole("listitem", { name: /^Stage profile \d+$/ })
        .filter({ hasText: "81 concrete variants" })
        .first();
      await expect(back.getByTestId("variants-range")).toHaveText(
        "Showing 8–8 of 81",
      );

      // Save as Accessory Loadout through the existing Saved Loadouts.
      await back
        .getByRole("button", { name: "Save variant 8 as Accessory Loadout" })
        .click();
      const dialog = page.getByRole("dialog", { name: "Save current loadout" });
      await dialog.getByRole("textbox").fill("M9 Izanami");
      await dialog.getByRole("button", { name: "Save", exact: true }).click();
      await expect(
        back.getByText("Saved “M9 Izanami” to Saved Loadouts."),
      ).toBeVisible();
      await nav
        .getByRole("button", { name: "Accessory Builder", exact: true })
        .click();
      const drawer = await openSaved(page, "Saved Accessory Loadouts");
      await expect(savedCard(drawer, "M9 Izanami")).toContainText("Complete");
      await page.keyboard.press("Escape");

      // Multiple structure pages keep a constant global total and do not accumulate cards.
      await nav
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await page.getByLabel("Value 1").fill("30");
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(cards).toHaveCount(10);
      const combinationPages = page.getByRole("navigation", {
        name: "Structural combinations pages",
      });
      await expect(combinationPages).toHaveCount(2);
      const globalTotal = await page
        .getByTestId("result-counts")
        .locator("strong")
        .textContent();
      await expect(
        combinationPages.first().getByRole("button", { name: "Previous" }),
      ).toBeDisabled();
      const firstStructures = await cards
        .locator(".pair-sets")
        .allTextContents();
      let pageNumber = 1;
      while (
        await combinationPages
          .last()
          .getByRole("button", { name: "Next" })
          .isEnabled()
      ) {
        await combinationPages
          .last()
          .getByRole("button", { name: "Next" })
          .click();
        pageNumber++;
        await expect(combinationPages.first()).toContainText(
          `Page ${pageNumber} of`,
        );
        await expect(
          page.getByTestId("result-counts").locator("strong"),
        ).toHaveText(globalTotal);
        assert.ok((await cards.count()) <= 10);
      }
      assert.ok(pageNumber > 2);
      await expect(
        page.getByRole("button", { name: "Load more", exact: true }),
      ).toHaveCount(0);
      while (
        await combinationPages
          .first()
          .getByRole("button", { name: "Previous" })
          .isEnabled()
      ) {
        await combinationPages
          .first()
          .getByRole("button", { name: "Previous" })
          .click();
      }
      assert.deepEqual(
        await cards.locator(".pair-sets").allTextContents(),
        firstStructures,
      );
      await page.screenshot({
        path: join(suite, "M9-structure-pagination.png"),
      });

      // The total accessory contribution adds the pieces: a stat only they feed becomes available.
      await nav
        .getByRole("button", { name: "Accessory Generator", exact: true })
        .click();
      await page
        .getByRole("radio", { name: /Total accessory contribution/ })
        .check();
      await page.getByLabel("Stat 1").selectOption("stat:force");
      await page.getByLabel("Comparator 1").selectOption("GTE");
      await page.getByLabel("Value 1").fill("135000");
      await page.getByRole("radio", { name: /Every set contributes/ }).check();
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(
        page.getByText("The whole pool was searched."),
      ).toBeVisible();
      await expect(
        page.getByText(/Total accessory contribution · Every set contributes/),
      ).toBeVisible();
      assert.ok((await cards.count()) >= 1);

      // A criterion nobody reaches is an honest empty answer, not an error.
      await page.getByLabel("Value 1").fill("9999999");
      await page.getByRole("button", { name: "Generate combinations" }).click();
      await expect(
        page.getByText("No combination of the pool satisfies these criteria."),
      ).toBeVisible();
      await expect(cards).toHaveCount(0);

      assert.deepEqual(app.errors, []);
      await app.close();
      // Nothing was written to the catalogue: only the explicit save reached user data.
      const catalogueAfter = await readFile(join(data, "catalogue.sqlite"));
      assert.ok(catalogueBefore.equals(catalogueAfter));
      const { DatabaseSync } = await import("node:sqlite");
      const db = new DatabaseSync(join(data, "user-data.sqlite"));
      assert.equal(
        db.prepare("SELECT COUNT(*) AS n FROM saved_accessory_loadouts").get()
          .n,
        1,
      );
      db.close();
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

// ---- M11: the Formation Builder -----------------------------------------------------------------
test(
  "real desktop: preview a PvP hit against a saved opponent without editing either team",
  { timeout: 150_000 },
  async () => {
    const app = await start(join(suite, "pvp-hit"), "pvp-hit");
    try {
      const { page } = app;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const ids = await page.evaluate(async () => {
        const { pieces } = await window.__TAURI_INTERNALS__.invoke(
          "get_accessory_builder_options",
        );
        const accessories = Object.fromEntries(
          pieces
            .filter((p) => p.set_name === "Izanami" && p.stage === "BASE")
            .map(({ slot, set_id, piece_id, stage }) => [
              slot.toLowerCase(),
              { set_id, piece_id, stage },
            ]),
        );
        const create = (name, speed, hp) =>
          window.__TAURI_INTERNALS__.invoke("create_saved_formation", {
            name,
            formation: {
              next_member_id: 2,
              members: [
                {
                  member_id: 1,
                  build: {
                    profile: {
                      character_id: "ninja:natsu_dragneel",
                      nature: "NONE",
                      awakening_stage: "BASE",
                    },
                    accessories,
                    pvp: {
                      speed,
                      hp,
                      strategy_attack: 1000,
                      strategy_defense: 100,
                      initial_fury: 120,
                      damage_rate_bps: 50000,
                      avoid_injury_bps: 1000,
                    },
                  },
                },
                null,
                null,
                null,
              ],
            },
          });
        const mine = await create("PvP tank", 2000, 10000);
        const enemy = await create("PvP DPS", 1000, 20000);
        return [mine.id, enemy.id];
      });
      await page
        .locator("aside")
        .getByRole("button", { name: "Formation Builder", exact: true })
        .click();
      await page.getByRole("button", { name: "Saved Formations" }).click();
      await page
        .getByRole("dialog", { name: "Saved Formations" })
        .getByRole("button", { name: "Load PvP tank" })
        .click();
      await page
        .getByRole("button", { name: "PvP readings · Natsu Dragneel" })
        .click();
      const readings = page.getByRole("dialog", {
        name: "PvP readings · Natsu Dragneel",
      });
      await readings.getByLabel("Speed", { exact: true }).fill("2111");
      await readings.getByRole("button", { name: "Close" }).click();
      await page.getByRole("button", { name: "Test in combat" }).click();
      const dialog = page.locator(".combat-workspace");
      await dialog
        .getByLabel("Opposing formation")
        .selectOption(String(ids[1]));
      const result = dialog.getByRole("table").getByRole("row").nth(1);
      await expect(result.getByRole("cell").nth(1)).toHaveText(/\d/);
      const ignoreMode = dialog.getByRole("combobox", { name: /^Ignore Defense/ });
      await expect(ignoreMode).toHaveValue("capped");
      await ignoreMode.selectOption("bug");
      await dialog.getByRole("button", { name: "Hit assumptions" }).click();
      await expect(result).toContainText("Effective defense");
      await ignoreMode.selectOption("capped");
      await dialog.getByRole("button", { name: "Hit assumptions" }).click();
      const opening = dialog.locator(".combat-opening");
      await expect(opening.locator("[data-turn]")).toHaveCount(2);
      await expect(opening.locator(".combat-turn-portrait")).toHaveCount(2);
      await expect(opening.locator('[data-phase="pinned"]')).toContainText("Pinned hit");
      await opening.locator("[data-turn]").last().click();
      await expect(dialog.locator(".combat-turn-editor")).toBeVisible();
      await expect(result).toBeVisible();
      await opening.getByRole("button", { name: "Close", exact: true }).click();
      await opening.locator(".opening-toggle").click();
      await expect(opening.locator("[data-turn]")).toHaveCount(0);
      await expect(result).toBeVisible();
      await result.getByRole("button", { name: /Edit states for/ }).click();
      const stateEditor = dialog.getByRole("region", { name: /States before hit/ });
      await expect(stateEditor).toBeVisible();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(stateEditor.getByRole("button", { name: /Next ninja/ })).toBeDisabled();
      await stateEditor.getByRole("button", { name: "Close", exact: true }).click();
      const stats = dialog.getByRole("region", { name: "My formation stats" });
      await stats
        .getByRole("button", { name: "PvP readings", exact: true })
        .click();
      await expect(stats).toContainText("2,111");
      await stats.getByRole("button", { name: "Loadout", exact: true }).click();
      await stats
        .getByRole("button", { name: "Accessories", exact: true })
        .click();
      const items = stats.locator(".combat-items button");
      await expect(items).toHaveCount(8);
      await items.nth(1).hover();
      const hover = page.locator(".item-popover .loadout-preview");
      await expect(hover).toBeVisible();
      await expect(
        hover.locator(".bonus-progress.state-active").first(),
      ).toBeVisible();
      await page.mouse.move(2, 2);
      await expect(hover).toHaveCount(0);
      await stats.getByText("Active set bonuses", { exact: true }).click();
      await expect(
        stats.locator(".combat-piece-detail details details").first(),
      ).toBeVisible();
      await dialog
        .locator(".combat-board.rival")
        .getByRole("button", { name: "Natsu Dragneel" })
        .click();
      const enemyStats = dialog.getByRole("region", {
        name: "Opposing formation stats",
      });
      await expect(stats).toContainText("Pinned hit");
      await enemyStats.getByRole("button", { name: "View hit" }).click();
      await expect(enemyStats).toContainText("Pinned hit");
      await dialog
        .getByLabel("Attack or skill")
        .selectOption({ label: "Fire Dragon's Roar · AW1" });
      await result.getByRole("button", { name: /Adjust current HP/ }).click();
      const hpDialog = page.getByRole("dialog", { name: /HP before this hit/ });
      await hpDialog.getByLabel("Current HP").fill("10");
      await hpDialog
        .getByRole("button", { name: "Apply", exact: true })
        .click();
      await expect(result.getByRole("cell").last()).toContainText(/^0 /);
      await page.screenshot({ path: join(suite, "pvp-hit-result.png") });
      await page
        .locator("aside")
        .getByRole("button", { name: "Formation Builder", exact: true })
        .click();
      await expect(
        page.getByText("Unsaved changes", { exact: true }),
      ).toBeVisible();
      const stored = await page.evaluate(
        (id) =>
          window.__TAURI_INTERNALS__.invoke("load_saved_formation", { id }),
        ids[0],
      );
      assert.equal(stored.members[0].build.pvp.speed, 2000);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close();
    }
  },
);
test(
  "real desktop: Formation Builder composes, evaluates the members together, protects destructive changes, saves and reloads a Formation",
  { timeout: 480_000 },
  async () => {
    const data = join(suite, "formation-builder");
    let app = await start(data, "M11-formation");
    try {
      let page = app.page;
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      const catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      const open = async (page) =>
        page
          .locator("aside")
          .getByRole("button", { name: "Formation Builder", exact: true })
          .click();
      await open(page);
      const strip = page.getByRole("region", {
        name: "Formation",
        exact: true,
      });
      // The Main is informative and locked; four empty positions; nothing selected.
      await expect(strip).toContainText("Locked");
      await expect(
        strip.getByRole("button", { name: "+ Add Ninja" }),
      ).toHaveCount(4);
      const add = async (name) => {
        await strip
          .getByRole("button", { name: "Add Ninja", exact: true })
          .click();
        await page
          .getByRole("dialog", { name: "Add a Ninja" })
          .getByRole("button", { name: "From catalogue" })
          .click();
        await page
          .getByRole("dialog", { name: "Select a Ninja" })
          .getByRole("button", { name: `Select ${name}`, exact: true })
          .click();
      };
      await add("Natsu Dragneel");
      await expect(
        strip.getByRole("button", { name: "Member 1: Natsu Dragneel" }),
      ).toHaveAttribute("aria-pressed", "true");
      await add("Shodai Hokage");
      await add("Kamado Nezuko");
      await add("Otsutsuki Jigen");
      for (const [position, member] of [
        [1, "Natsu Dragneel"],
        [2, "Shodai Hokage"],
        [1, "Natsu Dragneel"],
      ]) {
        await strip
          .getByRole("button", { name: `Member ${position}: ${member}` })
          .click();
        await expect(
          page.getByRole("button", { name: "Speed with passives" }),
        ).toHaveCount(1);
        await expect(
          page.getByRole("button", { name: /^PvP readings ·/ }),
        ).toHaveCount(1);
      }
      await page
        .getByRole("button", { name: "PvP readings · Natsu Dragneel" })
        .click();
      const card = page.getByRole("dialog", {
        name: "PvP readings · Natsu Dragneel",
      });
      await card.getByLabel("Speed", { exact: true }).fill("1000");
      await card.getByRole("button", { name: "Close" }).click();
      await page.getByRole("button", { name: "Speed with passives" }).click();
      const order = page.getByRole("dialog", { name: "Speed with passives" });
      await expect(order.getByRole("article")).toHaveCount(4);
      await order.getByRole("button", { name: "Close" }).click();
      // Natsu starts with no Nature and no awakening (the catalogue source), and every position is taken.
      await strip
        .getByRole("button", { name: "Member 1: Natsu Dragneel" })
        .click();
      const nature = page.getByRole("combobox", {
        name: "Nature",
        exact: true,
      });
      await expect(nature).toHaveValue("NONE");
      await expect(page.getByLabel("Awakening")).toHaveValue("BASE");
      await expect(
        strip.getByRole("button", { name: "+ Add Ninja" }),
      ).toHaveCount(0);

      // The same Ninja twice is refused by Rust with the reason, and nobody is removed.
      await strip
        .getByRole("button", { name: "Add Ninja", exact: true })
        .click();
      await page
        .getByRole("dialog", { name: "Add a Ninja" })
        .getByRole("button", { name: "From catalogue" })
        .click();
      await page
        .getByRole("dialog", { name: "Select a Ninja" })
        .getByRole("button", { name: "Select Natsu Dragneel", exact: true })
        .click();
      const refused = page.getByRole("alertdialog", {
        name: "Natsu Dragneel cannot be added",
      });
      await expect(refused).toContainText("more than once");
      await refused.getByRole("button", { name: "Cancel" }).click();
      await expect(
        strip.getByRole("button", { name: /^Member \d: / }),
      ).toHaveCount(4);

      // Evaluated together: Natsu's aura reaches Shodai, with the ally named and grouped by Rust.
      await strip
        .getByRole("button", { name: "Member 2: Shodai Hokage" })
        .click();
      await page.getByRole("tab", { name: /^Detailed Ledger/ }).click();
      await expect(
        page.getByRole("cell", { name: "Natsu Dragneel", exact: true }).first(),
      ).toBeVisible();
      await expect(
        page.getByRole("cell", { name: "Own", exact: true }).first(),
      ).toBeVisible();
      // Nature of the selected member: the message does not claim it changes nothing.
      await strip
        .getByRole("button", { name: "Member 1: Natsu Dragneel" })
        .click();
      await expect(
        page.getByText("An ally's effect or gear may still choose this Ninja"),
      ).toBeVisible();

      // Removing offers three ways out; Save Ninja Build creates an individual copy first.
      await strip
        .getByRole("button", { name: "Remove Otsutsuki Jigen" })
        .click();
      const protect = page.getByRole("alertdialog", {
        name: "Remove Otsutsuki Jigen?",
      });
      await expect(
        protect.getByRole("button", { name: "Remove without saving" }),
      ).toBeVisible();
      await protect
        .getByRole("button", { name: "Save Ninja Build and remove" })
        .click();
      const naming = page.getByRole("dialog", { name: "Save Ninja Build" });
      await naming.getByRole("textbox").fill("Jigen alone");
      await naming.getByRole("button", { name: "Save", exact: true }).click();
      await expect(
        strip.getByRole("button", { name: /Otsutsuki Jigen/ }),
      ).toHaveCount(0);

      // Save the Formation: asks a name, creates one document and no Saved Ninja Build.
      await page.getByRole("button", { name: "Save", exact: true }).click();
      const save = page.getByRole("dialog", { name: "Save Formation" });
      await save.getByRole("textbox").fill("Smoke team");
      await save.getByRole("button", { name: "Save", exact: true }).click();
      await expect(
        page.getByText("Created Saved Formation “Smoke team”."),
      ).toBeVisible();
      await expect(page.getByText("Unsaved changes")).toHaveCount(0);
      assert.deepEqual(app.errors, []);
      await app.close();

      // Only the explicit saves reached user data; the catalogue was never touched.
      assert.ok(
        catalogueBefore.equals(await readFile(join(data, "catalogue.sqlite"))),
      );
      const { DatabaseSync } = await import("node:sqlite");
      const db = new DatabaseSync(join(data, "user-data.sqlite"));
      const n = (table) =>
        db.prepare(`SELECT count(*) AS n FROM ${table}`).get().n;
      assert.equal(n("saved_formations"), 1);
      assert.equal(n("saved_formation_members"), 3);
      assert.equal(
        n("saved_ninja_builds"),
        1,
        "only the protected member's copy",
      );
      db.close();

      // A restart starts a new session; the saved Formation loads back by copy.
      app = await start(data, "M11-formation-reopened");
      page = app.page;
      await open(page);
      await expect(
        page.getByText("This Formation has no Ninjas"),
      ).toBeVisible();
      await page.getByRole("button", { name: "Saved Formations" }).click();
      const drawer = page.getByRole("dialog", { name: "Saved Formations" });
      await drawer.getByRole("button", { name: "Load Smoke team" }).click();
      const loaded = page.getByRole("region", {
        name: "Formation",
        exact: true,
      });
      await expect(
        loaded.getByRole("button", { name: /^Member \d: / }),
      ).toHaveCount(3);
      await expect(page.getByText("Unsaved changes")).toHaveCount(0);
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: Library and Collection candidates filter by static effects, keep the filters while navigating and never touch a Collection",
  { timeout: 240_000 },
  async () => {
    const data = join(suite, "library-filters");
    const app = await start(data, "library-filters");
    try {
      const page = app.page;
      const nav = (name) =>
        page
          .locator("aside")
          .getByRole("navigation")
          .getByRole("button", { name: new RegExp(`${name}$`) })
          .click();
      const ninjas = page.getByRole("region", { name: "Ninjas", exact: true });
      await expect(
        page.getByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeVisible();
      await expect(ninjas).toContainText("4 results");

      // Role is a typed simple filter; the static effect is Rust's answer; both narrow the list.
      await page.getByLabel("Role", { exact: true }).selectOption("SUPPORT");
      await expect(ninjas).toContainText(/\d results/);
      const supporters = await ninjas.locator("li").count();
      assert.ok(supporters < 4);
      await page.getByLabel("Role", { exact: true }).selectOption("");
      await page.getByRole("button", { name: "Advanced filters" }).click();
      await page.getByRole("button", { name: "Add static effect" }).click();
      await page.getByLabel("Stat 1", { exact: true }).selectOption({
        label: "CC Resistance",
      });
      await page.getByLabel("Amount 1").selectOption("ANY");
      await page.getByRole("button", { name: "Apply filters" }).click();
      await expect(
        page.getByText("Self · Increase CC Resistance (any amount)"),
      ).toBeVisible();
      await expect(
        page.getByRole("button", { name: /Otsutsuki Jigen/ }),
      ).toBeVisible();
      const filtered = await ninjas.locator("li").count();
      assert.ok(filtered >= 1 && filtered <= 4);

      // Navigating away and back keeps the filters; Clear all removes them at once.
      await nav("Equipment");
      await expect(page.getByRole("button", { name: /Izanami/ })).toBeVisible();
      await nav("Ninjas");
      await expect(
        page.getByText("Self · Increase CC Resistance (any amount)"),
      ).toBeVisible();
      assert.equal(await ninjas.locator("li").count(), filtered);
      await page.getByRole("button", { name: /^Clear all filters/ }).click();
      await expect(ninjas).toContainText("4 results");

      // Equipment: the Builder's semantic query over the Library's sets.
      await nav("Equipment");
      const equipment = page.getByRole("region", {
        name: "Equipment",
        exact: true,
      });
      await expect(equipment).toContainText("3 results");
      await page.getByRole("button", { name: "Advanced filters" }).click();
      await page.getByLabel("Scope", { exact: true }).selectOption("6");
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption({ label: "Attack" });
      await page.getByLabel("Value 1", { exact: true }).fill("41");
      await page.getByRole("button", { name: "Apply", exact: true }).click();
      await expect(equipment).toContainText("1 results");
      await expect(page.getByRole("button", { name: /Izanami/ })).toBeVisible();
      await expect(page.getByText(/Matches at/).first()).toBeVisible();

      // Collections: the filter narrows the candidates, never the members.
      await nav("Collections");
      await page.getByRole("tab", { name: "Equipment" }).click();
      await page.getByRole("button", { name: "New Collection" }).click();
      await page.getByLabel("Name", { exact: true }).fill("Filtered pool");
      await page.getByRole("button", { name: "Create", exact: true }).click();
      await expect(
        page.getByRole("heading", { name: "Filtered pool" }),
      ).toBeVisible();
      await page
        .getByRole("button", { name: "Add Yin-Yang", exact: true })
        .click();
      await page.getByRole("button", { name: "Advanced filters" }).click();
      await page.getByLabel("Scope", { exact: true }).selectOption("6");
      await page
        .getByLabel("Stat 1", { exact: true })
        .selectOption({ label: "Attack" });
      await page.getByLabel("Value 1", { exact: true }).fill("41");
      await page.getByRole("button", { name: "Apply", exact: true }).click();
      await expect(
        page.getByRole("button", { name: "Add Izanami", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("button", { name: "Add Iron Will", exact: true }),
      ).toHaveCount(0);
      // The member Yin-Yang does not match and is still a member.
      await expect(
        page.getByRole("button", { name: "Remove Yin-Yang", exact: true }),
      ).toBeVisible();
      await nav("Ninjas");
      await nav("Collections");
      await page.getByRole("tab", { name: "Equipment" }).click();
      await page.getByRole("button", { name: /Filtered pool/ }).click();
      await expect(
        page.getByRole("button", { name: /^Clear all filters/ }),
      ).toBeVisible();
      await page.getByRole("button", { name: /^Clear all filters/ }).click();
      await expect(
        page.getByRole("button", { name: "Add Iron Will", exact: true }),
      ).toBeVisible();
      assert.deepEqual(app.errors, []);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: B1 B2 mechanical evidence uses the real catalogue without changing discovery",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "mechanical-impact");
    await mkdir(data, { recursive: true });
    const importer = spawn(
      join(root, "target/debug/persistence.exe"),
      [
        "apply-package",
        join(data, "catalogue.sqlite"),
        "catalogue.json",
        join(root, "data/intake/package"),
      ],
      { cwd: root, stdio: ["ignore", "pipe", "pipe"] },
    );
    let importOutput = "";
    importer.stdout.on("data", (b) => {
      importOutput += b;
    });
    importer.stderr.on("data", (b) => {
      importOutput += b;
    });
    const [importCode] = await once(importer, "exit");
    assert.equal(importCode, 0, importOutput);
    const app = await start(data, "mechanical-impact");
    try {
      const page = app.page;
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const request = {
        profiles: ["TANKING"],
        min_band: "MODERATE",
        tier: "BASE",
        lens: null,
        stage: "MAX",
        kind: "NINJA",
      };
      const before = await ipc("discover_strategic_profiles", { request });
      const all = await ipc("discover_strategic_profiles", {
        request: { ...request, min_band: "MINOR" },
      });
      const databaseBefore = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      const names = [
        "Shodai Hokage",
        "Uchiha Madara (Moon's Eye)",
        "Orochimaru (Akatsuki)",
        "Jugo Sage",
        "Otsutsuki Jigen",
        "Utakata",
        "Hyūga Neji",
        "Sakon Ukon",
        "Kakashi (Kamui)",
        "Karin (Guyver)",
      ];
      const cc = [70, 70, 25, 60, 80, 30, 30, 0, 80, 55];
      const observations = [];
      for (const [i, name] of names.entries()) {
        const card = all.results.find((c) => c.entity.name === name);
        assert.ok(card, `Tanking Minor reference for ${name}`);
        const started = performance.now();
        const explanation = await ipc("explain_strategic_profile", {
          request: {
            id: card.entity.id,
            stage: card.stage,
            reference_stage: "MAX",
            tier: "BASE",
            lens: null,
          },
        });
        const elapsed = performance.now() - started;
        const impact = explanation.mechanical_impact;
        assert.equal(impact.opponent_policy, "UNSPECIFIED");
        assert.equal(
          impact.self_evidence.maxima.find((m) => m.metric === "ANTI_CONTROL")
            .value,
          cc[i],
        );
        assert.ok(
          impact.ally_evidence.witnesses.every((w) =>
            w.equivalent_recipients.every(
              (a) => a.character_id !== card.entity.id,
            ),
          ),
        );
        observations.push({
          name,
          ipc_ms: elapsed,
          payload_bytes: Buffer.byteLength(JSON.stringify(explanation)),
          diagnostics: impact.diagnostics,
          self_metrics: impact.self_evidence.maxima.map((m) => ({
            metric: m.metric,
            value: m.value,
            natures: m.natures,
            nature_independent_value: m.nature_independent_value,
            breakdown: impact.self_evidence.witnesses[
              m.witness_indices[0]
            ].metrics
              .find((v) => v.metric === m.metric)
              .parts.map((p) => ({
                shift: p.signed_shift,
                source: impact.atoms[p.atom].display.signal,
                source_value: impact.atoms[p.atom].display.value,
              })),
          })),
          ally_metrics: impact.ally_evidence.maxima.map((m) => ({
            metric: m.metric,
            value: m.value,
            natures: m.natures,
          })),
          opponent_scenarios: impact.opponent_scenarios.map((s) => ({
            requirements: s.requirements,
            cc: s.self_evidence.maxima.find((m) => m.metric === "ANTI_CONTROL")
              .value,
          })),
        });
      }
      assert.deepEqual(
        await ipc("discover_strategic_profiles", { request }),
        before,
      );
      const role = await ipc("discover_strategic_profiles", {
        request: { ...request, role: "SUPPORTER" },
      });
      assert.deepEqual(role.counts, before.counts);
      for (const card of role.results)
        assert.deepEqual(
          card,
          before.results.find((c) => c.entity.id === card.entity.id),
        );
      for (const kind of ["EQUIPMENT", "ACCESSORY"]) {
        const result = await ipc("discover_strategic_profiles", {
          request: { ...request, kind },
        });
        assert.deepEqual(
          await ipc("discover_strategic_profiles", {
            request: { ...request, kind, role: "VANGUARD" },
          }),
          result,
        );
        if (result.results.length) {
          const card = result.results[0];
          const e = await ipc("explain_strategic_profile", {
            request: {
              id: card.entity.id,
              stage: card.stage,
              tier: "BASE",
              lens: null,
            },
          });
          assert.equal(e.mechanical_impact, undefined);
        }
      }
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        databaseBefore,
      );
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      await writeFile(
        join(suite, "mechanical-impact-observations.json"),
        JSON.stringify(observations, null, 2),
      );
      console.log(`Mechanical impact observations and screenshots: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);

test(
  "real desktop: Mechanical discovery uses general envelope in the unified view",
  { timeout: 180_000 },
  async () => {
    const data = join(suite, "mechanical-discovery");
    await mkdir(data, { recursive: true });
    const importer = spawn(
      join(root, "target/debug/persistence.exe"),
      [
        "apply-package",
        join(data, "catalogue.sqlite"),
        "catalogue.json",
        join(root, "data/intake/package"),
      ],
      { cwd: root, stdio: ["ignore", "pipe", "pipe"] },
    );
    let output = "";
    importer.stdout.on("data", (b) => {
      output += b;
    });
    importer.stderr.on("data", (b) => {
      output += b;
    });
    const [code] = await once(importer, "exit");
    assert.equal(code, 0, output);
    const app = await start(data, "mechanical-discovery");
    try {
      const page = app.page;
      const ipc = (command, args) =>
        page.evaluate(
          ({ command, args }) =>
            window.__TAURI_INTERNALS__.invoke(command, args),
          { command, args },
        );
      const dbBefore = await readFile(join(data, "catalogue.sqlite"));
      const userBefore = await readFile(join(data, "user-data.sqlite"));
      const legacyRequest = {
        profiles: ["TANKING"],
        min_band: "MINOR",
        tier: "BASE",
        lens: null,
        stage: "MAX",
        kind: "NINJA",
      };
      const before = await ipc("discover_strategic_profiles", {
        request: legacyRequest,
      });
      const request = {
        profiles: ["TANKING"],
        min_band: "HIGH",
        impact: "SELF_ONLY",
        role: "ALL",
        stage: "MAX",
        layer: null,
      };
      const coldStart = performance.now();
      const tank = await ipc("discover_mechanical_impact", { request });
      const coldMs = performance.now() - coldStart;
      assert.ok(tank.cards.some((c) => c.entity.name === "Shodai Hokage"));
      assert.ok(!tank.cards.some((c) => c.entity.name === "Jugo Sage"));
      const cc = await ipc("discover_mechanical_impact", {
        request: {
          ...request,
          profiles: ["ANTI_CONTROL"],
          impact: "ANY",
          min_band: "MODERATE",
        },
      });
      assert.ok(cc.cards.some((c) => c.entity.name === "Hyūga Neji"));
      const and = await ipc("discover_mechanical_impact", {
        request: {
          ...request,
          profiles: ["TANKING", "ANTI_CONTROL"],
          impact: "ANY",
        },
      });
      assert.ok(!and.cards.some((c) => c.entity.name === "Jugo Sage"));
      const observations = [];
      for (const name of [
        "Shodai Hokage",
        "Uchiha Madara (Moon's Eye)",
        "Orochimaru (Akatsuki)",
        "Awakened Mitsuki",
        "Sakon Ukon",
        "Utakata",
        "Jugo Sage",
        "Hyūga Neji",
        "Otsutsuki Jigen",
        "Kakashi (Kamui)",
        "Karin (Guyver)",
      ]) {
        const card = before.results.find((c) => c.entity.name === name);
        assert.ok(card, name);
        const started = performance.now();
        const e = await ipc("explain_mechanical_impact", {
          id: card.entity.id,
          stage: card.stage,
          request,
        });
        const ms = performance.now() - started;
        const best = (side, metric) =>
          Math.max(
            ...e.witnesses
              .filter((w) => w.side === side)
              .flatMap((w) =>
                w.values
                  .filter((v) => v.metric === metric)
                  .map((v) => v.general_floor),
              ),
          );
        if (name === "Shodai Hokage") {
          assert.equal(best("SELF_ONLY", "DEFENSIVE_DR_AIR"), 140);
          assert.equal(best("ALLIES", "DEFENSIVE_DR_AIR"), 70);
        }
        if (name === "Uchiha Madara (Moon's Eye)")
          assert.equal(best("SELF_ONLY", "ANTI_CONTROL"), 70);
        if (name === "Awakened Mitsuki") {
          assert.equal(best("SELF_ONLY", "ENEMY_ATTACK"), 30);
          assert.ok(
            e.witnesses.some((w) =>
              w.values.some(
                (v) => v.metric === "ENEMY_ATTACK" && v.matchup_max === 40,
              ),
            ),
          );
        }
        if (name === "Sakon Ukon") {
          assert.equal(best("SELF_ONLY", "ENEMY_ATTACK"), 0);
          assert.equal(best("SELF_ONLY", "ANTI_CONTROL"), 0);
          for (const env of e.envelopes)
            for (const s of env.scenarios)
              assert.ok(
                !(
                  s.impact.anti_control.value > 0 &&
                  s.impact.attack_defense.components.some(
                    (p) => e.atoms[p.atom].value === -50,
                  )
                ),
              );
        }
        if (name === "Utakata") {
          assert.equal(best("SELF_ONLY", "ANTI_CONTROL"), 30);
          assert.equal(best("ALLIES", "ANTI_CONTROL"), 30);
        }
        observations.push({
          name,
          ipc_ms: ms,
          payload_bytes: Buffer.byteLength(JSON.stringify(e)),
          projection_ms: e.projection_ms,
          ally_ms: e.ally_resolution_ms,
          examined: e.real_recipient_contexts_examined,
          projected: e.contexts_projected,
          payload_groups: e.witnesses.length,
          opponent_classes: e.envelopes.map((env) => env.universe),
          witnesses: e.witnesses,
        });
      }
      const populations = await ipc("get_mechanical_populations");
      assert.equal(populations.length, 22);
      assert.ok(populations.every((p) => p.stats.universe === 81));
      const counts = [];
      for (const profile of ["TANKING", "DAMAGE", "ANTI_CONTROL"])
        for (const impact of ["ANY", "SELF_ONLY", "ALLIES", "SELF_AND_ALLIES"])
          for (const minimum of ["MODERATE", "HIGH"]) {
            const r = await ipc("discover_mechanical_impact", {
              request: {
                ...request,
                profiles: [profile],
                impact,
                min_band: minimum,
              },
            });
            counts.push({
              profile,
              impact,
              minimum,
              count: r.total,
              query_ms: r.query_ms,
              payload_bytes: Buffer.byteLength(JSON.stringify(r)),
            });
          }
      assert.deepEqual(
        await ipc("discover_strategic_profiles", { request: legacyRequest }),
        before,
      );
      await page
        .getByRole("navigation", { name: "LIBRARY" })
        .getByRole("button", { name: /Guided Discovery/ })
        .click();
      await expect(
        page.getByRole("button", { name: "Mechanical Impact", exact: true }),
      ).toHaveCount(0);
      // Native wheel scrolling, not scrollIntoView alone: clipped overflow can still
      // pass programmatic locator scrolling while users cannot reach the pager.
      await page.setViewportSize({ width: 1280, height: 640 });
      await page
        .getByRole("button", { name: "Self + Allies", exact: true })
        .click();
      await page.getByRole("checkbox", { name: "Damage", exact: true }).check();
      await page
        .getByRole("checkbox", { name: "Tanking", exact: true })
        .uncheck();
      await page
        .getByRole("button", { name: "High or better", exact: true })
        .click();
      const scrollArea = page.getByRole("region", {
        name: "Mechanical discovery scroll area",
      });
      await expect(scrollArea).toContainText("13 matches");
      await scrollArea.focus();
      await scrollArea.press("Control+Home");
      await expect.poll(() => scrollArea.evaluate((e) => e.scrollTop)).toBe(0);
      const scrollBox = await scrollArea.boundingBox();
      assert.ok(scrollBox);
      assert.ok(scrollBox.height < 640);
      await page.mouse.move(
        scrollBox.x + 8,
        scrollBox.y + scrollBox.height - 40,
      );
      // WebView2 may clamp a single giant wheel delta to one native notch.
      // Send ordinary notches until the real scroll container reaches its end.
      for (let notch = 0; notch < 100; notch++) {
        const position = await scrollArea.evaluate((e) => ({
          top: e.scrollTop,
          maximum: e.scrollHeight - e.clientHeight,
        }));
        assert.ok(position.maximum > 0);
        if (position.top >= position.maximum - 2) break;
        await page.mouse.wheel(0, 120);
        await expect
          .poll(() => scrollArea.evaluate((e) => e.scrollTop))
          .toBeGreaterThan(position.top);
      }
      const shortPager = page.getByRole("navigation", {
        name: "Mechanical result pages",
      });
      await expect(shortPager).toBeInViewport();
      await expect(shortPager).toContainText("Page 1 / 2");
      await shortPager.getByRole("button", { name: "Next" }).click();
      await expect(shortPager).toContainText("Page 2 / 2");
      await expect(scrollArea.locator(".gd-card")).toHaveCount(5);
      await page.screenshot({
        path: join(suite, "mechanical-scroll-page-two.png"),
        fullPage: false,
      });
      await shortPager.getByRole("button", { name: "Previous" }).click();
      await expect(scrollArea.locator(".gd-card")).toHaveCount(8);
      await scrollArea.focus();
      await scrollArea.press("Control+Home");
      await page.setViewportSize({ width: 1280, height: 850 });
      await page
        .getByRole("checkbox", { name: "Tanking", exact: true })
        .check();
      await page
        .getByRole("checkbox", { name: "Damage", exact: true })
        .uncheck();
      await page.getByRole("button", { name: "Self", exact: true }).click();
      await page
        .getByRole("button", { name: "High or better", exact: true })
        .click();
      await expect(
        page.getByRole("region", { name: "Mechanical Impact discovery" }),
      ).toContainText("25 matches");
      await page.screenshot({
        path: join(suite, "mechanical-discovery-search.png"),
        fullPage: false,
      });
      const position = tank.cards.findIndex(
        (c) => c.entity.name === "Shodai Hokage",
      );
      const pager = page.getByRole("navigation", {
        name: "Mechanical result pages",
      });
      for (let p = 0; p < Math.floor(position / 8); p++)
        await pager.getByRole("button", { name: "Next" }).click();
      await page
        .getByRole("button", { name: "Why? Shodai Hokage", exact: true })
        .click();
      const why = page.getByRole("article", {
        name: "Mechanical Why Shodai Hokage",
      });
      await expect(why).toContainText("General floor");
      await expect(why).toContainText("+140");
      await page.screenshot({
        path: join(suite, "mechanical-discovery-shodai-why.png"),
        fullPage: false,
      });
      await why.getByRole("button", { name: "Close Why?" }).click();
      await page.getByLabel("Role", { exact: true }).selectOption("SUPPORTER");
      await expect(
        page.getByRole("region", { name: "Mechanical Impact discovery" }),
      ).toContainText("evaluated Ninjas");
      await page.getByLabel("Role", { exact: true }).selectOption("ALL");
      await page.getByRole("button", { name: "Any", exact: true }).click();
      await page
        .getByRole("checkbox", { name: "Anti-Control", exact: true })
        .check();
      const mechanicalResults = page.getByRole("region", {
        name: "Mechanical Impact discovery",
      });
      await expect(mechanicalResults).toContainText("8 matches");
      const period = {
        from: { year: 2025, month: 1 },
        through: { year: 2026, month: 10 },
      };
      const cohortRequest = {
        ...request,
        profiles: ["TANKING"],
        impact: "ANY",
        release_period: period,
        benchmark: "SELECTED_PERIOD",
      };
      const cohortStart = performance.now();
      const cohort = await ipc("discover_mechanical_impact", {
        request: cohortRequest,
      });
      const cohortMs = performance.now() - cohortStart;
      const cohortAgain = await ipc("discover_mechanical_impact", {
        request: cohortRequest,
      });
      assert.equal(
        cohort.scope.reference_build_ms,
        cohortAgain.scope.reference_build_ms,
      );
      assert.equal(cohort.scope.reference_ninjas, cohort.scope.eligible_ninjas);
      const periodPopulations = await ipc("get_mechanical_populations", {
        request: cohortRequest,
      });
      assert.equal(periodPopulations.length, 22);
      assert.ok(
        periodPopulations.every(
          (p) => p.rows.length === cohort.scope.reference_ninjas,
        ),
      );
      await page
        .getByRole("checkbox", { name: "Anti-Control", exact: true })
        .uncheck();
      await page
        .getByLabel("Release year", { exact: true })
        .selectOption("2025");
      await expect(mechanicalResults.getByRole("note")).toContainText(
        "Benchmark: Full catalogue",
      );
      await page
        .getByLabel("Benchmark", { exact: true })
        .selectOption("SELECTED_PERIOD");
      await expect(mechanicalResults.getByRole("note")).toContainText(
        `· ${cohort.scope.reference_ninjas} Ninjas · MAX reference`,
      );
      await expect(mechanicalResults.getByRole("status")).toContainText(
        `${cohort.total} matches`,
      );
      if (cohort.total > 0) {
        await mechanicalResults
          .getByRole("button", { name: /^Why\?/ })
          .first()
          .click();
        const datedWhy = page
          .getByRole("region", { name: "Mechanical explanation" })
          .getByRole("article");
        await expect(datedWhy.getByRole("note")).toContainText(
          "Selected period",
        );
        await page.screenshot({
          path: join(suite, "mechanical-period-benchmark.png"),
          fullPage: false,
        });
        await datedWhy.getByRole("button", { name: "Close Why?" }).click();
      }
      await page
        .getByLabel("Release year", { exact: true })
        .selectOption("ALL");
      await page
        .getByRole("checkbox", { name: "Anti-Control", exact: true })
        .check();
      await expect(mechanicalResults.getByRole("status")).toContainText(
        "8 matches",
      );
      await mechanicalResults.getByRole("status").scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "mechanical-impact-comparison.png"),
        fullPage: false,
      });
      await mechanicalResults
        .locator(".gd-card")
        .first()
        .scrollIntoViewIfNeeded();
      await page.screenshot({
        path: join(suite, "mechanical-impact-result-cards.png"),
        fullPage: false,
      });
      const flexibleRequest = {
        ...request,
        profiles: ["TANKING", "ANTI_CONTROL"],
        impact: "SELF_AND_ALLIES",
        layer: "ATTACK_DEFENSE",
        match_count: null,
      };
      const flexible = [];
      for (const k of [null, 3, 2, 1]) {
        const r = await ipc("discover_mechanical_impact", {
          request: { ...flexibleRequest, match_count: k },
        });
        assert.ok(
          r.cards.every(
            (c) =>
              c.fulfillment.present === 4 &&
              c.fulfillment.met >= c.fulfillment.required,
          ),
        );
        flexible.push({
          match_count: k,
          total: r.total,
          query_ms: r.query_ms,
          cards: r.cards,
        });
      }
      assert.deepEqual(
        flexible.map((r) => r.total),
        [0, 2, 10, 20],
      );
      await page
        .getByLabel("Layer", { exact: true })
        .selectOption("ATTACK_DEFENSE");
      await page
        .getByRole("button", { name: "Self + Allies", exact: true })
        .click();
      await expect(scrollArea.getByRole("status")).toContainText("0 matches");
      await expect(page.getByLabel("Match", { exact: true })).toHaveValue(
        "ALL",
      );
      await page.getByLabel("Match", { exact: true }).selectOption("3");
      await expect(scrollArea.getByRole("status")).toContainText("2 matches");
      const madaraCard = scrollArea.locator(".gd-card").filter({
        has: page.getByRole("heading", {
          name: "Uchiha Madara (Moon's Eye)",
          exact: true,
        }),
      });
      await expect(madaraCard).toContainText(
        "3/4 at High+ · 4/4 contributions present",
      );
      await expect(madaraCard).toContainText(
        "Below minimum: Ally Anti-Control (Moderate)",
      );
      await expect(madaraCard).toContainText("Self Tanking — High");
      await expect(madaraCard).toContainText("Self Anti-Control — High");
      await expect(madaraCard).toContainText("Ally Tanking — High");
      await expect(madaraCard).toContainText("Ally Anti-Control — Moderate");
      await expect(madaraCard).toContainText("#1 / 38 Supports");
      await madaraCard.getByRole("button", { name: /Why\?/ }).click();
      const flexibleWhy = page.getByRole("article", {
        name: "Mechanical Why Uchiha Madara (Moon's Eye)",
        exact: true,
      });
      await expect(flexibleWhy).toContainText(
        "3/4 at High+ · 4/4 contributions present",
      );
      await page.screenshot({
        path: join(suite, "mechanical-match-three-madara.png"),
        fullPage: false,
      });
      await flexibleWhy.getByRole("button", { name: "Close Why?" }).click();
      await page.getByLabel("Match", { exact: true }).selectOption("2");
      await expect(scrollArea.getByRole("status")).toContainText("10 matches");
      await page.getByLabel("Match", { exact: true }).selectOption("1");
      await expect(scrollArea.getByRole("status")).toContainText("20 matches");
      await page.getByLabel("Match", { exact: true }).selectOption("ALL");
      await page
        .getByRole("button", { name: "Moderate or better", exact: true })
        .click();
      await expect(scrollArea.getByRole("status")).toContainText("5 matches");
      const moderateOrder = await scrollArea
        .locator(".gd-card-title h3")
        .allTextContents();
      assert.deepEqual(moderateOrder.slice(0, 4), [
        "Hashirama-Madara",
        "Kakashi (Kamui)",
        "Hinata (Soccer Star)",
        "Sasuke (Taka)",
      ]);
      await scrollArea.focus();
      await scrollArea.press("Control+Home");
      await page.screenshot({
        path: join(suite, "mechanical-match-moderate-order.png"),
        fullPage: false,
      });
      await page.getByRole("checkbox", { name: "Damage", exact: true }).check();
      await expect(
        page
          .getByLabel("Match", { exact: true })
          .getByRole("option", { name: "All (6)", exact: true }),
      ).toHaveCount(1);
      await page.getByLabel("Match", { exact: true }).selectOption("5");
      await page.getByRole("button", { name: "Self", exact: true }).click();
      await expect(page.getByLabel("Match", { exact: true })).toHaveValue(
        "ALL",
      );
      await page
        .getByRole("checkbox", { name: "Damage", exact: true })
        .uncheck();
      await page
        .getByRole("button", { name: "Very high or better", exact: true })
        .click();
      await expect(scrollArea.getByRole("status")).toContainText("1 matches");
      await page
        .getByRole("checkbox", { name: "Anti-Control", exact: true })
        .uncheck();
      await page.getByRole("button", { name: "Allies", exact: true }).click();
      await expect(scrollArea.getByRole("status")).toContainText("2 matches");
      const orochimaruCard = scrollArea.locator(".gd-card").filter({
        has: page.getByRole("heading", {
          name: "Orochimaru (Akatsuki)",
          exact: true,
        }),
      });
      await expect(orochimaruCard).toContainText("Ally Tanking — Very high");
      await expect(orochimaruCard).toContainText("Physical DEF +50");
      await expect(orochimaruCard).toContainText("Enemy ATK suppression +35");
      await expect(scrollArea).not.toContainText("Sakon Ukon");
      await orochimaruCard.getByRole("button", { name: /Why\?/ }).click();
      const vectorWhy = page.getByRole("article", {
        name: "Mechanical Why Orochimaru (Akatsuki)",
        exact: true,
      });
      await expect(vectorWhy).toContainText(
        "both High+ give at least Very High",
      );
      await expect(vectorWhy).toContainText("Physical DEF +50 nominal (High)");
      await expect(vectorWhy).toContainText(
        "Enemy ATK suppression +35 nominal (High)",
      );
      await page.screenshot({
        path: join(suite, "mechanical-vector-orochimaru.png"),
        fullPage: false,
      });
      await vectorWhy.getByRole("button", { name: "Close Why?" }).click();
      await page.getByLabel("Role", { exact: true }).selectOption("ALL");
      await page
        .getByRole("button", { name: "High or better", exact: true })
        .click();
      await expect(
        page.getByLabel("ATK/DEF reference", { exact: true }),
      ).toHaveValue("CURRENT");
      await expect(scrollArea.getByRole("status")).toContainText("12 matches");
      await page.screenshot({
        path: join(suite, "atk-def-reference-current.png"),
        fullPage: false,
      });
      const calibrationQuery = {
        ...request,
        profiles: ["TANKING"],
        layer: "ATTACK_DEFENSE",
        impact: "ALLIES",
        min_band: "HIGH",
        role: "ALL",
        atk_def_reference: "ADJUSTED_25",
      };
      await page
        .getByLabel("ATK/DEF reference", { exact: true })
        .selectOption("ADJUSTED_25");
      await expect(scrollArea.getByRole("status")).toContainText("16 matches");
      await expect(
        page.getByRole("region", { name: "Mechanical Impact discovery" }),
      ).toContainText("ATK/DEF reference: Adjusted");
      const adjusted = await ipc("discover_mechanical_impact", {
        request: calibrationQuery,
      });
      assert.equal(adjusted.total, 16);
      const kamui = adjusted.cards.find(
        (c) => c.entity.name === "Kakashi (Kamui)",
      );
      assert.ok(kamui);
      assert.equal(kamui.fulfillment.requirements[0].band, "HIGH");
      await page.getByLabel("Role", { exact: true }).selectOption("ASSAULTER");
      const kamuiCard = scrollArea.locator(".gd-card").filter({
        has: page.getByRole("heading", {
          name: "Kakashi (Kamui)",
          exact: true,
        }),
      });
      await expect(kamuiCard).toContainText("Ally Tanking — High");
      await kamuiCard.getByRole("button", { name: /Why\?/ }).click();
      const adjustedWhy = page.getByRole("article", {
        name: "Mechanical Why Kakashi (Kamui)",
        exact: true,
      });
      await expect(adjustedWhy).toContainText("ATK/DEF reference: Adjusted");
      await expect(adjustedWhy).toContainText("Ally Tanking — High");
      await page.screenshot({
        path: join(suite, "atk-def-reference-adjusted-kamui.png"),
        fullPage: false,
      });
      const adjustedEvidence = await ipc("explain_mechanical_impact", {
        id: kamui.entity.id,
        stage: kamui.stage,
        request: calibrationQuery,
      });
      assert.equal(adjustedEvidence.scope.atk_def_reference, "ADJUSTED_25");
      await adjustedWhy.getByRole("button", { name: "Close Why?" }).click();
      await page.getByLabel("Role", { exact: true }).selectOption("ALL");
      await page
        .getByLabel("ATK/DEF reference", { exact: true })
        .selectOption("CURRENT");
      await expect(scrollArea.getByRole("status")).toContainText("12 matches");
      await writeFile(
        join(suite, "atk-def-reference-observations.json"),
        JSON.stringify(
          {
            current_count: 12,
            adjusted_count: adjusted.total,
            adjusted_query_ms: adjusted.query_ms,
            reference_build_ms: adjusted.scope.reference_build_ms,
            why_ms: adjustedEvidence.elapsed_ms,
            payload_bytes: Buffer.byteLength(
              JSON.stringify(adjustedEvidence),
              "utf8",
            ),
            source_contexts: adjustedEvidence.contexts_projected,
            recipient_contexts:
              adjustedEvidence.real_recipient_contexts_examined,
          },
          null,
          2,
        ),
      );
      await writeFile(
        join(suite, "mechanical-match-observations.json"),
        JSON.stringify({ flexible, moderate_order: moderateOrder }, null, 2),
      );
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        dbBefore,
      );
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
      assert.deepEqual(app.errors, []);
      await writeFile(
        join(suite, "mechanical-discovery-observations.json"),
        JSON.stringify(
          {
            cold_ipc_ms: coldMs,
            cold_index_ms: tank.index_build_ms,
            cold_query_ms: tank.query_ms,
            legacy_api_result_names: before.results.map((c) => c.entity.name),
            cohort: {
              scope: cohort.scope,
              ipc_ms: cohortMs,
              query_ms: cohort.query_ms,
              warm_query_ms: cohortAgain.query_ms,
              total: cohort.total,
            },
            counts,
            populations,
            observations,
          },
          null,
          2,
        ),
      );
      console.log(`Mechanical discovery observations: ${suite}`);
    } finally {
      await app.close().catch(() => undefined);
    }
  },
);
