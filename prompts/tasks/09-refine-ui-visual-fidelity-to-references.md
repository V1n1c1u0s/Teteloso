# Task 09: Refine UI Visual Fidelity and Layout Organization to Match Design References

## Objective

Audit every rendered screen of **teteloso** side-by-side against the authoritative visual references in `data/raw/ui/` and bring typography, visual atmosphere, panel proportions, grid placement, component styling, iconography, and Brazilian Portuguese (`pt-BR`) copy significantly closer to the reference designs—without sacrificing real persisted data, Clean Architecture boundaries, responsiveness, or accessibility.

This task focuses on **visual polish, layout organization, and component-level fidelity** based on direct side-by-side inspection of `data/raw/ui/*.png` against `evals/traces/task-5/captures/*.png`.

## Read Before Coding

Read and follow:

- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `PLANNING/PLAN.md`
- `PLANNING/BACKLOG.md`
- `evals/scorecards/2026-12-15-task-5-reference-and-simulation.md`
- `evals/traces/task-5/visual-comparison.json`
- All authoritative design references (inspect the actual images visually):
  - `data/raw/ui/teteloso_interface.png` — Dashboard (1536×1024)
  - `data/raw/ui/teteloso_task_interface.png` — Tarefas (1536×1024)
  - `data/raw/ui/teteloso_agenda_interface.png` — Agenda (1536×1024)
  - `data/raw/ui/teteloso_screens.png` — Composite: Notificações (top), Relatórios (bottom-left), Configurações (bottom-right)
- Current rendered captures in `evals/traces/task-5/captures/`
- `src/app/layout.tsx`
- `src/app/styles.css`
- `src/presentation/components/app-shell.tsx`
- `src/presentation/components/dashboard.tsx`
- `src/presentation/components/tasks-page.tsx`
- `src/presentation/components/secondary-screens.tsx`
- `src/e2e/reference-screens.spec.ts`
- `src/scripts/compare-reference-screens.mjs`

Inspect the working tree before editing and preserve unrelated local changes.

## Non-Negotiable Principles

- **Never fabricate live data to mimic reference numbers.** Keep all metrics, charts, task counts, events, notifications, and `Status do Sistema` honest:
  - Do **not** fake `ONLINE` / `ESTÁVEL` remote server telemetry (keep truthful local-first status labels).
  - Do **not** invent focus-time hours (`28h`) until focus-session tracking is implemented; display an honest empty/unavailable value (`—` / `Sem sessões`) styled with the same typography and card geometry as the reference.
  - Do **not** invent historical trend percentages or fake sparkline spikes when history is empty; render real persisted series or a clean baseline/flatline when no history exists.
  - Keep unavailable native integrations (`Iniciar com o sistema`, `Minimizar para a bandeja`, `Verificar Atualizações`) honestly disabled with clear `pt-BR` explanations while matching the reference card layout.
- **No static mock screenshots or hardcoded layout hacks:** every screen must remain genuinely interactive, keyboard-accessible, responsive down to narrower viewports, and backed by `DashboardGateway`.
- **Keep user-facing text in `pt-BR` and code/CSS/tests/commits in English.**

## Audited Discrepancies to Fix

### 1. Global Typography, Atmosphere, and Shared Shell (`layout.tsx`, `styles.css`, `app-shell.tsx`)

- **Replace condensed-everywhere typography:** `src/app/styles.css` currently applies `"Barlow Condensed"` globally (`12px`), making headings, navigation, tables, and body text look tall and cramped compared to the references.
  - Bundle a clean geometric UI sans-serif (e.g., `@fontsource/inter` or `@fontsource/plus-jakarta-sans` — offline-bundled for Tauri, zero external CDN fonts) as the primary UI font across navigation, headings, tables, buttons, inputs, and body copy.
  - Reserve `Barlow Condensed` only where tall tabular numerals or compact uppercase metadata genuinely fit (or standardize consistently on the clean UI font with `font-variant-numeric: tabular-nums`).
