<p align="center">
  <img src="public/assets/brand/brand-lockup-teteloso.svg" alt="teteloso — productivity, in focus" width="420" />
</p>

<h1 align="center">Your work, in focus.</h1>

<p align="center">
  A local-first productivity dashboard for seeing what matters, tracking progress, and keeping your day moving.
  <br />Built with Tauri, Rust, Next.js, and TypeScript. Interface language: Brazilian Portuguese.
</p>

<p align="center">
  <a href="#preview">Preview</a> ·
  <a href="#get-started">Get started</a> ·
  <a href="#project-structure">Project structure</a>
</p>

## Preview

<p align="center">
  <img src="data/raw/ui/teteloso_interface.png" alt="teteloso dashboard design preview showing task metrics, charts, calendar, and notifications" width="1000" />
</p>

<p align="center"><em>Dashboard design preview</em></p>

## What is teteloso?

teteloso is a desktop-first productivity app designed around a clear, at-a-glance view of your work. Its dark interface brings task progress, upcoming plans, and system status together in one place.

### At a glance

- **A focused dashboard** with task metrics, progress visualizations, category summaries, and system status.
- **Your day in view** with a calendar, upcoming tasks, and notifications.
- **Fast navigation** with global task search using <kbd>Ctrl</kbd> + <kbd>K</kbd>.
- **A local-first foundation** with a Rust/Tauri desktop shell and SQLCipher-backed SQLite scaffold.
- **A pt-BR interface** designed for a polished, responsive desktop experience.

> **Development status:** The dashboard currently runs with seeded in-memory data in browser mode. Encrypted SQLite and its initial migration are scaffolded, but persistent desktop dashboard flows are still in development. The preview above illustrates the dashboard design.

## Get started

### Requirements

- Node.js **22.12 or newer** and npm
- Rust stable toolchain and Cargo ([install Rust](https://rustup.rs/))
- Tauri CLI v2 and the platform prerequisites from the [Tauri setup guide](https://v2.tauri.app/start/prerequisites/)
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`)
  - **Windows:** Microsoft C++ Build Tools and WebView2 Runtime
  - **Linux:** WebKitGTK, GTK, and other distribution-specific Tauri dependencies

Install the Tauri CLI if you don't have it already:

```sh
cargo install tauri-cli --version "^2" --locked
```

### Install dependencies

From the repository root:

```sh
npm --prefix src ci
```

Cargo fetches and builds the Rust dependencies the first time you run a Rust or Tauri command.

### Run in a browser

```sh
npm --prefix src run dev
```

Open [http://localhost:3000](http://localhost:3000). Browser mode uses an in-memory data gateway; changes are not persisted after the page reloads.

### Run the desktop shell

From the repository root:

```sh
cd src-tauri
cargo tauri dev
```

Tauri starts the configured Next.js development server and opens the desktop window.

### Build

Build the desktop app from `src-tauri/`:

```sh
cd src-tauri
cargo tauri build
```

The build exports the frontend and packages it with the Rust application. Bundles are written under `src-tauri/target/release/bundle/`.

To build only the frontend:

```sh
npm --prefix src run build
```

The static export is written to `src/out/`.

## Development checks

Run these from the repository root:

```sh
npm --prefix src run typecheck
npm --prefix src test
npm --prefix src run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml
```

## Project structure

```text
src/                         Next.js UI, TypeScript contracts, and gateways
src-tauri/src/domain/        Rust domain entities and business rules
src-tauri/src/application/   Use cases and repository ports
src-tauri/src/infrastructure/ Persistence and system integrations
src-tauri/src/interfaces/    Tauri commands and DTO adapters
public/assets/brand/         Runtime logo and mascot assets
data/raw/ui/                 Dashboard design reference
```

## Built with

| Layer | Technology |
| --- | --- |
| Desktop | [Tauri 2](https://v2.tauri.app/) |
| Backend | [Rust](https://www.rust-lang.org/) |
| Frontend | [Next.js](https://nextjs.org/), [React](https://react.dev/), and TypeScript |
| Local persistence foundation | SQLite with SQLCipher |

---

<p align="center"><sub>Made for calmer, clearer work.</sub></p>
