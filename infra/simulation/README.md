# Isolated Daily-Use Simulation

Task 5 adds a debug-only Tauri profile backed by a separate encrypted database and a deterministic synthetic dataset. Normal app startup is unchanged and never seeds data.

## Start a seeded desktop profile

From the repository root:

```sh
TETELOSO_TEST_PROFILE=task5-demo \
TETELOSO_TEST_SEED=1 \
TETELOSO_TEST_CLOCK=2025-05-24T14:32:08Z \
cargo tauri dev --config src-tauri/tauri.conf.json
```

The disposable database is stored at:
`src-tauri/target/teteloso-test-profiles/task5-demo/teteloso.sqlite3`

The profile name is restricted to lowercase letters, digits, and hyphens. Its encryption key is stored under the separate OS credential-store service `com.teteloso.desktop.test-profile`, keyed by profile name; the production credential entry is not read or written. SQLCipher remains enabled. `TETELOSO_TEST_CLOCK` freezes application business-time for repeatable daily workflows. Pass an RFC 3339 UTC/offset timestamp (e.g., `2025-05-24T14:32:08Z`) for timezone-independent runs across hosts (legacy naive local ISO date-times also remain accepted as a backward-compatible fallback).

The fixture has 42 fictional tasks, 16 calendar events (including an overlapping pair), 8 notifications, 42 history records, and a test backup. It covers progress/status boundaries, priorities, tags, categories, deadlines, overlapping/empty calendar periods, and read/unread notification states. Seed IDs are stable and inserts are idempotent; repeating the seed does not duplicate or overwrite changed rows.

To reset only this named disposable profile and reseed it, opt in explicitly:

```sh
TETELOSO_TEST_PROFILE=task5-demo \
TETELOSO_TEST_RESET=1 \
TETELOSO_TEST_SEED=1 \
TETELOSO_TEST_CLOCK=2025-05-24T14:32:08Z \
cargo tauri dev --config src-tauri/tauri.conf.json
```

Verify the seeded encrypted profile without displaying its key or opening the consumer database:

```sh
TETELOSO_VERIFY_PROFILE=task5-demo \
cargo test --manifest-path src-tauri/Cargo.toml verifies_the_explicit_desktop_test_profile_database -- --ignored
```

Reset is available only in debug builds and only below the test-profile directory. Never set these variables for normal consumer data. Release builds reject test-profile/seed/reset requests.

## Run the browser workflow and reference captures

```sh
cd src
npm run test:e2e
```

Playwright freezes browser time at the reference date and captures the six routes at 1536×1024 under the ignored `src/test-results/screens/` directory. Browser tests use the in-memory gateway; they do not open or mutate the desktop database. Rust repository/seed tests use separate in-memory or temporary encrypted databases.
