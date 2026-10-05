# Collections / Generation Pools

Date: 2026-10-05. Implementation on `feat/milestone-1-rust-core`, based on
`5a54add67038a75f8dd44093efe3c3f0165471cc`. Accepted and closed after the user's manual test.
Closure commit: `feat(collections): add generation pools` (resolve the full hash with Git).
Decision: [ADR-037](adr/ADR-037-collections-generation-pools.md).

## User contract

A Collection persists the candidates a user permits in future Generator searches. Each Collection
contains only Ninjas, Equipment sets, or Accessory sets. It is separate from a Saved Loadout or Saved
Ninja Build, which stores a concrete configuration. Names and groupings are chosen by the user;
membership is explicit, not another semantic filter. One entity can belong to several Collections.

The Collections view creates, renames and deletes Collections, shows their contents, and adds/removes
members. Library entity details and the shared Equipment/Accessories Builder Libraries offer
Add to Collection. From a piece card, the action adds the whole set. No piece inventory or quantities
are stored, and adding a member neither equips it nor saves a build.

Equipment and Accessories membership stores a set ContentId and one stage policy:

- `ALL_REGISTERED_STAGES`: every stage registered for that set in the current catalogue. A later
  catalogue can introduce further stages.
- `EXACT_STAGE`: exclusively the stored stage. R1 does not include BASE or R2. `UNSPECIFIED` is a
  catalogue stage, not a request to invent a progression.

Ninja membership stores only its ContentId. Role, manual selection, Awakening and Nature remain search
settings. Statistics, definitions, bonuses, pieces and loadouts are never copied into Collections.
The engine's existing bonus-stage resolution still applies; an exact piece stage does not redefine
threshold or paired bonus semantics.

Names are unique within a domain. Exterior whitespace is trimmed; uniqueness uses NFC normalization,
Unicode lowercase and NFC again. Capitalization is preserved for display and accents remain significant.
`Owned` may exist once in each domain. Repeated membership is idempotent; changing stage policy is an
explicit operation.

## Architecture and persistence

```
Library / Collections manager -> user-data.sqlite
Candidate Source (All or Collection) -> application resolution against catalogue snapshot
  -> effective explicit pool -> existing criteria/scopes/patterns/relevance -> engine
```

| Layer | Responsibility |
| --- | --- |
| `domain::collection` | CollectionId, domain, members and stage policies. |
| `application::collections` | CRUD use cases, write validation and current availability DTOs. |
| `application::candidate_source` | CandidateSource, missing-reference diagnostics, FrozenPool and expansion into engine selections. |
| `application::user_data` | CollectionRepository and in-memory reference adapter. |
| `persistence::user_data` | SQLite adapter; user migration 005. |
| `src-tauri::collections`, `generators`, `stat_maximum` | Thin commands, shared immutable snapshot, source resolution before solver work. |
| React | Collections manager, AddToCollection drawer, CandidateSourceSelect, source and frozen-pool transport. |

Migration `user/005_collections.sql` adds `collections` and `collection_members` to the independent
`user-data.sqlite`. The head has an opaque local ID, domain, name/key and timestamps. Members store
only ContentId, policy, exact stage where applicable, and presentation order. The primary key prevents
duplicate ContentIds within a Collection; deleting its head cascades only its own memberships. Writes
are transactional. No foreign key links membership to the catalogue; migrations 001–004 and their saved
data remain intact. There is no membership revision.

Application checks domain and currently registered stages when adding/changing membership. Reads
are tolerant of catalogue drift: missing IDs and unavailable exact stages remain persisted and visible.
10 saved / 8 usable means generating with those 8 and showing 8/10. The other references recover
automatically when their IDs/stages return. No substitution by name or automatic cleanup occurs.
Zero usable candidates blocks Generate and Maximum and returns `POOL_EMPTY` at resolution. A missing
Collection returns `NOT_FOUND`; wrong domain returns `INVALID_COLLECTION`. None falls back to All.

## Generator integration

Equipment and Accessories forms default to All, preserving the catalogue-pool producer and existing
criteria. Collection resolution selects sets and allowed stages before expanding piece candidates and
building any combinatorial solver state. Full catalogue definitions stay available to semantic type and
bonus resolution. Equipment compositions offered by Options follow the number of allowed sets;
Accessories keeps contribution source (`SET_BONUSES`/`TOTAL_ACCESSORY`) separate from Candidate Source.
Patterns, scopes, include/exclude, requirements and relevance retain their existing meaning.

