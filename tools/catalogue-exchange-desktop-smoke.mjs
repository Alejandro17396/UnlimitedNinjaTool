// Real Tauri/WebView2 verification of offline catalogue exchange between isolated profiles.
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
const suite = await mkdtemp(join(root, "target/catalogue-exchange-desktop-"));
console.log(`Catalogue exchange evidence: ${suite}`);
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
  "catalogue exchange: author, export, compare, import, preserve locals, repeat and reopen",
  { timeout: 240_000 },
  async () => {
    const packageFile = join(suite, "October.uncatalogue");
    const exportAnswer = join(suite, "export-answer.txt");
    const importAnswer = join(suite, "import-answer.txt");
    const guideAnswer = join(suite, "guide-answer.txt");
    const guideFolder = join(suite, "guides");
    await mkdir(guideFolder);
    await writeFile(exportAnswer, packageFile);
    await writeFile(importAnswer, packageFile);
    await writeFile(guideAnswer, guideFolder);
    const sourceData = join(suite, "author");
    let source = await start(sourceData, "author", {
      UNLIMITED_NINJA_TEST_EXPORT_PACKAGE: exportAnswer,
      UNLIMITED_NINJA_TEST_EXPORT_GUIDE: guideAnswer,
    });
    let newId;
    const portrait = {
      id: "asset:natsu:portrait",
      relative_path: "images/ninjas/natsu-face.png",
      media_type: "image/png",
    };
    try {
      const draft = await invoke(source.page, "duplicate_game_data_draft", {
        id: "ninja:natsu_dragneel",
      });
      const initialAudit = await invoke(source.page, "audit_catalogue");
      assert.equal(initialAudit.catalogue.ninjas, 4);
      assert.equal(initialAudit.catalogue.equipment_sets, 3);
      assert.equal(initialAudit.catalogue.accessory_sets, 4);
      assert.equal(initialAudit.catalogue.assets, 68);
      assert.equal(
        initialAudit.summary.errors,
        0,
        JSON.stringify(initialAudit.findings),
      );
      const document = JSON.parse(draft.document);
      document.name = "Shared October Ninja";
      newId = document.id;
      draft.document = JSON.stringify(document);
      draft.media = [
        {
          entity_id: newId,
          role: "PORTRAIT",
          source: { kind: "REGISTERED", asset: portrait },
        },
      ];
      const response = await invoke(source.page, "apply_game_data_draft", {
        draft,
        confirmWarnings: true,
      });
      assert.ok(response.outcome, JSON.stringify(response));
      const status = await invoke(source.page, "save_game_data_status", {
        draft: {
          base_revision: response.outcome.revision,
          target_id: null,
          id: "status:custom_shared_october",
          name: "Shared October State",
          aliases: [],
          category: "BUFF",
          description: "Shared strength {value}%.",
          default_magnitude: 25,
          removal_policy: null,
          icon: { kind: "REGISTERED", asset: portrait },
          builtin_icon: null,
        },
      });
      assert.ok(status.outcome, JSON.stringify(status));
      await source.page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await source.page
        .getByRole("tab", { name: "Updates", exact: true })
        .click();
      const beforeCatalogue = await readFile(
        join(sourceData, "catalogue.sqlite"),
      );
      const beforeUser = await readFile(join(sourceData, "user-data.sqlite"));
      await source.page
        .getByRole("button", { name: "Export catalogue…", exact: true })
        .click();
      await expect(
        source.page.getByText("Catalogue exported", { exact: true }),
      ).toBeVisible({ timeout: 60_000 });
      assert.deepEqual(
        await readFile(join(sourceData, "catalogue.sqlite")),
        beforeCatalogue,
      );
      assert.deepEqual(
        await readFile(join(sourceData, "user-data.sqlite")),
        beforeUser,
      );
      await source.page
        .getByRole("button", { name: "Save AI guide…", exact: true })
        .click();
      await expect(
        source.page.getByText("Guide saved", { exact: true }),
      ).toBeVisible();
      const vocabulary = JSON.parse(
        await readFile(
          join(guideFolder, "UnlimitedNinja-AI-Guide/vocabulary.json"),
          "utf8",
        ),
      );
      assert.ok(
        vocabulary.statuses.some(
          (s) => s.id === "status:custom_shared_october",
        ),
      );
      for (const example of [
        "example-ninja.json",
        "example-equipment.json",
        "example-accessories.json",
      ]) {
        const exampleDoc = await readFile(
          join(guideFolder, "UnlimitedNinja-AI-Guide", example),
          "utf8",
        );
        const imported = await invoke(source.page, "import_game_data_draft", {
          text: exampleDoc,
          label: example,
          asEdit: true,
        });
        assert.ok(imported.draft, JSON.stringify(imported));
      }
      assert.ok(
        (
          await readFile(
            join(guideFolder, "UnlimitedNinja-AI-Guide/README.md"),
            "utf8",
          )
        ).startsWith("# Create Unlimited Ninja content"),
      );
      await source.page
        .getByRole("button", { name: "Español", exact: true })
        .click();
      await source.page
        .getByRole("button", { name: "Guardar guía para IA…", exact: true })
        .click();
      await expect(
        source.page.getByText("Guía guardada", { exact: true }),
      ).toBeVisible();
      assert.ok(
        (
          await readFile(
            join(guideFolder, "UnlimitedNinja-Guia-IA/LEEME.md"),
            "utf8",
          )
        ).startsWith("# Crear contenido"),
      );
      assert.deepEqual(
        JSON.parse(
          await readFile(
            join(guideFolder, "UnlimitedNinja-Guia-IA/vocabulario.json"),
            "utf8",
          ),
        ),
        vocabulary,
      );
      await source.page
        .getByRole("button", { name: "English", exact: true })
        .click();
      await writeFile(exportAnswer, "");
      await source.page
        .getByRole("button", { name: "Export catalogue…", exact: true })
        .click();
      await expect(
        source.page.getByRole("button", {
          name: "Export catalogue…",
          exact: true,
        }),
      ).toBeEnabled();
      assert.equal(source.errors.length, 0, source.errors.join("\n"));
    } finally {
      await source.close();
    }

    const targetData = join(suite, "recipient");
    let target = await start(targetData, "recipient", {
      UNLIMITED_NINJA_TEST_IMPORT_PACKAGE: importAnswer,
    });
    let installedRevision;
    try {
      const edit = await invoke(target.page, "edit_game_data_draft", {
        id: "ninja:natsu_dragneel",
      });
      const doc = JSON.parse(edit.document);
      doc.name = "My own Natsu";
      edit.document = JSON.stringify(doc);
      const local = await invoke(target.page, "apply_game_data_draft", {
        draft: edit,
        confirmWarnings: true,
      });
      assert.ok(local.outcome);
      const beforeUser = await readFile(join(targetData, "user-data.sqlite"));
      await target.page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await target.page
        .getByRole("tab", { name: "Updates", exact: true })
        .click();
      const beforeCatalogue = await readFile(
        join(targetData, "catalogue.sqlite"),
      );
      const comparison = await invoke(
        target.page,
        "preview_catalogue_package",
        { spanish: false },
      );
      assert.ok(comparison.added.some((c) => c.id === newId));
      assert.ok(
        comparison.added.some((c) => c.id === "status:custom_shared_october"),
      );
      assert.ok(
        comparison.conflicts.some((c) => c.id === "ninja:natsu_dragneel"),
      );
      assert.deepEqual(
        await readFile(join(targetData, "catalogue.sqlite")),
        beforeCatalogue,
      );
      await target.page
        .getByRole("button", { name: "Import update…", exact: true })
        .click();
      await expect(
        target.page.getByText("October.uncatalogue", { exact: true }),
      ).toBeVisible({ timeout: 60_000 });
      await target.page.screenshot({
        path: join(suite, "comparison.png"),
        fullPage: false,
      });
      await expect(
        target.page.getByRole("button", { name: "Apply update", exact: true }),
      ).toBeDisabled();
      await target.page
        .getByRole("button", { name: "Enable data editing", exact: true })
        .click();
      await target.page
        .getByRole("button", {
          name: "I understand, enable data editing",
          exact: true,
        })
        .click();
      await target.page
        .getByRole("button", { name: "Apply update", exact: true })
        .click();
      await target.page
        .getByRole("alertdialog")
        .getByRole("button", { name: "Apply update", exact: true })
        .click();
      await expect(target.page.getByTestId("write-success")).toBeVisible({
        timeout: 60_000,
      });
      const states = await invoke(target.page, "list_game_data_statuses");
      const shared = states.find(
        (s) => s.id === "status:custom_shared_october",
      );
      assert.equal(shared.description, "Shared strength {value}%.");
      assert.ok(shared.icon);
      const image = await target.page.evaluate(
        (id) =>
          new Promise((resolve, reject) => {
            const picture = new Image();
            picture.onload = () =>
              resolve({
                width: picture.naturalWidth,
                height: picture.naturalHeight,
              });
            picture.onerror = () =>
              reject(new Error("Imported icon could not be decoded"));
            picture.src = `http://catalogue-asset.localhost/${encodeURIComponent(id)}`;
          }),
        shared.icon.id,
      );
      assert.ok(image.width > 0 && image.height > 0);
      const entries = await invoke(target.page, "list_game_data_entries", {
        kind: "ninja_definition",
      });
      assert.equal(
        entries.find((e) => e.id === "ninja:natsu_dragneel").name,
        "My own Natsu",
      );
      assert.ok(entries.some((e) => e.id === newId));
      assert.deepEqual(
        await readFile(join(targetData, "user-data.sqlite")),
        beforeUser,
      );
      installedRevision = (await invoke(target.page, "get_catalogue_revision"))
        .revision;
      const appliedBytes = await readFile(join(targetData, "catalogue.sqlite"));
      await target.page
        .getByRole("button", { name: "Import update…", exact: true })
        .click();
      await expect(
        target.page.getByText("This package has already been applied.", {
          exact: true,
        }),
      ).toBeVisible({ timeout: 60_000 });
      await expect(
        target.page.getByRole("button", { name: "Apply update", exact: true }),
      ).toBeDisabled();
      assert.equal(
        (await invoke(target.page, "get_catalogue_revision")).revision,
        installedRevision,
      );
      assert.deepEqual(
        await readFile(join(targetData, "catalogue.sqlite")),
        appliedBytes,
      );
      const damaged = await readFile(packageFile);
      damaged[damaged.length - 1] ^= 1;
      const damagedFile = join(suite, "damaged.uncatalogue");
      await writeFile(damagedFile, damaged);
      await writeFile(importAnswer, damagedFile);
      await target.page
        .getByRole("button", { name: "Import update…", exact: true })
        .click();
      await expect(
        target.page.locator(".catalogue-updates [role=alert]"),
      ).toContainText("checksum", { timeout: 60_000 });
      assert.equal(
        (await invoke(target.page, "get_catalogue_revision")).revision,
        installedRevision,
      );
      assert.deepEqual(
        await readFile(join(targetData, "catalogue.sqlite")),
        appliedBytes,
      );
      assert.deepEqual(
        await readFile(join(targetData, "user-data.sqlite")),
        beforeUser,
      );
      await target.page.evaluate(() =>
        localStorage.setItem("unlimited-ninja.ui-language", "es"),
      );
      await target.page.reload();
      await target.page
        .getByRole("button", { name: "Gestionar datos del juego", exact: true })
        .click();
      await target.page
        .getByRole("tab", { name: "Actualizaciones", exact: true })
        .click();
      await expect(
        target.page.getByRole("button", {
          name: "Guardar guía para IA…",
          exact: true,
        }),
      ).toBeVisible();
      assert.equal(target.errors.length, 0, target.errors.join("\n"));
    } finally {
      await target.close();
    }
    await writeFile(importAnswer, packageFile);
    target = await start(targetData, "recipient-reopen", {
      UNLIMITED_NINJA_TEST_IMPORT_PACKAGE: importAnswer,
    });
    try {
      assert.equal(
        (await invoke(target.page, "get_catalogue_revision")).revision,
        installedRevision,
      );
      const states = await invoke(target.page, "list_game_data_statuses");
      assert.ok(states.some((s) => s.id === "status:custom_shared_october"));
      const comparison = await invoke(
        target.page,
        "preview_catalogue_package",
        { spanish: true },
      );
      assert.equal(comparison.has_changes, false);
      assert.equal(comparison.already_applied, true);
    } finally {
      await target.close();
    }
  },
);
