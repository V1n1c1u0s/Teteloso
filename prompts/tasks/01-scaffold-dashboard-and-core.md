# Task 01: Scaffold teteloso Desktop App & Main Dashboard

## Context
Initialize the **teteloso** desktop productivity application (Tauri + Rust + Next.js + TypeScript) following `prompts/system/teteloso-architect.md` and matching the visual and functional layout of the UI mockup.

## Source & Target Paths
- UI reference mockup: `data/raw/ui/teteloso-interface.png` (check `data/raw/` if stored under an alternate filename)
- Brand mascot asset: `public/assets/brand/brand-mascot-genie.svg` (or `data/processed/brand/brand-mascot-genie.svg` if already vectorized; provide a clean `<BrandMascot />` fallback if not yet generated)
- Backend root: `src-tauri/src/`
- Frontend root: `src/`
- Tracking & handoff docs: `DEPENDENCIES.md`, `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, `PICKUP.md`

## Functional & Visual Scope (Based on Reference Mockup)
1. **Persistent Sidebar:**
   - Brand lockup (`BrandLockup` combining `BrandMascot` + **`teteloso`** wordmark).
   - Navigation items: `Dashboard`, `Tarefas`, `Agendar`, `Calendário`, `Notificações`, `Relatórios`, `Análises`, `Configurações`.
   - Real-time **Status do Sistema** card (SQLite database status, last local backup timestamp, app version).
   - Local user profile footer.

2. **Topbar:**
   - Current view title (`DASHBOARD - VISÃO GERAL DO SISTEMA`).
   - Global search input with **`CTRL + K`** keyboard shortcut and modal.
   - Notification shortcut badge and real-time clock/date display.

3. **Main Dashboard Widgets:**
   - **4 Top KPI Cards:** *Tarefas Totais* (with comparison vs. yesterday and sparkline), *Concluídas* (% of total), *Em Andamento* (% of total), and *Atrasadas* (% of total).
   - **Task Performance Chart:** Multi-line chart (*Concluídas*, *Em Andamento*, *Atrasadas*) with period filter (e.g., *Últimos 7 dias*), paired with a circular **Taxa de Conclusão (%)** gauge and weekly comparison.
   - **Lateral Calendar + Upcoming Scheduled Tasks:** Interactive monthly calendar highlighting the current day, paired with a bottom list of upcoming scheduled tasks showing time and category indicator.
   - **Tasks Overview (`Visão Geral das Tarefas`):** Tab-filterable list (`Todas`, `Em Andamento`, `Atrasadas`) displaying title, category, **progress bar (0%–100%)**, status badge, and remaining/overdue time.
   - **Category Distribution (`Distribuição por Categoria`):** Donut chart with centered total and detailed legend (e.g., *Segurança, Relatórios, Infraestrutura, Manutenção, Outros*) showing count and percentage.
   - **Notifications Panel (`Painel de Notificações`):** List of system and task alerts with visual severity (`sucesso`, `info`, `alerta`, `erro`) and a *"Marcar todas como lidas"* action.

## Deliverables
1. Explicit directory tree reflecting Clean Architecture across `src-tauri/src/` and `src/`.
2. Initial SQL schema (migration `v1`) covering tasks (with progress percentage and category), notifications, and backup/system health records.
3. Core configuration files (`next.config`, `tailwind.config`, `Cargo.toml`, `tauri.conf.json`), functional Rust backend layers, and complete Next.js/TypeScript dashboard faithful to `data/raw/ui/teteloso-interface.png`.
4. Step-by-step instructions to install dependencies, run in dev mode, execute unit/integration/E2E test suites, and build the desktop binary.
5. Updated `DEPENDENCIES.md`, `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, and `PICKUP.md` reflecting completed milestones and next steps.