Ninja Generator has three independent Candidate Sources. Ninja candidates are
`Source ∩ Role ∩ Manual`: no later restriction can add a Ninja outside Source. Any role imposes no
role restriction; manual OFF imposes no manual restriction, while manual ON with an empty list leaves
zero candidates. Equipment/Accessories sources resolve independently to explicit pools before the
existing Ninja search is prepared. Awakening/Nature choices are unchanged.

Options uses the selected pool for sizes, search-space estimates, identity and Equipment compositions;
semantic statistic definitions retain catalogue-wide meaning. Single-Stat Maximum resolves the form's
current source at request time and its witness stays within that pool. Its API also accepts a frozen pool
for callers tied to existing results. It does not maximize across the three Ninja domains together.

## Search stability

Equipment/Accessories first pages return `pool: { frozen, info }`. A restricted frozen pool contains
set IDs and the explicit stages resolved at start, independent of Collection identity or current
membership. Later page and profile-variant requests carry that frozen pool with the original query.
Session keys include the query, pool and catalogue; a discarded session is rebuilt from the original
pool. Editing, renaming or deleting the Collection cannot widen or change the existing search.
The UI keeps the options needed to show results across navigation even if their Collection is deleted;
new searches remain blocked until the user explicitly chooses a usable source.

The catalogue snapshot is immutable throughout a running application. `ALL` identifies that whole
snapshot and uses the same catalogue producer as before. Frozen pools do not persist search history
across app restarts or promise reproducibility across a changed catalogue.

Ninja sessions retain the resolved explicit query and existing family/profile/concrete caches. Later
operations use session identity only. `SESSION_EXPIRED` remains the response to an expired Ninja
session; no transparent reconstruction has been added.

## Limits and validation

V1 selects one Collection per domain; no union/intersection operations between Collections, automatic
role-based Collections, ownership inventory by piece, synchronization, export/import, or persisted
Generator sessions. The separation of source resolution from explicit pools leaves room for later
source expressions without changing the engine's contract. Collections constrain candidates, never
implement a parallel criterion system or change ranking/work caps.

Regression coverage compares Collection generation with independently supplied explicit pools,
checks All against catalogue pools, exact stages including UNSPECIFIED, missing-reference recovery,
live and rebuilt Equipment/Accessories sessions, variants, Maximum and Ninja intersections. SQLite
tests check migration preservation, reopen, names, domain shape, idempotency and adapter agreement.
Frontend tests cover management, source loading/failure, empty/deleted sources, source transport,
frozen pages/variants and access to existing results after navigation and Collection deletion.

Run the standard gates: `cargo fmt --all -- --check`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets -- -D warnings`, `npm test`, `npm run format:check`,
`npm run build`. Desktop smokes use a freshly built DEBUG binary and an isolated temporary data
directory; never launch a release executable with the test-data override or use the user's real profile.

Validation completed on 2026-10-05:

- `cargo test --workspace`: **681 passed, 15 ignored**, no failures. The ignored cases retain their
  existing opt-in status (larger differential/production runs).
- Rust formatting and `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- TypeScript and `npm test`: **435 tests passed in 22 files**.
- `npm run format:check`, `npm run build` and Tauri DEBUG build without bundling: passed. Vite retains
  its large-chunk advisory; it is not a build failure.
- Real desktop Collections and All/Single-Stat Maximum smokes: **2 passed**, using the reference
  catalogue in isolated profiles. Collection CRUD/stages, empty/deleted refusal, live/rebuilt pages,
  frozen variants and Maximum, and access to old UI results were verified over real IPC/SQLite.
- Ninja Generator Intake UI smoke: **1 passed**, including all result levels, pagination and layout,
  in another isolated profile. Its startup wait uses DOM readiness rather than waiting for all media
  to finish loading.

The inherited six Generator assertion failures were legitimate transport-contract updates. The full
initial run additionally exposed five ambiguous Library queries and a Collection test mock aliasing
stored objects. Those tests now distinguish the new actions and model serialized IPC responses.
The continuation also repaired stale source descriptions in Ninja, kept existing Equipment/Accessories
results accessible after deleting their Collection and navigating back, blocked Maximum while source
resolution is unavailable, and retained a newly created Collection if its subsequent add operation fails.
Pool summaries name the selected Collection, retain All's previous wording, and hide stale form pool
counts when options cannot be read. Existing frozen results remain available independently.

Final diff reviewed with the inherited implementation retained. No reset/stash/clean, real-profile
test, catalogue content edit or OpenSpec change. The user verified creation, domain separation,
Library additions, membership management, Generator sources and general UI behavior without blockers,
and authorized the closure commit. Further Library filters and member-to-detail navigation are separate
future UX work. Validation logs are local artifacts under `target/collections-validation-2026-10-05/`.
