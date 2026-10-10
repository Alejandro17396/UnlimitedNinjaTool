# Custom status registration through Game Data Manager

Implementation authorized on 2026-10-10. This delivers descriptive status authoring;
registering a state does not invent mechanics or certify calculation support.
Manually accepted by the user on 2026-10-10; status management is closed, including the original/help-only editing follow-ups.
Follow-up: [original status editing](2026-10-10-original-status-editing.md) enables
editing the existing registry entries; the earlier read-only limitation below is superseded.
Feature branch: `codex/gdm-custom-statuses`; commit subject:
`feat(game-data): register custom status help and defaults`.

## Use

Open Manage Game Data, enable editing, and select Statuses. Create a status with a
unique name, description, optional PNG/JPEG icon, category, aliases, default strength
and removal policy. Insert `{value}%` wherever the effective percentage belongs in
the description. A state without a numerical strength can leave the default blank.
Preview the tooltip, validate, and apply. Existing built-in states remain read-only.

In a Ninja, Equipment Set or Accessory Set draft, add a status application under
the relevant effects and choose the registered state. An empty strength uses its
default; an explicit value, including zero, overrides it. Application chance is a
separate field. The editor retains source text, target, timing and advanced fields.
Free source text also recognizes the registered name and aliases. Structured
effects resolve through the stable status ID, independently of the displayed name.

The library tooltip shows the image, description and effective strength. Updating
the registration refreshes help without restarting. Names and aliases are unique
against both the mechanics registry and the bundled contextual-help vocabulary.
Do not remove a name/alias still used in free text without updating that text.

## Persistence and compatibility

Optional `StatusDefinition.help` contains `category`, `description` and optional
`icon_asset_id`; existing status fields hold identity, aliases, removal policy and
default magnitude. Custom IDs use `status:custom_` and cannot be changed on edit.
New registrations have no mechanics and no inferred control function, even when
their descriptive category is Control. Content may reference them with APPLY_STATUS
and `calculation_support: NONE`; no combat simulation is added.

Help is stored in the existing catalogue stats document in SQLite. Icons use the
existing staged, content-addressed asset pipeline. Normal GDM transactions provide
revision checks, backups, asset installation and cache invalidation. No database
migration, bundled-pack edit or saved-build schema change is required. Imports,
package updates, audits, portrait removal and content deletion preserve status icons
still in use. Deletion refuses references in structured content or matching source
text, including archived content. Physical icon files are retained for backup restore.

The feature commit deliberately excludes earlier uncommitted EN/ES work. The feature
has English and Spanish form strings and uses the existing locale export; its clean
HEAD-based frontend is independently type-checked. The workspace's existing language
switch is also exercised when available.

## Validation

- Frontend suite: 625 tests passed; latest focused status/help checks: 27 passed.
- Full Rust workspace suite: 1,041 passed, zero failed, 28 intentionally ignored;
  includes 10 new application regressions and one persistence/backup regression.
- Final Clippy `--workspace --all-targets -- -D warnings`, Rust formatting,
  feature Prettier checks and TypeScript passed. The HEAD-based feature-only frontend
  also passed TypeScript and all 27 focused status/help tests independently.
- Tauri debug and optimized release builds passed. The ordinary executable is
  `target/release/unlimited-ninja-desktop.exe`.
- Real Tauri/WebView2 smoke: native icon picker, validate/apply, create referencing
  Ninja/Equipment/Accessory content, restart, default and explicit tooltips, edit,
  reference-protected deletion and backup restoration. Saved user-data SQLite bytes
  are unchanged. Runs use disposable test profiles under `target/statuses-desktop-*`.
  Final screenshots and verification are in `target/statuses-desktop-RQaQ1Q`.
- Reproduce desktop check after a debug build with
  `node --test tools/statuses-desktop-smoke.mjs`. It opens its own isolated profile.

Generated executables, test profiles, screenshots and working snapshots are excluded
from Git. The ordinary release executable is rebuilt for use; personal catalogue
content is not modified by this implementation or its tests.
