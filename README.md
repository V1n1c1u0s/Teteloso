# teteloso

**teteloso** is a local-first productivity dashboard built with Next.js, TypeScript, Rust, and Tauri. The initial dashboard is in Brazilian Portuguese (`pt-BR`).

> **Scaffold status:** Browser mode uses seeded in-memory data. The Tauri shell currently exposes a system-health command, while encrypted SQLite and migration `v1` are scaffolded but are not yet connected to dashboard reads/writes. Secure database-key management is not implemented, so no database key or environment variable is needed to run the current scaffold.

## Prerequisites

- Node.js **22.12 or newer** and npm.
- Rust stable toolchain and Cargo (install with [rustup](https://rustup.rs/)).
- Tauri CLI v2 for desktop development and packaging:

  ```sh
  cargo install tauri-cli --version "^2" --locked
  ```

- Tauri platform build dependencies:
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`).
  - **Windows:** Microsoft C++ Build Tools and WebView2 Runtime.
  - **Linux:** Tauri's WebKitGTK and GTK build dependencies. See the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/) for the package names for your distribution.

## Install dependencies

From the repository root:

```sh
npm --prefix src ci
```

Cargo downloads and compiles Rust dependencies the first time you run a Rust or Tauri command.

## Run in a browser

```sh
npm --prefix src run dev
```

Open [http://localhost:3000](http://localhost:3000). Browser mode automatically uses the in-memory dashboard gateway; changes made in this mode are not persisted across page reloads.

## Run the desktop app

From the repository root:

```sh
cd src-tauri
cargo tauri dev
```

Tauri starts the Next.js development server using the configured `beforeDevCommand` and opens the desktop window. In the current scaffold, dashboard task and notification data remains seeded; encrypted SQLite is not yet wired into the app startup or UI.

## Build the desktop app

From the repository root:

```sh
cd src-tauri
cargo tauri build
```

The build runs the Next.js static export automatically and bundles it with the Rust application. Bundle output is placed under `src-tauri/target/release/bundle/` for the current platform.

To build just the frontend static export:

```sh
npm --prefix src run build
```

The export is written to `src/out/` and used by the Tauri configuration. `npm run start` is not the production serving path for this static export; use the Tauri bundle for desktop distribution.

## Run checks

From the repository root:

```sh
npm --prefix src run typecheck
npm --prefix src test
npm --prefix src run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml
```

The TypeScript tests cover the in-memory gateway. Rust tests cover domain progress rules, encrypted SQLite migration `v1`, and rejection of an incorrect database key.

## Project layout

- `src/` — Next.js presentation, TypeScript DTOs, application gateway contracts, and browser/Tauri adapters.
- `src-tauri/src/domain/` — Rust entities and business rules.
- `src-tauri/src/application/` — Use cases and repository/system-health ports.
- `src-tauri/src/infrastructure/` — SQLCipher-backed SQLite setup and versioned migrations.
- `src-tauri/src/interfaces/` — Tauri command and DTO adapters.
- `public/assets/brand/` — Existing runtime brand assets.

Next steps for a fully local-first application are secure OS-backed key storage, connecting Rust use cases and repositories to Tauri commands, and exercising persisted dashboard flows end to end.
