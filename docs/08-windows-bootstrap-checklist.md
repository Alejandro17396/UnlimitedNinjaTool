# 08 — Windows Bootstrap Checklist

Purpose: ordered checklist for the first development session on the Windows PC. Do **not** install Android/iOS/mobile tooling yet.

## Phase A — Inspect existing machine

Before installing anything, check:

```powershell
winget --version
git --version
node --version
npm --version
rustc --version
cargo --version
```

Also check whether Visual Studio / Build Tools are already installed.

Do not reinstall tools that are already healthy.

## Phase B — Required Windows/Tauri prerequisites

Tauri 2 on Windows requires the Microsoft C++ build toolchain and WebView2. On modern Windows versions WebView2 is normally already present.

Install/confirm:

1. **Microsoft C++ Build Tools** with the **Desktop development with C++** workload.
2. **Rust through rustup**, using the stable MSVC toolchain.
3. **Node.js LTS** for the React frontend.
4. **Git** if not already available.

After environment-changing installations, restart the terminal; reboot only if an installer or environment issue requires it.

Useful checks:

```powershell
rustup default stable-msvc
rustc --version
cargo --version
node --version
npm --version
git --version
```

## Phase C — Repository creation

Create a dedicated project directory and initialize Git.

Expected high-level layout:

```text
unlimited-ninja/
  crates/
  data/
  docs/
  schemas/
  tools/
```

Copy the current specification/data fixtures into the repository before implementation so that the project starts with its documentation and tests beside the code.

## Phase D — Rust workspace

Create the root Cargo workspace and these first crates:

```text
crates/domain
crates/engine
crates/application
```

Do not create `optimizer` yet.

`persistence` may be created after the core fixture/evaluator milestone; SQLite is not required for the first Rust tests.

Recommended dependency direction:

```text
domain <- engine <- application
```

No reverse dependency.

## Phase E — First implementation order

1. IDs/enums/basic domain types.
2. `serde` deserialization for the current fixture shape.
3. Load Natsu/Nezuko/Shodai/Yin-Yang/Senju fixtures.
4. Awakening resolution.
5. Equipment/accessory static-bonus resolution.
6. Target filtering required by current static tests.
7. Ledger model.
8. Port current reference tests to Rust.
9. Add a tiny debug CLI/example that prints one evaluation result.

## Phase F — Quality gate before UI

Run:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

Do not start meaningful React/Tauri UI work until the Rust core passes the agreed fixture tests.

## Phase G — Tauri/React vertical slice

Only after the core milestone:

1. create React + TypeScript frontend;
2. initialize Tauri 2;
3. expose one thin command such as catalogue/read or fixture evaluation;
4. render the returned data in a deliberately minimal screen;
5. prove the complete UI -> Tauri -> Rust -> result path;
6. then begin catalogue/build-editor UX.

## Explicitly deferred

Do not install/configure these during the first desktop milestone unless a real need appears:

- Android Studio / Android SDK / NDK;
- iOS tooling;
- mobile Tauri targets;
- optimizer-specific libraries;
- cloud/backend services;
- login/authentication infrastructure.

## Official references checked when this document was written

- Tauri 2 prerequisites: https://v2.tauri.app/start/prerequisites/
- Rust installation: https://www.rust-lang.org/tools/install
- Node.js downloads: https://nodejs.org/en/download
