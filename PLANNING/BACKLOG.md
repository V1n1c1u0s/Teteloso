# Backlog — teteloso

## Now (Active Sprint)
- [ ] **Create `AGENTS.md` and verify `prompts/system/teteloso-architect.md`** — Ensure architecture rules, `pt-BR` UI vs. English code/commits, naming conventions, and GitHub Flow + Conventional Commits are documented.
- [ ] **Register dependencies in `DEPENDENCIES.md`** — Document `inkscape` (CLI), Rust/Cargo, Node.js/Next.js, Tauri CLI, and SQLite encryption tooling.
- [ ] **Build Inkscape CLI vectorization pipeline (`infra/brand/`)** — Convert flame-free genie asset from `data/raw/brand/` to transparent `.svg` in `data/processed/brand/` and sync to `public/assets/brand/`.
- [ ] **Scaffold dashboard & core architecture (`Task 01`)** — Create Clean Architecture layout in `src-tauri/src/` and `src/`, SQL migration `v1`, and initial dashboard widgets.

## Next
- [ ] **Register agent skill/tool (`agents/`)** — Wrap the `infra/brand/` vectorization workflow for repeatable agent execution.
- [ ] **Add SVG & domain evaluation tests (`evals/`)** — Validate generated `.svg` files and domain business rules, recording scorecards in `evals/scorecards/`.
- [ ] **Implement `CTRL + K` global search & notifications flow** — Connect search modal and *"Marcar todas como lidas"* action to application use cases.

## Later
- [ ] **Local backup & key-management polish** — Refine backup timestamp telemetry and invalid-key error handling.
- [ ] **Desktop release packaging (`v0.1.0`)** — Verify Tauri production bundle and tag release on `main`.