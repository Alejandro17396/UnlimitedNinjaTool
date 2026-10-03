# Library pagination — accepted and closed

Implemented 2026-10-03 at the user's request. Six entries per page in the main Ninja, Equipment and Accessory libraries, replacing the scrolling catalogue lists. **Accepted by the user after manual testing and formally closed on 2026-10-03.** Closure commit: `feat(catalogue): close library pagination follow-up`. Existing M9.1 and Intake work remains preserved outside this closure.

## Behavior and scope

- Search still checks every summary in the category before pagination, with the same case-insensitive substring matching and whitespace trimming. Every search edit resets to the first matching page. The count is the total matching entries, not the visible six. Empty results display the existing message without a pager.
- Previous / Page X of Y / Next replace the visible entries. Boundaries are disabled; the last page contains only its actual entries. Existing ordering and ID-based selection remain; shared names are not collapsed.
- Successfully loaded summaries, query, page and selected ID are kept separately per category in the App's session. Revisiting a loaded library does not fetch its list again or display Loading catalogue. First visits still load normally. A restart reads fresh data. Details retain their existing read/retry lifecycle and are not cached by this change.
- The main list pane has no scrolling. Six fixed grid slots shrink with the available height; paging controls remain visible. Long names use two lines at normal heights and an ellipsis at compact heights, with the complete name available on hover and to accessibility APIs. The detail pane retains scrolling for long fichas.
- No transitions move focus or scroll automatically. Builder libraries, Ninja selector, generators, engines, APIs, catalogue contents, user data and Intake are outside this change.

## Verification

- Frontend: 288 tests pass across 13 files. Five added cases cover all three libraries, global search beyond the current page, search reset, last partial pages, empty results, session cache/navigation and distinct same-name IDs.
- TypeScript and production frontend build pass; changed frontend and desktop test files pass Prettier.
- Native WebView2/Tauri tests use a new isolated SQLite profile with 14 synthetic definitions per category. All three show six items, find entry 14 from another page, open its detail, retain navigation on revisits and leave the test catalogue byte-identical. All rows and paging buttons fit without list scrolling at 1280×810 and 900×560 content viewports. Captures in `target/desktop-smoke-KbcXU0/` were visually inspected at both sizes. The final full desktop suite passes **15/15**, with captures in `target/desktop-smoke-ayC23r/`.
- The existing desktop test's Next assertion is now scoped to Catalogue entry to distinguish effect-table pagination from the library's new controls. The complete search/details/ledger/reopen scenario passes along with all existing Builder, persistence and Generator scenarios.
- Both debug and optimized release executables were rebuilt successfully with the final interface. Both normal launch paths keep their existing database/profile behavior; the existing shortcut points to release.

## Acceptance and closure

The user confirmed: “cierra el milestone ya lo he probado y esta bien”. This accepts and closes the library pagination follow-up. Use the existing `Unlimited Ninja Tool.lnk` or `target/release/unlimited-ninja-desktop.exe`. The closure contains only pagination, its tests and its acceptance documentation; pre-existing Intake and M9.1 work is not included or automatically closed. No new milestone is started.
