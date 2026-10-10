# Help entries missing from Game Data Manager

Attack Reduction was reserved by the built-in help catalogue but absent from the
mechanical status registry. Creation therefore correctly rejected a duplicate name,
while Game Data Manager could neither find nor edit the existing help entry.

Status listing now joins stored status definitions with unrepresented built-in help
entries. Canonical bindings avoid duplicate rows for entries such as Charm. Reading
the list does not write to the catalogue or infer any mechanics. Help-only originals
retain their existing guide/help identity, aliases, description, default strength,
removal policy and bundled image, and can be searched and edited like other originals.

Applying the first edit persists a descriptive definition through the existing GDM
transaction. Subsequent edits reuse the same identity; original deletion remains
blocked. The persisted definition is available to content authoring, without inferred
mechanics/control functions. Frontend help overrides preserve the original recognition
classification and source bindings. Explicit source strength, including zero, takes
precedence over the edited default.

Validation: all built-in help entries have exactly one matching GDM row; every formerly
missing entry can be saved with its original icon and no mechanics; Attack Reduction
can be edited repeatedly with the user's name/alias/default/description. Persistence
checks restart and backup restoration for both Seal and Attack Reduction. Frontend
checks cover search, edit preload, immutable identity, icon retention, original
recognition and default/source percentage precedence. TypeScript and 31 focused
frontend tests also pass against a clean feature snapshot without the unrelated
pending EN/ES edits. Targeted Rust tests pass (14 application and 2 persistence);
Clippy for both crates and all their targets passes with warnings denied.

Real WebView2 verification passed: searching Attack finds Attack Reduction, editing
name/alias/description/default 20% succeeds, and reopening preserves its identity,
original image and exactly one row among the 104 entries. Saved user-data bytes stay
unchanged. Evidence: `target/statuses-desktop-GdPsCV`. The existing original-state and
custom-state native flows also passed with the same debug build
(`target/statuses-desktop-o1cybs`); the initial new test's prefilled Aliases selector
was corrected before its passing rerun.

Personal user data is excluded from tests; use the isolated debug profile in
`node --test tools/statuses-desktop-smoke.mjs`. The ordinary release executable is
rebuilt with `--features custom-protocol` for delivery. Manual user review passed on 2026-10-10; the user requested closure. Implementation commit: `dc34bc2`.
