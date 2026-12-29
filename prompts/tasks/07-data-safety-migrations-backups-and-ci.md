# Task 07: Data Safety — Schema Guards, Encrypted Backups, Threat Model, and CI

## Objective

Protect local user data against irreversible loss or silent corruption, align database-level integrity constraints with domain rules, and establish automated security and quality gates in CI.

This task delivers Wave 2 of the security and architecture roadmap: fail-closed schema downgrade detection, pre-migration encrypted snapshots, defense-in-depth SQLite `CHECK` constraints (migration `v5`), an honest encrypted backup/recovery flow and threat model documentation (`ADR 0009`), and extending the baseline GitHub Actions CI + dependency auditing with any new data-safety checks.

## Read Before Coding

Read and follow:

- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `PLANNING/PLAN.md`
- `PLANNING/BACKLOG.md`
- `PLANNING/adr/0002-encrypted-sqlite-and-infra-pipeline.md`
- `DEPENDENCIES.md`
- `prompts/tasks/06-security-hardening-dev-isolation-and-webview.md`
- `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`
- `src-tauri/src/infrastructure/persistence/migrations/v1_initial_schema.sql`
- `src-tauri/src/infrastructure/persistence/migrations/v2_reference_data.sql`
- `src-tauri/src/infrastructure/persistence/migrations/v3_notification_categories.sql`
- `src-tauri/src/infrastructure/persistence/migrations/v4_delivered_reminders.sql`
- `src-tauri/src/infrastructure/persistence/repositories.rs`
- `src-tauri/src/infrastructure/security/database_key.rs`
- `src-tauri/scripts/sign-and-run.sh`
- `src-tauri/tauri.conf.json`
- `src-tauri/Cargo.toml`
- `src/package.json`
- `src/presentation/components/secondary-screens.tsx`

Preserve unrelated local changes. Never edit existing migrations `v1`, `v2`, `v3`, or `v4` in place.

## Current State

- **S5 (No schema downgrade protection):** `EncryptedDatabase::migrate` loops `while version < LATEST_SCHEMA_VERSION` (`4`), so if a database has `user_version > 4` (created by a newer version of `teteloso`), startup succeeds silently and may write incompatible rows or corrupt data. There is also no pre-migration backup snapshot.
- **S11 (Missing DB-level constraints on `tasks`):** Unlike `calendar_events`, the `tasks` table in `v1_initial_schema.sql` lacks `CHECK` constraints enforcing title length (1–120), category length (1–60), and description length (≤1000). Date columns are unvalidated `TEXT`.
- **A10 & S7 (Backup, recovery, and key-protection posture):** The `backups` table and Settings `Backup`/`Privacidade` tabs exist, but there is no working backup creation or recovery workflow (and Settings → `Backup` currently displays *"Os backups são gerenciados pelo aplicativo desktop"* without an actual flow). If the OS keyring entry is lost, the encrypted database becomes permanently unrecoverable. On macOS, local ad-hoc signing (`signingIdentity: "-"`, `ADR 0005`) is configured for local `.app` builds, while Developer ID signing + notarization remains unconfigured; on Linux, `linux-native-sync-persistent` includes keyutils with weaker per-process isolation under the same UID.
- **S12 (CI and automated dependency auditing — baseline landed in workflow-hygiene wave):** `.github/workflows/ci.yml`, `.github/dependabot.yml`, and `src-tauri/deny.toml` now enforce Rust/TS/eval checks and advisory scanning. Extend them here with any new backup/migration checks or frontend linting if not yet added.

## Scope

### 1. Prevent schema downgrades and protect upgrades (S5)

- Define `const LATEST_SCHEMA_VERSION: i64 = 5;` in `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`.
- Add a dedicated `DatabaseError::UnsupportedSchemaVersion { found: i64, supported: i64 }` variant.
- Fail closed before running migrations if `version > LATEST_SCHEMA_VERSION`, leaving the database file untouched and surfacing a clear `pt-BR` message instructing the user to update `teteloso`.
- When opening an on-disk database that needs migration (`0 < version < LATEST_SCHEMA_VERSION`), create an encrypted pre-migration backup snapshot (e.g., `teteloso.pre-v{next}.sqlite3.bak` with `0600` permissions on Unix) before executing the migration transaction. Never create unencrypted copies.

### 2. Add defense-in-depth `CHECK` constraints via migration `v5` (S11)

- Add `src-tauri/src/infrastructure/persistence/migrations/v5_task_constraints.sql` (do **not** alter `v1`–`v4`).
- Enforce database-level constraints on `tasks` matching domain rules:
  - `length(trim(title)) BETWEEN 1 AND 120`
  - `length(trim(category)) BETWEEN 1 AND 60`
  - `description IS NULL OR length(trim(description)) <= 1000`
  - `due_at IS NULL OR datetime(due_at) IS NOT NULL`
- Because SQLite cannot `ALTER TABLE ADD CONSTRAINT`, rebuild `tasks` safely inside the migration transaction while preserving all rows, indexes (`idx_tasks_status`, `idx_tasks_due_at`), and foreign-key integrity (`task_tags`, `task_history`), with `PRAGMA foreign_key_check` verified before commit.
- Ensure any legacy/edge rows that could violate constraints (e.g., whitespace-only or oversized pre-existing rows, if any exist in test fixtures) are handled cleanly or fail atomically with rollback so user data is never lost.