- **Fix casing conventions to match the references:**
  - Use **Title Case** (not `text-transform: uppercase`) for sidebar navigation labels (`Dashboard`, `Agenda`, `Tarefas`, `Notificações`, `Relatórios`, `Configurações`) and for screen/panel headers on **Tarefas, Agenda, Notificações, Relatórios, and Configurações** (`Tarefas`, `Criar Nova Tarefa`, `Estatísticas`, `Próximas Tarefas`, `Tags`, `Agenda`, `Detalhes do Evento`, `Próximos Eventos`, `Notificações`, `Detalhes da Notificação`, `Relatórios`, `Produtividade ao Longo do Tempo`, `Atividades Recentes`, `Configurações`, `Preferências Gerais`, `Tema e Aparência`, `Atalhos`, `Sobre o Teteloso`).
  - Keep uppercase styling only where the Dashboard reference explicitly uses it (`DASHBOARD`, `VISÃO GERAL DO SISTEMA`, `TAREFAS TOTAIS`, `DESEMPENHO DAS TAREFAS`, `VISÃO GERAL DAS TAREFAS`, `DISTRIBUIÇÃO POR CATEGORIA`, `CALENDÁRIO`, `NOTIFICAÇÕES`, `STATUS DO SISTEMA`).
- **Restore luminous glass depth, borders, and CTA styling:**
  - Upgrade primary CTA buttons (`+ Nova Tarefa`, `+ Criar Tarefa`, `+ Novo Evento`) from flat bright cyan with dark text to the reference's **electric blue gradient (`#0ea5e9` → `#0284c7`) with crisp white text and subtle outer cyan/blue glow**.
  - Enhance active sidebar item and active pill tabs (`Todas (6)`, `Semana`, `Produtividade`, `Geral`) with the reference's soft blue-cyan gradient fill, luminous `#22d3ee`/`#0ea5e9` border, and inner/outer glow.
  - Soften panel borders and add subtle top inner highlights and ambient dark-navy radial depth.
- **Fix shared Topbar and Sidebar details:**
  - Replace the topbar `SlidersHorizontal` icon next to the notification bell with a **waveform/activity pulse icon** (`Activity` from `lucide-react`) matching every reference screen.
  - Replace the sidebar profile-card right icon with vertical three dots (`MoreVertical`) matching the references.
  - Align each screen's exact `pt-BR` subtitle and search placeholder with the references:
    - Dashboard: `VISÃO GERAL DO SISTEMA` / `Buscar tarefas, relatórios...`
    - Tarefas: `Gerencie suas tarefas e mantenha o foco no que importa` / `Buscar tarefas...`
    - Agenda: `Organize seus compromissos e mantenha suas tarefas em dia` / `Buscar eventos...`
    - Notificações: `Acompanhe seus alertas e lembretes` / `Buscar notificações...`
    - Relatórios: `Visualize seu progresso e estatísticas` / `Buscar relatórios...`
    - Configurações: `Personalize o Teteloso do seu jeito` / `Buscar configurações...`
  - Remove the stray floating cyan count pill (`2`) from the sidebar `Notificações` nav item (the references indicate unread activity cleanly via the topbar bell dot and the Notificações KPI cards).

### 2. Dashboard (`data/raw/ui/teteloso_interface.png` → `dashboard.tsx`)

- **KPI cards (top row of 4):**
  - Add subtle glowing bottom **mini-sparklines** inside all 4 KPI cards (`cyan/blue` for `TAREFAS TOTAIS`, `emerald` for `CONCLUÍDAS`, `blue` for `EM ANDAMENTO`, `red` for `ATRASADAS`) derived from real persisted task history (or a clean low baseline when history is empty) to eliminate the empty bottom void.
  - Align icon badge size, metric font weight, and trend/percentage caption rhythm with the reference.
- **Desempenho das Tarefas (center panel):**
  - Add the period selector control (`Últimos 7 dias` / `Últimos 14 dias` / `Últimos 30 dias`) in the panel header, wired to filter real history points.
  - Fix X-axis date formatting from US `MM/DD` (`05/18`..`05/24`) to Brazilian `DD/MM` (`18/05`..`24/05`).
  - Add glowing circular data-point markers on all three series (`Concluídas`, `Em Andamento`, `Atrasadas`) and soft vertical gradient fills matching the reference aesthetic.
  - Refine the `TAXA DE CONCLUSÃO` gauge with a subtle concentric outer accent arc/glow and cleaner center value + comparison caption alignment.
