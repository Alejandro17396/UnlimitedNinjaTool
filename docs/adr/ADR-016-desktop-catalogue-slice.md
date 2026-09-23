# ADR-016 — Desktop catalogue slice

Status: accepted for Milestone 3; refines ADR-011/012, without changing game rules.

- `frontend/` contains React/TypeScript; `src-tauri/` is a workspace crate composing application and persistence. No SQL or game calculations in JavaScript.
- Application query functions return presentation DTOs: summaries, labelled structured sections and explicit ledger rows. Domain extensions are not automatically exposed as a complete entity contract. Structured sections preserve effect parameters without interpreting them in React.
- Six read commands list/get the three catalogue kinds. A seventh runs the existing Natsu AW2 reference case against the current SQLite snapshot. This is a fixed demonstration, not a build editor or evaluator API accepting arbitrary game inputs.
- The executable embeds the five validated JSON definitions, stats and demonstration case. On first use only, it creates `catalogue.sqlite` in Tauri's per-application local data directory and imports transactionally. Existing catalogues are validated and never silently replaced. Embedded files are bootstrap data, not an update mechanism.
- A mutex serializes access to the SQLite connection. Commands execute blocking database work off the UI thread. Errors cross IPC as codes and messages; initialization errors remain renderable in the UI.
- Asset DTOs carry explicit entity/asset IDs, roles, media types and relative paths. The UI shows placeholders; it does not resolve paths or read media files.
- No new migration or domain schema is needed. Catalogue persistence and evaluator semantics remain those of Milestone 2.
- Windows executable smoke tests attach to its real WebView2 using Playwright/CDP. Debug builds alone accept a test data directory override; release builds ignore it. The runner uses isolated data/profiles and a temporary loopback port, not mocks or the user's normal catalogue.