### 3. Implement encrypted backup & recovery—or explicitly gate unfinished UI (A10, S7)

Choose and execute the clean local-first design across domain, application, infrastructure, and UI:

- **Option A (Recommended — real encrypted backup):**
  - Implement a `CreateEncryptedBackup` use case and SQLite adapter using SQLCipher-safe backup (`VACUUM INTO` on an encrypted connection or `sqlcipher_export` with a user-supplied recovery passphrase or dedicated encrypted output file) with `0600` permissions on Unix.
  - Record completed/failed backup metadata in the `backups` table so `Status do Sistema` and the Settings `Backup` tab show real telemetry.
  - Provide a clear `pt-BR` flow in Settings → `Backup` to trigger a local encrypted backup and document the recovery procedure when moving machines or recovering from a lost keyring entry.
  - Never log, display, or store backup passphrases in plaintext.
- **Option B (If full backup UX is deferred to a dedicated task):**
  - Explicitly disable or label the unfinished controls in Settings → `Backup` and `Privacidade` in `pt-BR` as "Em breve" / unavailable so the UI never implies active backup protection that does not exist, and log a focused follow-up task.

### 4. Document the security threat model and release-signing posture (S7)

- Add `PLANNING/adr/0009-security-threat-model-and-key-recovery.md` documenting:
  - In-scope threats (offline disk theft, accidental plaintext writes, WebView XSS → IPC escalation, dev/prod cross-contamination) vs. out-of-scope threats (compromised same-UID local malware/root).
  - Platform keyring behavior: Apple Keychain ACL tied to macOS code signing/notarization, Windows Credential Manager, and Linux `keyring` backend trade-offs (Secret Service vs. kernel keyutils).
  - Release signing and notarization prerequisites before publishing `v0.1.0` binaries (configuring Developer ID `signingIdentity` / Hardened Runtime / Apple notarization outside committed secrets).

### 5. Verify and extend CI workflow and dependency auditing (S12)

- Verify the existing `.github/workflows/ci.yml`, `.github/dependabot.yml`, and `src-tauri/deny.toml` cover all new migration/backup tests added in this task.
- Add a frontend linter step (e.g., ESLint or Biome) to `src/package.json` and `.github/workflows/ci.yml` if not already present.

## Tests and Verification

Add automated tests covering all new data-safety guarantees:

- **Rust persistence & migration tests:**
  - Opening a database with `user_version = LATEST_SCHEMA_VERSION + 1` returns `Err(DatabaseError::UnsupportedSchemaVersion { .. })` and leaves the file byte-for-byte intact.
  - Upgrading an existing `v1`, `v2`, `v3`, and `v4` encrypted database to `v5` preserves all `tasks`, `task_tags`, `task_history`, `calendar_events`, `notifications`, `delivered_reminders`, `app_preferences`, and `backups`, passes `PRAGMA foreign_key_check` and `PRAGMA integrity_check`, and creates an encrypted pre-migration backup snapshot.
  - Direct SQL inserts violating `v5` `CHECK` constraints (empty title, >120-char title, empty category, >1000-char description, malformed `due_at`) are rejected by SQLite.
  - Encrypted backup creation (if Option A is implemented): verify the resulting backup file cannot be opened as plaintext SQLite, opens cleanly with the expected key/passphrase, passes `PRAGMA integrity_check`, has `0600` mode on Unix, and updates `backups` telemetry.
- **Frontend tests (Vitest):**
  - Verify Settings `Backup` tab reflects real backup status (or explicit unavailable state if Option B is chosen) and displays sanitized `pt-BR` feedback on success/failure.
- **CI & audit validation:**
  - Run the exact CI commands locally (and verify workflow YAML syntax).

Run and report the exact output of:

- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo deny check advisories` (from `src-tauri/`, if `cargo-deny` is installed; otherwise report installation status honestly)
- `npm run typecheck` from `src/`
- `npm test` from `src/`
- `npm run build` from `src/`
- `npm audit --omit=dev` from `src/`
- `python3 -m unittest evals.tests.test_brand_svg`

## Completion Criteria

- Databases from newer app versions fail closed without modification.
- Upgrading from `v1`–`v4` to `v5` preserves all user data, enforces `tasks` `CHECK` constraints, passes foreign-key and integrity checks, and writes an encrypted pre-migration snapshot.
- Backup/recovery is either implemented end-to-end with encrypted output and real telemetry or clearly gated in the UI with a tracked follow-up.
- Threat model and release-signing requirements are documented in `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`.
- `.github/workflows/ci.yml`, `.github/dependabot.yml`, and `src-tauri/deny.toml` cover all new checks and their local equivalents pass.
- All automated checks pass, or environment-specific blockers (such as missing `cargo-deny` locally) are reported as `UNVERIFIED`.

## Non-Goals, Stop Conditions & Git Authority

- **Non-Goals:** Do not refactor Tauri command concurrency (`Task 08`), modify existing migrations `v1`–`v4`, or store plaintext backups.
- **Stop Conditions:** Stop and report if existing user/fixture rows violate proposed `CHECK` constraints without a lossless migration path.
- **Git Authority:** Do not commit or push unless explicitly requested.

## Completion Report

Report migrations added, backup/recovery option implemented, ADR path, CI updates, all commands/tests executed and their results, and any remaining release-signing blockers. Record results in `evals/scorecards/` using `evals/scorecards/scorecard-template.md` and update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md`.