- **Calendário + Próximas Tarefas Agendadas (right column):**
  - Format month header as `Maio 2025` (fix the awkward capitalized `Maio De 2025`) and add year/month steppers (`« < Maio 2025 > »`) cleanly aligned.
- **Visão Geral das Tarefas (bottom-left):**
  - **Fix viewport bottom clipping:** cap the visible preview list to **5 compact rows** (matching the reference) so the `VER TODAS AS TAREFAS →` pill button sits comfortably inside the 1536×1024 viewport with zero clipping.
  - Render semantic category/status icons inside colored rounded icon badges instead of repeating the same checkmark icon on every row.
  - Align progress bar, percentage, status label, and concise due/completion caption cleanly.
- **Notificações (bottom-right):**
  - Fix the error/urgent icon (currently rendering a `?` icon) to use semantic alert/error/warning/success/info icons (`AlertCircle`, `AlertTriangle`, `CheckCircle2`, `Info`) inside colored circular icon frames matching the reference.

### 3. Tarefas (`data/raw/ui/teteloso_task_interface.png` → `tasks-page.tsx`)

- **Reorganize the screen grid to match the reference:**
  - **Left/main column:** Tasks table on top, with **`Próximas Tarefas`** (~60% width) and **`Tags`** (~40% width) placed **side-by-side underneath the table**.
  - **Right column:** **`Criar Nova Tarefa`** on top and **`Estatísticas`** directly below it, aligning the bottom edge with the `Próximas Tarefas` + `Tags` row.
  - Eliminate the large empty dark gap currently left under the 6 task rows.
- **Refine the top filter toolbar:**
  - Remove the redundant inline search input (the topbar already provides `Buscar tarefas...` and `CTRL + K`; wire the topbar search directly to filter or open quick search without duplicating inputs).
  - Style status filter chips as rounded pills with semantic dots (`Todas (N)`, `• Pendentes (N)`, `• Concluídas (N)`), with glowing active pill styling, followed by `Prioridade: Todas ▾`, `Ordenar: Prazo ▾`, and the electric-blue `+ Nova Tarefa` button.
- **Refine the Tasks table rows:**
  - Add a header checkbox aligned with row checkboxes.
  - Style `Prioridade` (`• Alta`, `• Média`, `• Baixa`) and `Status` (`• Pendente`, `• Concluída`, `• Atrasada`) as rounded **dot-inside-pill** badges instead of wide rectangular outlined boxes.
  - Replace the bulky inline `<select>0% ▾</select>` dropdown in every row with compact, accessible icon actions matching the reference (`▷` quick-progress popover/stepper, `✎` edit, `🗑` delete; and `👁` inspect/reopen for completed rows) while preserving 100% of progress-update and keyboard accessibility functionality.
  - Keep concise 2-line task cells (title + description, muted strikethrough when completed) and concise `DD/MM` / `Hoje` deadlines with calendar icon.
- **Refine `Criar Nova Tarefa`, `Estatísticas`, `Próximas Tarefas`, and `Tags`:**
  - Keep `Criar Nova Tarefa` compact and visually aligned with the reference (Title/description, colored dot Priority pills, `Prazo (opcional)`, `Tags (opcional)` / category field, full-width blue `+ Criar Tarefa` button).
  - Lay out `Estatísticas` **horizontally**: donut chart on the left, legend (`• Pendentes`, `• Concluídas`) + `Taxa de Conclusão` mini bar and percentage on the right, with a `Ver detalhes →` link in the card header.
  - In `Próximas Tarefas`, color the leading bullet by **task priority** (red/amber/green) rather than uniform blue, and show a calendar icon before each deadline.
  - In `Tags`, display rounded colored pill badges (`Trabalho 3`, `Estudo 1`, `Pessoal 1`) neatly wrapped inside its bottom-center card.

### 4. Agenda (`data/raw/ui/teteloso_agenda_interface.png` → `secondary-screens.tsx`)

