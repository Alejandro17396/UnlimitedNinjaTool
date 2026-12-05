import assert from "node:assert/strict";
import { link, mkdir, readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const repo = resolve(import.meta.dirname, "..");
const distribution = join(repo, "distribution/catalogue");
const readJson = async (path) => JSON.parse(await readFile(path, "utf8"));
const { files: distributionFiles } = await readJson(
  join(distribution, "integrity.json"),
);
const mediaByHash = new Map(
  Object.entries(distributionFiles)
    .filter(([path]) => path.startsWith("assets/"))
    .map(([path, hash]) => [hash, join(distribution, path)]),
);

for (const path of [
  "data/intake/package",
  "data/intake/2026-11-13-update/package",
]) {
  const intake = join(repo, path);
  const manifest = await readJson(join(intake, "catalogue.json"));
  const { assets } = await readJson(join(intake, manifest.assets_file));
  const { files } = await readJson(join(intake, "integrity.json"));
  for (const { relative_path } of assets) {
    const relative = `assets/${relative_path}`;
    const source = mediaByHash.get(files[relative]);
    assert.ok(source, `Missing versioned media for ${path}/${relative}`);
    const destination = join(intake, relative);
    await mkdir(dirname(destination), { recursive: true });
    try {
      await link(source, destination);
    } catch (error) {
      if (error.code !== "EEXIST") throw error;
    }
  }
  console.log(`Prepared ${assets.length} media entries for ${path}`);
}
