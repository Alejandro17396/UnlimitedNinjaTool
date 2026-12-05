// Verify the distributed catalogue on a clean isolated profile using a debug verification twin.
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
const bundlePath = process.env.UNLIMITED_NINJA_BUNDLE_TEST_DIR;
assert.ok(
  bundlePath,
  "Set UNLIMITED_NINJA_BUNDLE_TEST_DIR to a prepared full bundle",
);
const bundle = resolve(bundlePath);
const executable = join(bundle, "verification-debug.exe");
assert.ok(
  (await readFile(executable)).includes(
    Buffer.from("UNLIMITED_NINJA_TEST_DATA_DIR"),
  ),
  "Verification requires a debug binary with profile isolation",
);
const manifest = JSON.parse(
  await readFile(join(bundle, "bundled-catalogue.json"), "utf8"),
);
const assets = JSON.parse(
  await readFile(join(bundle, manifest.assets_file), "utf8"),
);
const counts = {
  ninja_definition: 0,
  equipment_set_definition: 0,
  accessory_set_definition: 0,
};
for (const path of manifest.content_files) {
  counts[JSON.parse(await readFile(join(bundle, path), "utf8")).kind]++;
}
await mkdir(join(root, "target"), { recursive: true });
const suite = await mkdtemp(join(root, "target/bundled-catalogue-desktop-"));
const data = join(suite, "profile");
console.log(`Bundled catalogue evidence: ${suite}`);
const invoke = (page, command, args = {}) =>
  page.evaluate(
    ({ command, args }) => window.__TAURI_INTERNALS__.invoke(command, args),
    { command, args },
  );

async function start(name) {
  const listener = createServer();
  listener.listen(0, "127.0.0.1");
  await once(listener, "listening");
  const port = listener.address().port;
  await new Promise((done) => listener.close(done));
  const child = spawn(executable, [], {
    cwd: suite,
    windowsHide: true,
    stdio: ["ignore", "pipe", "pipe"],
    env: {
      ...process.env,
      UNLIMITED_NINJA_TEST_DATA_DIR: data,
      WEBVIEW2_USER_DATA_FOLDER: join(suite, "webview"),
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
  let browser;
  try {
    const endpoint = `http://127.0.0.1:${port}`;
    const deadline = Date.now() + 120_000;
    let ready = false;
    while (Date.now() < deadline) {
      assert.equal(child.exitCode, null, output);
      try {
        ready = (
          await fetch(`${endpoint}/json/version`, {
            signal: AbortSignal.timeout(500),
          })
        ).ok;
      } catch {
        /* Starting. */
      }
      if (ready) break;
      await delay(200);
    }
    assert.ok(
      ready,
      `WebView2 DevTools did not listen at ${endpoint}. ${output}`,
    );
    browser = await chromium.connectOverCDP(endpoint);
    const page = browser.contexts()[0].pages()[0];
    await page.waitForURL(/tauri\.localhost/, {
      waitUntil: "domcontentloaded",
      timeout: 120_000,
    });
    const paths = await invoke(page, "get_runtime_paths");
    assert.ok(
      paths.database
        .replace(/^\\\\\?\\/, "")
        .toLowerCase()
        .startsWith(data.toLowerCase()),
      JSON.stringify(paths),
    );
    return {
      page,
      async close() {
        await page.screenshot({ path: join(suite, `${name}.png`) });
        await browser.close();
        if (child.exitCode === null) {
          const exit = once(child, "exit");
          child.kill();
          await exit;
        }
        await writeFile(join(suite, `${name}.log`), output);
      },
    };
  } catch (error) {
    await browser?.close();
    if (child.exitCode === null) child.kill();
    throw error;
  }
}

test(
  "full bundled catalogue: clean first run, media, empty user data and reopen",
  { timeout: 240_000 },
  async () => {
    let app = await start("first-run");
    let catalogueBefore;
    let userBefore;
    try {
      const audit = await invoke(app.page, "audit_catalogue");
      assert.equal(audit.catalogue.ninjas, counts.ninja_definition);
      assert.equal(
        audit.catalogue.equipment_sets,
        counts.equipment_set_definition,
      );
      assert.equal(
        audit.catalogue.accessory_sets,
        counts.accessory_set_definition,
      );
      assert.equal(audit.catalogue.assets, assets.assets.length);
      assert.equal(
        audit.summary.errors,
        0,
        JSON.stringify(audit.findings.filter((f) => f.severity === "ERROR")),
      );
      assert.deepEqual(await invoke(app.page, "list_saved_ninja_builds"), []);
      const decoded = await app.page.evaluate(
        () =>
          new Promise((done) => {
            const img = new Image();
            img.onload = () => done(img.naturalWidth > 0);
            img.onerror = () => done(false);
            img.src =
              "http://catalogue-asset.localhost/asset%3Anatsu%3Aportrait";
          }),
      );
      assert.ok(
        decoded,
        "Bundled portrait must resolve from the extracted folder",
      );
      await app.page
        .getByRole("button", { name: "Manage Game Data", exact: true })
        .click();
      await app.page.getByRole("tab", { name: "Updates", exact: true }).click();
      await expect(
        app.page.getByRole("button", {
          name: "Export catalogue…",
          exact: true,
        }),
      ).toBeEnabled();
      catalogueBefore = await readFile(join(data, "catalogue.sqlite"));
      userBefore = await readFile(join(data, "user-data.sqlite"));
      await writeFile(
        join(suite, "first-run-audit.json"),
        JSON.stringify(audit, null, 2),
      );
    } finally {
      await app.close();
    }
    app = await start("reopened");
    try {
      assert.equal(
        (await invoke(app.page, "list_ninjas")).length,
        counts.ninja_definition,
      );
      assert.deepEqual(
        await readFile(join(data, "catalogue.sqlite")),
        catalogueBefore,
      );
      assert.deepEqual(
        await readFile(join(data, "user-data.sqlite")),
        userBefore,
      );
    } finally {
      await app.close();
    }
  },
);
