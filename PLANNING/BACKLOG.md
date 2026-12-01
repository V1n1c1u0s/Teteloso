# Backlog — teteloso

## Now (Active Sprint)
- [ ] **Create `AGENTS.md` and verify `prompts/system/teteloso-architect.md`** — Ensure architecture rules, `pt-BR` UI vs. English code/commits, naming conventions, and GitHub Flow + Conventional Commits are documented.
- [x] **Register dependencies in `DEPENDENCIES.md`** — Document the pipeline CLI tools (Inkscape and FFmpeg) and application stack prerequisites.
- [x] **Build Inkscape CLI vectorization pipeline (`infra/brand/`)** — Convert the flame-free mascot, flame-bearing mascot, and `teteloso` lockup into transparent SVGs in `data/processed/brand/` and sync them to `public/assets/brand/`; outputs are raster-backed because this Inkscape CLI setup did not provide usable multi-color path tracing.
- [x] **Add SVG validation and scorecard (`evals/`)** — Validate all three processed/public brand SVGs and record the pipeline result in `evals/scorecards/`.
- [ ] **Scaffold dashboard & core architecture (`Task 01`)** — Create Clean Architecture layout in `src-tauri/src/` and `src/`, SQL migration `v1`, and initial dashboard widgets.

## Next
- [ ] **Register agent skill/tool (`agents/`)** — Wrap the `infra/brand/` vectorization workflow for repeatable agent execution.
- [ ] **Add domain evaluation tests (`evals/`)** — Cover domain business rules and record results in `evals/scorecards/`.
- [ ] **Implement `CTRL + K` global search & notifications flow** — Connect search modal and *"Marcar todas como lidas"* action to application use cases.

## Later
- [ ] **Local backup & key-management polish** — Refine backup timestamp telemetry and invalid-key error handling.
- [ ] **Desktop release packaging (`v0.1.0`)** — Verify Tauri production bundle and tag release on `main`.