- **Toolbar:** Add icons inside the `Semana` / `Dia` / `Mês` segmented pills, style the `< 19 – 25 de Maio, 2025 >` date selector as a centered rounded pill, and use the electric-blue `+ Novo Evento` button.
- **Weekly time grid:**
  - Format column headers cleanly as `Seg / 19/05` .. `Sáb / 24/05` (no trailing periods after weekday abbreviations) with a luminous cyan top accent bar and soft vertical spotlight tint on the active/current day column.
  - Render **category-specific icons** (e.g., `Video` for Trabalho/Reunião, `BookOpen` for Estudo, `Dumbbell` / `HeartPulse` for Saúde) inside event cards with glowing borders.
  - **Fix the `14:32` current-time pill collision:** position the cyan `14:32` pill cleanly in the time gutter so it never overlaps `14:00` (e.g., fade/offset colliding hour labels or give the pill clear background masking and alignment).
- **Detalhes do Evento (right panel):**
  - Display a larger category icon inline with the event title, capitalized `pt-BR` weekday (`Sábado, 24/05/2025`), time range, category pill, description, `Lembrete` dropdown pill (`30 min antes ▾`), and full-width evenly split action buttons with icons (`✎ Editar Evento` and `🗑 Excluir`).
- **Próximos Eventos (bottom-left) & Mini-calendário (bottom-right):**
  - Style `Ver todos →` as a clean cyan link (remove the gray opaque button background).
  - Show colored dot + category icon + title on the left, clean date/time in the middle, and a **colored category pill** (`Trabalho`, `Estudo`, `Saúde`) on the right.
  - Format the mini-calendar month header as `Maio 2025` (Title Case) and remove bottom crowding.

### 5. Notificações (`data/raw/ui/teteloso_screens.png` top → `secondary-screens.tsx`)

- **KPI strip (4 cards):**
  - Place the **large metric number above** the subtitle label (`Total de Notificações`, `Não Lidas`, `Lidas`, `Urgente`) with distinct colored icon badges and smooth, multi-point glowing sparklines derived from real notification timestamps (eliminating the flat-then-single-spike line artifact).
- **Main list + Detail split panel:**
  - Stretch the main notification list and `Detalhes da Notificação` cards to use the full available vertical space cleanly at 1536×1024 instead of stopping halfway down the viewport.
  - Style filter tabs as rounded pills (`Todas (N)`, `Não Lidas (N)`, `Lidas (N)`, `Urgentes (N)`) with glowing active state and `Mais recentes ▾` on the right.
  - **Rework notification rows to match the reference columns:**
    - Left: solid/tinted **circular semantic icon** (red `!` for Urgente, blue calendar for Evento, green check for Tarefa, blue `i` for Sistema, amber star for Dica).
    - Middle: title + concise 1-line subtitle.
    - Right-aligned fixed columns: **category pill badge** (`Urgente`, `Evento`, `Tarefa`, `Sistema`, `Dica`) aligned vertically across rows, compact time (`14:20`, `23/05`), and unread blue indicator dot.
  - **Rework `Detalhes da Notificação`:** place the large circular semantic icon horizontally beside the title and category pill, followed by body message, `Vencimento`/`Data` and `Categoria` metadata rows, and wide side-by-side `✓ Marcar como lida` + `🗑 Excluir` buttons.

### 6. Relatórios (`data/raw/ui/teteloso_screens.png` bottom-left → `secondary-screens.tsx`)

- **Sub-tabs:** Add icons to `Produtividade`, `Tarefas`, `Agenda`, and `Tempo` pills, with glowing active tab and `Últimos 30 dias ▾` aligned right.
- **3 KPI cards:** Stretch the 3-column KPI grid across **100% of the content width** (removing the right-side gap), placing the large bold metric on top and label underneath (`Taxa de Conclusão`, `Tarefas Realizadas`, `Tempo Focado`), with honest `—` / empty caption for `Tempo Focado`.
- **Produtividade ao Longo do Tempo:**
  - Expand the SVG chart plot to fill the card width properly (removing excessive left/right margins).
  - Format X-axis dates in Brazilian `DD/MM` (`18/05`..`24/05`).
  - Add glowing data-point dots, soft vertical gradient fill, and a highlighted callout badge on the latest point showing its real value.
