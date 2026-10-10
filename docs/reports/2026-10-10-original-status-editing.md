# Editing original statuses

Authorized follow-up to custom status registration on 2026-10-10. Original states
in Game Data Manager now have Edit status, with their current name, description,
aliases, category, default strength, removal policy and image preloaded. Editing
requires data editing to be enabled, server validation and Apply confirmation.
The original ID stays immutable. Deletion of originals and unification of removal
policies remain outside this follow-up; existing custom deletion is unchanged.

The original help description/image is joined to the mechanics identity through
the existing canonical help bindings. First save stores a local help override in
the catalogue stats document. It preserves the original status's full mechanics
and control function; editing category does not rewrite either. Changes to default
strength/removal policy remain explicit user changes and can influence existing
consumers of those fields. Existing source-level values continue to override defaults.

Optional `StatusHelp.builtin_icon` retains the original bundled image without
duplicating it into user assets. Replacing it uses normal staged PNG/JPEG handling;
removing it records an empty image rather than silently restoring the original.
All older catalogue definitions and custom status drafts remain readable.

Runtime help overrides replace the original entry, rather than adding a competing
recognition pattern. Canonical IDs, guide IDs, aliases and explicit source bindings
all resolve the edited help. Original partial descriptions remain available unless
the description is changed. Original contextual defaults remain available when the
mechanics registry has no numeric default (Strong State and Untreatment State), without
silently changing their mechanical defaults on a description/image edit. Unedited
original help is left intact. Catalogue backups,
revision checks, package merge behaviour and user-data isolation use the existing GDM
transaction path. Manually accepted by the user on 2026-10-10; this follow-up is closed.

Validation covers all 56 original registrations, preservation of mechanics/control,
immutable IDs, name conflicts, icon retention/removal and stale revisions; persistence
checks original edits through restart and restoration before/after the edit. Frontend
checks include original edit availability, prefilled description/image, protected ID,
canonical/guide/scoped help refresh and unchanged deletion restrictions.

Real WebView2 verification edits the bundled Seal state, preserves its original
image and CC application metadata, reopens an existing Ninja and checks the edited
tooltip after restart. It creates no new states and uses an isolated test profile.
Saved user-data bytes are compared before/after, and the original backup is restored.
Run `node --test tools/statuses-desktop-smoke.mjs` after a debug build.

Completed checks: 1044 workspace Rust tests passed (28 ignored), 626 frontend tests,
30 focused tests against the final isolated
feature snapshot, TypeScript compilation, formatting and workspace Clippy with warnings
denied. Both native WebView2 tests passed; evidence is in
`target/statuses-desktop-alnWcf`. Debug and ordinary release builds succeeded.

The ordinary release executable is rebuilt for review. No personal catalogue content
is edited by development tests. Earlier unrelated EN/ES changes stay outside this commit.
