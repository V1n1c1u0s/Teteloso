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
  <a href="#security-backup--recovery">Security &amp; Backup</a> ·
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

- **Six integrated views** — Dashboard, Tarefas, Agenda, Notificações, Relatórios, and Configurações in a dark sci-fi `pt-BR` interface.
- **Fast navigation** with global search (tasks, calendar events, and notifications) using <kbd>Ctrl</kbd>/<kbd>Cmd</kbd> + <kbd>K</kbd>.
- **Local-first encrypted persistence** via Rust/Tauri, SQLCipher-backed SQLite (`v1`–`v6`), OS keyring key management, fail-closed schema downgrade guards, passphrase-protected encrypted backups, and strict debug/release storage isolation.
- **Native desktop notifications & background mode** — scheduled task/calendar reminders, rich macOS banners via `UNUserNotificationCenter`, Menu Bar tray icon, and `Cmd+Q` hide-from-Dock background execution.

> **Runtime modes:** In desktop mode (`cargo tauri dev` / `cargo tauri build`), all tasks, calendar events, notifications, and preferences persist in an encrypted local SQLite database. Running Next.js standalone in a browser (`npm --prefix src run dev`) automatically falls back to a seeded in-memory gateway for UI development and E2E testing.

## Get started

### Requirements

- Node.js **24.0 or newer** (Node 26 LTS recommended) and npm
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

Open [http://127.0.0.1:3000](http://127.0.0.1:3000). Browser mode uses an in-memory data gateway (indicated by the `Modo demonstração` banner); changes are not persisted after the page reloads.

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

## Security, Backup & Recovery

- **Encrypted at rest:** Desktop data is stored locally in SQLCipher-encrypted SQLite (`v1`–`v6`) keyed by a random 256-bit key in the host OS credential store (Apple Keychain on macOS, Windows Credential Manager on Windows, D-Bus Secret Service on Linux). Debug builds (`cargo tauri dev`) are isolated from release user data ([ADR 0004](PLANNING/adr/0004-debug-and-release-storage-isolation.md)).
- **Encrypted backups & recovery:** Export passphrase-protected backups from **Configurações → Backup** (12–128 characters, no leading/trailing spaces, >= 6 distinct characters and >= 4 words or >= 2 character classes; 60s cooldown; automatic retention of the 10 most recent backups). To recover a backup after losing OS keyring access or switching machines, open the exported `teteloso-backup-*.sqlite3` file with the `sqlcipher` CLI using your recovery passphrase (`PRAGMA key = '<passphrase>';` then `PRAGMA integrity_check;`). Full threat model and recovery steps live in [ADR 0009](PLANNING/adr/0009-security-threat-model-and-key-recovery.md).
- **Signing & release packaging:** See [PLANNING/RELEASE.md](PLANNING/RELEASE.md) for local macOS signing, Developer ID + Hardened Runtime + Apple Notarization requirements, and cross-platform keyring smoke tests.

## Development checks

Run these from the repository root:

```sh
npm --prefix src run lint
npm --prefix src run typecheck
npm --prefix src test
npm --prefix src run build
npm --prefix src run test:e2e
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml --release
python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v
```

For isolated synthetic desktop testing (`TETELOSO_TEST_PROFILE` / `TETELOSO_TEST_CLOCK`), see [infra/simulation/README.md](infra/simulation/README.md).

## Project structure

```text
src/                          Next.js UI, TypeScript contracts, gateways, and Playwright E2E
src-tauri/src/domain/         Rust domain entities, value objects, and UTC time rules
src-tauri/src/application/    Use cases and repository/telemetry ports
src-tauri/src/infrastructure/ SQLCipher persistence, OS keyring, and native macOS notifications
src-tauri/src/interfaces/     Async Tauri commands, wire DTOs, and AppState
src-tauri/capabilities/       Least-privilege Tauri v2 capability manifest
infra/                        Brand asset scripts (infra/brand/) and simulation runbook (infra/simulation/)
evals/                        Automated SVG checks (evals/tests/), traces, and verification scorecards
prompts/                      System architecture rules and scoped task briefs
PLANNING/                     Roadmap, backlog, changelog, RELEASE.md, and ADRs (PLANNING/adr/README.md)
.github/                      CI workflows (ci.yml) and Dependabot configuration
public/assets/brand/          Single committed source of canonical brand SVGs
data/raw/                     Raw brand artwork and UI design references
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
