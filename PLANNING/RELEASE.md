# Release, Signing & Platform Verification Guide — teteloso

This document defines the versioned, credential-free release, code-signing, and cross-platform verification procedures required before tagging `v0.1.0` and subsequent public releases (`ADR 0005`, `ADR 0009`).

> Never commit certificates, private keys, Apple IDs, app-specific passwords, or App Store Connect API keys to Git. Configure all signing and notarization credentials strictly through local environment variables or protected CI environment secrets.

---

## 1. macOS Signing & Notarization

### Current Local-Development Configuration
- `src-tauri/tauri.conf.json` currently uses local ad-hoc signing (`"signingIdentity": "-"`, `"hardenedRuntime": false`) so local `.app` bundles bind `Info.plist` (`com.teteloso.desktop`) for `UNUserNotificationCenter` (`ADR 0005`).
- `src-tauri/.cargo/config.toml` also registers `src-tauri/scripts/sign-and-run.sh` as the macOS Cargo runner: when `APPLE_DEV_IDENTITY` is set in the environment, dev/test binaries are codesigned with `com.teteloso.desktop` before execution; when unset, the runner executes binaries directly without signing.
- Because ad-hoc signing ties macOS Keychain and Notification permissions to the executable's `CDHash`, every rebuild prompts Keychain / Notifications again.

### Optional: Stable Local Self-Signed Certificate (Developer Machine Only)
To stop repeated macOS Keychain and Notification permission prompts between local rebuilds without modifying `src-tauri/tauri.conf.json`:
1. Open **Keychain Access** → **Certificate Assistant** → **Create a Certificate…**
2. Name it (e.g., `Teteloso Local Signing`), choose **Self Signed Root** and **Code Signing**, then mark **Code Signing** as **Always Trust** under the certificate's Trust settings.
3. Build locally by overriding the signing identity via environment variable:
   ```sh
   APPLE_SIGNING_IDENTITY="Teteloso Local Signing" cargo tauri build
   ```

### Mandatory for Public Releases (`v0.1.0+` — `SEC-01`)
Public macOS bundles (`.app` / `.dmg`) downloaded from GitHub Releases are quarantined by macOS Gatekeeper and **must** be signed with a Developer ID certificate, built with Hardened Runtime, and notarized by Apple:
1. Provision a **Developer ID Application** certificate from the Apple Developer Program and pass it via `APPLE_SIGNING_IDENTITY` (never hardcode personal identities in `tauri.conf.json`).
2. Enable `"hardenedRuntime": true` in `src-tauri/tauri.conf.json` (or release override config) with minimal entitlements — do **not** enable `com.apple.security.cs.allow-dyld-environment-variables`, `com.apple.security.cs.disable-library-validation`, or `com.apple.security.get-task-allow`.
3. Configure Apple Notarization via CI environment secrets (prefer App Store Connect API):
   - **App Store Connect API (recommended):** `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_PATH`
   - **Or Apple ID:** `APPLE_ID`, `APPLE_PASSWORD` (app-specific password), `APPLE_TEAM_ID`
4. Verify the produced `.app` / `.dmg` before publishing:
   ```sh
   codesign --verify --strict --deep --verbose=2 <path-to-teteloso.app>
   codesign -d --entitlements :- <path-to-teteloso.app>
   spctl -a -vv --type execute <path-to-teteloso.app>
   ```
   Confirm `flags=... (runtime)` is present and `spctl` accepts the notarized bundle.

---

## 2. Cross-Platform OS Keyring Smoke Tests (`keyring 4.x`, `v1`)

Before tagging `v0.1.0`, verify real OS credential-store behavior on each target OS (`ADR 0009`):
- **macOS (`apple-native-keyring-store/keychain`):** First launch provisions a 64-character lowercase hex key under `com.teteloso.desktop`, persists tasks, and reopens cleanly on restart.
- **Windows (`windows-native-keyring-store`):** First launch provisions and persists the key in Windows Credential Manager (DPAPI-backed), reopens cleanly, and verifies `http://tauri.localhost` bundled navigation passes the navigation guard.
- **Linux (`zbus-secret-service-keyring-store`):**
  1. **Desktop session with Secret Service daemon (GNOME Keyring / KWallet):** Key provisioning, DB reopen, encrypted backup export, and `0700`/`0600` Unix permissions succeed cleanly.
  2. **Minimal/headless session without Secret Service:** Startup fails closed (`NoDefaultStore` → `KeyStoreError::Unavailable`) with zero plaintext key fallback or unencrypted DB creation.

---

## 3. Pre-`v0.1.0` Release Checklist

1. **Automated CI gates green on `main` (`.github/workflows/ci.yml`):**
   - Frontend: `biome lint`, `tsc --noEmit`, `vitest run`, `next build`, `npm audit --audit-level=moderate`.
   - Rust (Linux & macOS): `cargo fmt --check` (Linux), `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo check --release`, `cargo deny check advisories bans licenses sources`.
   - Evals: `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v`.
2. **Local browser E2E verification:** Run `npm --prefix src run test:e2e` (Playwright) locally against the release candidate commit (not executed in Ubuntu CI).
3. **Existing-DB upgrade smoke test:** Launch `cargo tauri dev` and a bundled `cargo tauri build` against an existing encrypted `v5` database; confirm seamless upgrade to `v6`, creation of the encrypted `0600` `.pre-v6.sqlite3.bak` snapshot on the upgrade launch, and automatic snapshot removal on the next healthy launch (`PRAGMA quick_check == "ok"`).
4. **Encrypted backup & CLI recovery spot-check:** Create a backup from **Configurações → Backup**, confirm `0600` permissions, and verify decryption with `sqlcipher <backup>.sqlite3` (`PRAGMA key`, `PRAGMA integrity_check`).
5. **Signing, notarization, and platform smoke tests:** Complete Sections 1 and 2 above.
6. **Tag release on `main`:** Create an annotated/signed semantic version tag (`v0.1.0`) on the verified `main` commit.
