# ADR 0009: Security Threat Model, Key Recovery, and Release-Signing Posture

- **Status:** Accepted (Amended 2027-01-01)
- **Date:** 2026-12-29

## Context
**teteloso** stores personal tasks, schedules, and notifications locally in a SQLCipher-encrypted SQLite database keyed through the host OS credential store (`ADR 0002`, `ADR 0004`). Prior to `Task 07`, losing the OS keyring entry rendered the encrypted database permanently unrecoverable, opening a database created by a newer app version silently succeeded without downgrade protection, and the threat boundaries and pre-release code-signing/notarization requirements were not documented in a single authoritative decision record.

## Decision
### 1. Security Threat Model
- **In-Scope Threats:**
  - **Offline disk theft / casual multi-user local file exposure:** Mitigated by SQLCipher encryption at rest (`rusqlite` `bundled-sqlcipher-vendored-openssl`), OS-backed random 256-bit hex key provisioning (`zeroize::Zeroizing`), no plaintext key fallback, and restrictive Unix permissions (`0700` app-created directories, `0600` database, sidecars, and backups).
  - **Accidental plaintext writes:** Mitigated by rejecting plaintext SQLite files on open (`DatabaseError::KeyMismatchOrCorrupt`) and exporting both pre-migration snapshots and user-initiated backups exclusively through `sqlcipher_export` (never writing unencrypted SQLite copies to disk).
  - **WebView XSS → IPC or remote-origin escalation:** Mitigated by hardened CSP (`script-src 'self'` with Tauri v2 build-time hashing, `base-uri`/`form-action`/`frame-ancestors`/`object-src 'none'`), release-only `Object.freeze(Object.prototype)`, least-privilege `capabilities/main.json` + `build.rs` command manifest, `on_navigation` origin guard, Rust-allowlisted `open_external_url`, sanitized `CommandErrorDto` errors, and runtime `localStorage` validation (`ADR 0008`).
  - **Dev/prod cross-contamination and schema-downgrade corruption:** Mitigated by debug/release/test-profile storage and keyring isolation (`ADR 0004`), fail-closed `UnsupportedSchemaVersion` checks when `user_version > LATEST_SCHEMA_VERSION`, encrypted pre-migration snapshots, and `v5` SQLite `CHECK` constraints on `tasks`.
- **Out-of-Scope Threats:**
  - Compromised same-UID local malware, root/administrator attackers, or physical access to an unlocked OS session capable of querying the OS keychain or inspecting live process memory.

### 2. Platform Keyring Trade-Offs (`keyring 4.x`, default `v1` feature)
- **macOS (`apple-native-keyring-store/keychain`):** Uses Apple Keychain. Keychain item ACLs bind tightly to the binary's code-signing identity (`com.teteloso.desktop`). Local ad-hoc signing (`signingIdentity: "-"`, `ADR 0005`) changes `CDHash` on rebuild and is suitable only for local development.
- **Windows (`windows-native-keyring-store`):** Uses Windows Credential Manager scoped to the current user profile (DPAPI-backed).
- **Linux (`zbus-secret-service-keyring-store`):** Uses D-Bus Secret Service (no `linux-keyutils` fallback is enabled under the default `v1` feature). Under the same UID, process isolation is weaker than Apple Keychain ACLs and depends on the desktop keyring daemon configuration; in environments without a running Secret Service daemon, initialization fails closed (`NoDefaultStore` → `KeyStoreError::Unavailable`) with no plaintext fallback.

### 3. Encrypted Backup and Key Recovery Procedure
- Users can create passphrase-protected encrypted backups from **Configurações → Backup** (`create_encrypted_backup`, held in `Zeroizing<String>` and never logged or persisted). Recovery passphrases are validated identically in Rust (`domain::value_objects::validate_backup_passphrase`) and TypeScript (`src/domain/backup-passphrase.ts`) without mutating user input: 12–128 Unicode scalar characters, no leading/trailing whitespace or control characters, at least 6 distinct characters, and either at least 4 whitespace-separated words or at least 2 character classes (lowercase, uppercase, digit, symbol).
- Backups are written atomically via `sqlcipher_export` (SQLCipher 4 default KDF >= 256,000 PBKDF2-SHA512 iterations) into `<db_parent>/backups/` (preserving debug/release/test-profile isolation) with `O_CREAT | O_EXCL` `0o600` Unix permissions and recorded in the `backups` table (`Status do Sistema` + recent backup list).
- **Rate-limiting, retention, and snapshot cleanup:** `create_encrypted_backup` enforces a 60-second minimum cooldown (`BACKUP_RATE_LIMITED`) atomically across concurrent IPC invocations—combining an RAII in-flight slot guard on `AppState` (`BackupSlotGuard`) with an in-lock `WHERE status = 'completed'` timestamp check inside `SqliteBackupRepository` (preventing concurrent TOCTOU bursts and ensuring `'failed'` rows cannot evict the cooldown reference)—and automatically prunes encrypted backup files + database history rows beyond the 10 most recent entries (`MAX_RETAINED_BACKUPS = 10`, never following symlinks). `send_test_notification` enforces a 5-second cooldown (`NOTIFICATION_RATE_LIMITED`). Encrypted pre-migration snapshots (`<stem>.pre-v<N>.sqlite3.bak`) are retained during the upgrade launch for rollback safety and automatically deleted on a subsequent healthy open once `PRAGMA quick_check == "ok"` succeeds (ignoring symlinks).
- **Recovery (lost keyring or machine migration):**
  1. Locate the exported `teteloso-backup-*.sqlite3` file from the backups directory (or the user's offline copy).
  2. Open it with the SQLCipher CLI (`sqlcipher <backup>.sqlite3`) using `PRAGMA key = '<recovery-passphrase>';` and verify `PRAGMA integrity_check;`.
  3. To restore into a new teteloso installation, re-export into the target database encrypted with the new device's provisioned key (or inspect/export rows safely).

### 4. Pre-`v0.1.0` Release Signing and Notarization Posture
- Public macOS distribution must replace ad-hoc signing (`"signingIdentity": "-"`, `"hardenedRuntime": false`) with a **Developer ID Application** certificate, **Hardened Runtime** enabled, and **Apple Notarization** configured strictly via CI/environment secrets (never committed to Git).
- Cross-platform OS keyring smoke tests remain mandatory on Linux and Windows before tagging `v0.1.0`.

## Consequences
- Users have an honest, local-first, encrypted backup and documented recovery path that protects against OS keyring loss without introducing plaintext files or cloud dependencies.
- Contributors and agents have an explicit threat boundary for evaluating future security findings and release readiness.

## Risks / Trade-offs
- Passphrase-based recovery backups cannot be decrypted if the user forgets their recovery passphrase; teteloso intentionally does not store or escrow passphrases.
- Full guided in-app restore (importing a backup file directly through a Tauri file picker and swapping the live DB connection) remains a future UX enhancement; CLI SQLCipher recovery is documented above until then.
- Linux and Windows keyring behavior remains `UNVERIFIED` until manual cross-platform smoke testing is executed.
