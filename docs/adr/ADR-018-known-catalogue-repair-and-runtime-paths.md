# ADR-018 — Repair the known legacy catalogue in the actual desktop process

Status: accepted for Milestone 4.1. No domain or engine semantics change.

## Evidence

The user opened `target/release/unlimited-ninja-desktop.exe` from Windows. That UI showed the legacy pack: no asset references, no recorded attributes and no original prose. The files and eleven bundled resources existed. Reads/imports launched from Codex appeared to use `%LOCALAPPDATA%/com.unlimitedninja.catalogue/catalogue.sqlite`, but `GetFinalPathNameByHandleW` revealed the actual file under `Packages/OpenAI.Codex_2p2nqsd0c76g0/LocalCache/Local/…`. It contained pack 0.2.0. The previously reported manual update therefore repaired the redirected copy, not the database opened outside that package context.

Windows documents this [packaged desktop AppData redirection](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes). Environment variables and printed requested paths alone cannot prove that two launch contexts use the same file. The previous desktop tests used fresh isolated databases and only checked that the catalogue list survived reopen; they did not test the user's existing database or media again on reopen.

## Narrow repair

At desktop initialization, before read-only commands are available, recognize only the shipped `unlimited-ninja-reference` 0.1.0 pack whose five definitions, stats and empty asset manifest match the frozen baseline. The baseline documents in `src-tauri/fixtures/reference-0.1.0.json` come from the Milestone 2 commit `4bd3d4cb2c861b4b84edc7dd6bd0d2ff99db9e5e`.

Create a unique `catalogue-before-m4-1-*.sqlite` beside the database using SQLite's consistent backup API, then import the enriched embedded pack transactionally. Failure to back up prevents repair. Existing modified/custom/newer catalogues are left intact. Reopening the repaired pack does nothing. This is an explicit, bounded exception to ADR-016/017's no-reseed rule for the known installation defect, not a general updater. There are no new UI editing/import commands or network operations.

## Asset root and diagnosis

Retain `Tauri resource_dir()/assets` as the asset root (on Windows, the `assets` sibling of the executable). Manifest paths are relative to that root, never the working directory. Build/dev resource staging supplies the selected files. SQLite stores AssetIds, relationships, MIME metadata and relative paths only. No copy to AppData or new media cache is necessary for this defect. Copying an executable elsewhere still requires copying its resource directory.

`get_runtime_paths` exposes canonical physical database and asset-root paths only to the Technical view, making redirection visible. It does not expose arbitrary filesystem access. Normal startup keeps using the per-app data directory in the process's Windows context; no attempt is made to bypass Windows virtualization or merge separate user data directories.

## Presentation and validation

Keep the existing Overview/Structured/Technical layout. Render signed percentage-point additions as `+20%`/`-20%` for players, preserve exact operations in optional columns and Technical. Hide unspecified stage badges; retain actual stages. No gameplay arithmetic changes.

Regression coverage includes backup/idempotent repair, custom-data preservation, backup failure, all recorded ninja text and Natsu values after import/reimport/reopen, real image decoding after reopening from a different working directory, and automated media checks after reopen. Manual launch/close/reopen of the release executable from the user's Explorer context remains a required pending closure check; see [Milestone 4.1 status](../13-milestone-4-1-status.md).