- **Distribuição por Categoria & Atividades Recentes:**
  - Balance the donut + legend proportions next to the trend chart.
  - In `Atividades Recentes`, use single semantic colored icons (no duplicate leading dot) and clean `Hoje, 14:20` / `Ontem, 16:30` timestamps aligned on the right.

### 7. Configurações (`data/raw/ui/teteloso_screens.png` bottom-right → `secondary-screens.tsx`)

- **Sub-tabs:** Add icons to `Geral`, `Notificações`, `Aparência`, `Privacidade`, and `Backup` tabs with glowing active pill.
- **Fix broken spacing, padding, and vertical stretching:**
  - Size both left (`Preferências Gerais` + `Atalhos`) and right (`Tema e Aparência` + `Sobre o Teteloso`) columns to hug their content cleanly without stretching `Tema e Aparência` or `Sobre o Teteloso` into empty voids.
  - **Fix `Sobre o Teteloso` header padding and link layout:** restore normal panel header padding (currently touching the top-left border), group the `Documentação` and `GitHub` links neatly together with icons directly above the centered/full-width `Verificar Atualizações` button (instead of pushing them to opposite outer corners), and keep the flame-free `brand-mascot-genie.svg` sharp and well-proportioned.
  - Add subtle cyan icons beside `Idioma da interface`, `Fuso horário`, and `Formato de data` in `Preferências Gerais`, and align the `Claro | Escuro | Automático` and `Modernos | Clássicos` segmented pills with glowing active state.

## Tests and Verification

1. **Automated functional & responsive tests:**
   - Update and run `npm run typecheck`, `npm test`, and `npm run build` from `src/`.
   - Update and run `npm run test:e2e` from `src/` (Playwright at 1536×1024 and narrower responsive widths) ensuring zero console errors, zero horizontal overflow, zero bottom-button clipping on Dashboard, and intact CRUD/filter/navigation/settings flows.
   - Run `python3 -m unittest evals.tests.test_brand_svg`.
   - Run `cargo test --manifest-path src-tauri/Cargo.toml` if any DTO/label helper in Rust is adjusted.
2. **Visual comparison evidence (mandatory):**
   - Capture fresh screenshots of all 6 routes at `1536×1024` (and montage crops for Notificações/Relatórios/Configurações) and save updated evidence under `evals/traces/task-9/` (or update `evals/traces/` per repo convention).
   - Run `npm run compare:references` from `src/` and compare the before/after diagnostic metrics against Task 5 (`evals/traces/task-5/visual-comparison.json`).
   - **Visually inspect every single captured PNG side-by-side with `data/raw/ui/*.png`** before claiming completion—do not rely on pixel numbers alone.
   - Record the before/after review in `evals/scorecards/<date>-task-9-ui-reference-fidelity.md`.

## Completion Criteria

- All 6 screens are visibly and structurally aligned with `data/raw/ui/*.png` at 1536×1024 (including typography, Title Case vs. Dashboard uppercase rules, luminous electric-blue CTAs, Dashboard 5-row non-clipped task preview + KPI sparklines + `DD/MM` chart dates, Tarefas 2-column bottom layout for `Próximas Tarefas` + `Tags`, Agenda non-overlapping current-time indicator + category pills/icons, Notificações full-height aligned columns + circular icons, Relatórios full-width KPIs + full-width `DD/MM` chart, and Configurações properly padded/proportioned cards).
- No fabricated metrics, fake server status, or fake focus hours are introduced; unavailable native actions remain honestly disabled with `pt-BR` explanations.
- Responsive behavior at narrower viewports and keyboard/focus accessibility remain intact.
- Fresh side-by-side screenshot evidence and a new scorecard in `evals/scorecards/` document the visual improvements and any remaining intentional data-honesty deviations.
- All automated frontend, E2E, brand SVG, and Rust checks pass.

## Completion Report

Report every screen-by-screen visual change, before/after `compare:references` diagnostic metrics, files changed, tests executed and their exact results, and any intentional data-honesty differences kept by design. Update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md`.
