import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const repo = resolve(import.meta.dirname, "..");
const source = join(repo, "distribution/catalogue");
const [mode, path] = process.argv.slice(2);
assert.ok(
  path && ["resources", "profile"].includes(mode),
  "Usage: node tools/verify-desktop-distribution.mjs resources <resource-dir> | profile <catalogue.sqlite>",
);

const readJson = async (path) => JSON.parse(await readFile(path, "utf8"));
const manifestName = "bundled-catalogue.json";
const integrityName = "integrity.json";
const manifest = await readJson(join(source, manifestName));
const registry = await readJson(join(source, manifest.assets_file));
const { files } = await readJson(join(source, integrityName));
const required = [
  manifestName,
  manifest.stats_file,
  manifest.assets_file,
  ...manifest.content_files,
  ...registry.assets.map(({ relative_path }) => `assets/${relative_path}`),
];
for (const path of required) {
  assert.ok(Object.hasOwn(files, path), `Missing integrity entry for ${path}`);
}

if (mode === "resources") {
  async function sha256(file) {
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(file)) hash.update(chunk);
    return hash.digest("hex");
  }

  const expected = new Map(Object.entries(files));
  expected.set(integrityName, await sha256(join(source, integrityName)));
  expected.set("LICENSE", await sha256(join(repo, "LICENSE")));
  const config = await readJson(join(repo, "src-tauri/tauri.conf.json"));
  for (const [from, to] of Object.entries(config.bundle.resources)) {
    if (to === ".") continue;
    assert.ok(!expected.has(to), `Duplicate resource destination ${to}`);
    expected.set(to, await sha256(join(repo, "src-tauri", from)));
  }

  for (const [relative, hash] of expected) {
    assert.equal(await sha256(join(path, relative)), hash, relative);
  }
  console.log(`Verified ${expected.size} files in ${path}`);
} else {
  const { DatabaseSync } = await import("node:sqlite");
  const sqlite = new DatabaseSync(path, { readOnly: true });
  try {
    assert.equal(sqlite.prepare("PRAGMA quick_check").get().quick_check, "ok");
    const pack = sqlite
      .prepare("SELECT pack_id, pack_version FROM catalogue_info")
      .get();
    assert.equal(pack.pack_id, manifest.pack_id);
    assert.equal(pack.pack_version, manifest.pack_version);

    const ids = await Promise.all(
      manifest.content_files.map(async (file) => {
        const { id } = await readJson(join(source, file));
        return id;
      }),
    );
    assert.deepEqual(
      sqlite
        .prepare("SELECT id FROM catalogue_content")
        .all()
        .map(({ id }) => id)
        .sort(),
      ids.sort(),
    );
    assert.deepEqual(
      sqlite
        .prepare("SELECT id, relative_path, media_type FROM catalogue_assets")
        .all()
        .map(({ id, relative_path, media_type }) => [
          id,
          relative_path,
          media_type,
        ])
        .sort(),
      registry.assets
        .map(({ id, relative_path, media_type }) => [
          id,
          relative_path,
          media_type,
        ])
        .sort(),
    );
    console.log(
      `Verified ${ids.length} definitions and ${registry.assets.length} media entries in ${path}`,
    );
  } finally {
    sqlite.close();
  }
}
