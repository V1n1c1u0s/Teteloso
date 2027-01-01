import { expect, test } from "@playwright/test";

const referenceRoutes = [
  ["dashboard", "/", "DASHBOARD"],
  ["tasks", "/tarefas", "TAREFAS"],
  ["agenda", "/agenda", "AGENDA"],
  ["notifications", "/notificacoes", "NOTIFICAÇÕES"],
  ["reports", "/relatorios", "RELATÓRIOS"],
  ["settings", "/configuracoes", "CONFIGURAÇÕES"],
] as const;

for (const [name, route, title] of referenceRoutes) {
  test(`${name} renders at the 1536x1024 reference viewport`, async ({ page }) => {
    const pageErrors: string[] = [];
    page.on("pageerror", (error) => pageErrors.push(error.message));
    page.on("console", (message) => { if (message.type() === "error") pageErrors.push(message.text()); });
    await page.setViewportSize({ width: 1536, height: 1024 });
    await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
    await page.goto(route);
    await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
    await expect(page.locator(".sidebar")).toBeVisible();
    await expect(page.getByTestId("demo-mode-banner")).toBeVisible();
    await expect(page.locator(".system-status")).toBeVisible();
    if (name === "dashboard") {
      await expect(page.locator(".kpi-grid")).toBeVisible();
      await expect(page.locator(".performance-panel")).toBeVisible();
      await expect(page.locator(".calendar-panel")).toBeVisible();
      await expect(page.locator(".category-panel")).toBeVisible();
      await expect(page.locator(".notifications-panel")).toBeVisible();
      await expect(page.getByRole("link", { name: /ver todas as tarefas/i })).toBeInViewport();
    } else if (name === "agenda") {
      await expect(page.locator(".week-calendar")).toBeVisible();
      await expect(page.locator(".event-detail")).toBeVisible();
      await expect(page.locator(".mini-agenda-calendar")).toBeVisible();
    } else if (name === "tasks") {
      await expect(page.locator(".task-reference-table")).toBeVisible();
      await expect(page.locator(".task-create-form")).toBeVisible();
      await expect(page.locator(".task-reference-stats")).toBeVisible();
      await expect(page.locator(".task-reference-bottom")).toBeVisible();
    } else if (name === "notifications") {
      await expect(page.locator(".notification-summary-grid")).toBeVisible();
      await expect(page.locator(".notification-screen-panel")).toBeVisible();
      await expect(page.locator(".notification-detail-panel")).toBeVisible();
    } else if (name === "reports") {
      await expect(page.locator(".report-tabs")).toBeVisible();
      await expect(page.locator(".report-history-chart")).toBeVisible();
      await expect(page.locator(".category-donut-panel")).toBeVisible();
      await expect(page.locator(".report-activity-panel")).toBeVisible();
    } else if (name === "settings") {
      await expect(page.locator(".settings-tabs")).toBeVisible();
      await expect(page.locator(".appearance-panel")).toBeVisible();
      await expect(page.locator(".about-mascot")).toBeVisible();
      await expect(page.locator(".about-mascot")).toHaveAttribute("src", "/assets/brand/brand-mascot-genie.webp");
    }
    await page.waitForFunction(() => Array.from(document.images).every((image) => image.complete));
    const brokenImages = await page.locator("img").evaluateAll((images) => images
      .filter((image) => {
        const htmlImage = image as HTMLImageElement;
        return !htmlImage.complete || htmlImage.naturalWidth === 0;
      })
      .map((image) => image.getAttribute("src")));
    expect(brokenImages, `Images failed to load: ${brokenImages.join(", ")}`).toEqual([]);
    expect(pageErrors).toEqual([]);
    await page.screenshot({ path: `test-results/screens/${name}.png` });
    if (name === "notifications") {
      await page.setViewportSize({ width: 1536, height: 535 });
      await expect(page.locator(".notification-detail-panel")).toBeInViewport();
      await expect(page.locator(".full-notification").last()).toBeInViewport({ ratio: 0.9 });
      await page.screenshot({ path: "test-results/screens/notifications-montage-viewport.png" });
    }
    if (name === "reports" || name === "settings") {
      await page.setViewportSize({ width: 1536, height: 960 });
      await page.screenshot({ path: `test-results/screens/${name}-montage-viewport.png` });
    }
  });
}

test("task creation and progress updates work across route navigation", async ({ page }) => {
  await page.setViewportSize({ width: 1536, height: 1024 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/tarefas");
  await page.getByRole("button", { name: /nova tarefa/i }).first().click();
  await page.getByRole("textbox", { name: "Título" }).fill("Revisar fluxo de simulação");
  await page.getByPlaceholder("Categoria").fill("Testes");
  await page.getByRole("button", { name: /criar tarefa/i }).last().click();
  await expect(page.getByText("Revisar fluxo de simulação").first()).toBeVisible();
  await page.getByLabel("Atualizar progresso de Revisar fluxo de simulação").selectOption("100");
  await expect(page.getByText("CONCLUÍDA").first()).toBeVisible();
  await page.getByRole("link", { name: /dashboard/i }).click();
  await expect(page.getByText("Revisar fluxo de simulação").first()).toBeVisible();
  await page.getByRole("link", { name: "Tarefas", exact: true }).click();
  await page.getByRole("button", { name: "Editar Revisar fluxo de simulação" }).click();
  await page.getByPlaceholder("Ex.: Revisar relatório mensal").fill("Revisar fluxo diário");
  await page.getByRole("button", { name: "SALVAR ALTERAÇÕES" }).click();
  await expect(page.getByText("Revisar fluxo diário").first()).toBeVisible();
  await page.getByRole("button", { name: "Excluir Revisar fluxo diário" }).click();
  await expect(page.getByRole("alertdialog", { name: "Excluir tarefa?" })).toBeVisible();
  await page.getByRole("button", { name: "Excluir tarefa" }).click();
  await expect(page.getByText("Revisar fluxo diário")).toHaveCount(0);
});

test("fixed-clock multi-day workflow changes a task to overdue", async ({ page }) => {
  await page.setViewportSize({ width: 1536, height: 1024 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/tarefas");
  await page.getByRole("textbox", { name: "Título" }).fill("Conferir fatura mensal");
  await page.getByPlaceholder("Categoria").fill("Finanças");
  await page.getByLabel("Data de prazo").fill("2025-05-25");
  await page.getByLabel("Horário de prazo").fill("15:00");
  await page.getByRole("button", { name: /criar tarefa/i }).last().click();
  await page.getByLabel("Atualizar progresso de Conferir fatura mensal").selectOption("50");
  await expect(page.getByText("EM ANDAMENTO").first()).toBeVisible();
  await page.clock.setFixedTime(new Date("2025-05-26T16:00:00"));
  await page.getByLabel("Atualizar progresso de Conferir fatura mensal").selectOption("75");
  await expect(page.getByText("ATRASADA").first()).toBeVisible();
});

test("calendar event CRUD and notification filters are usable", async ({ page }) => {
  await page.setViewportSize({ width: 1536, height: 1024 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/agenda");
  await page.getByRole("button", { name: /novo evento/i }).click();
  await page.getByLabel(/título/i).fill("Consulta de rotina");
  await page.getByLabel(/categoria/i).fill("Saúde");
  await page.getByLabel("Data de início").fill("2025-05-24");
  await page.getByLabel("Horário de início").fill("14:30");
  await page.getByLabel("Data de término").fill("2025-05-24");
  await page.getByLabel("Horário de término").fill("15:30");
  await page.getByRole("button", { name: "CRIAR EVENTO" }).click();
  await expect(page.getByText("Consulta de rotina").first()).toBeVisible();
  const overlappingEvent = await page.locator(".week-event").filter({ hasText: "Consulta de rotina" }).boundingBox();
  expect(overlappingEvent?.width).toBeLessThan(80);
  await page.getByRole("button", { name: "Editar evento" }).click();
  await page.getByLabel(/título/i).last().fill("Consulta revisada");
  await page.getByRole("button", { name: "SALVAR ALTERAÇÕES" }).click();
  await expect(page.getByText("Consulta revisada").first()).toBeVisible();
  await page.getByRole("button", { name: "Excluir", exact: true }).click();
  await expect(page.getByRole("alertdialog", { name: "Excluir evento?" })).toBeVisible();
  await page.getByRole("button", { name: "Excluir evento" }).click();
  await expect(page.getByText("Consulta revisada")).toHaveCount(0);
  await page.goto("/notificacoes");
  await page.getByRole("button", { name: /urgentes/i }).click();
  await expect(page.getByText("Prazo da tarefa: Finalizar relatório do projeto").first()).toBeVisible();
  await expect(page.getByText("Evento confirmado: Reunião do Projeto")).toHaveCount(0);
  await page.getByRole("button", { name: "Marcar como lida" }).click();
  await expect(page.getByText("Categoria: Tarefas")).toBeVisible();
  await expect(page.getByRole("button", { name: "Já lida" })).toBeDisabled();
  await page.getByRole("button", { name: "Excluir", exact: true }).click();
  await expect(page.getByRole("alertdialog", { name: "Excluir notificação?" })).toBeVisible();
  await page.getByRole("button", { name: "Excluir notificação" }).click();
  await expect(page.getByText("Prazo da tarefa: Finalizar relatório do projeto")).toHaveCount(0);
});

test("reference tabs switch to their corresponding real-data states", async ({ page }) => {
  await page.setViewportSize({ width: 1536, height: 1024 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/relatorios");
  await page.getByRole("button", { name: "Tarefas", exact: true }).click();
  await expect(page.getByText("STATUS DAS TAREFAS")).toBeVisible();
  await page.getByRole("button", { name: "Agenda", exact: true }).click();
  await expect(page.getByText("EVENTOS NA AGENDA")).toBeVisible();
  await page.getByRole("button", { name: "Tempo", exact: true }).click();
  await expect(page.getByText("SEM REGISTROS DE TEMPO")).toBeVisible();

  await page.goto("/agenda");
  await page.getByRole("button", { name: "Mês", exact: true }).click();
  await expect(page.locator(".agenda-month-grid")).toBeVisible();
  await page.getByRole("button", { name: "Dia", exact: true }).click();
  await expect(page.locator(".week-day-columns")).toBeVisible();
});

test("screens remain within a narrow mobile viewport", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  for (const route of ["/", "/tarefas", "/agenda", "/notificacoes", "/relatorios", "/configuracoes"]) {
    await page.goto(route);
    await expect(page.locator(".app-shell")).toBeVisible();
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    expect(overflow, `Horizontal page overflow on ${route}`).toBe(false);
  }
});

test("settings appearance choices persist locally and native integrations are disabled", async ({ page }) => {
  await page.goto("/configuracoes");
  await page.getByRole("button", { name: "Claro", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "claro");
  await page.getByRole("button", { name: "Selecionar cor #00d3b7" }).click();
  await expect(page.getByRole("button", { name: "Selecionar cor #00d3b7" })).toHaveAttribute("aria-pressed", "true");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "claro");
  await expect(page.getByRole("button", { name: /iniciar com o sistema/i })).toBeDisabled();
  const trayToggle = page.getByRole("button", { name: /minimizar para a bandeja/i });
  await expect(trayToggle).toBeEnabled();
  await trayToggle.click();
  await expect(trayToggle).toHaveAttribute("aria-pressed", "false");
  await page.getByRole("button", { name: "Notificações", exact: true }).click();
  const remindersToggle = page.getByRole("button", { name: /lembretes de tarefas e eventos/i });
  await expect(remindersToggle).toBeEnabled();
  await remindersToggle.click();
  await expect(page.getByText(/lembretes nativos pausados/i)).toBeVisible();
  await page.getByRole("button", { name: /testar notificação/i }).click();
  await expect(page.getByText(/notificação de teste enviada/i)).toBeVisible();
});

test("global search navigates to matching tasks", async ({ page }) => {
  await page.setViewportSize({ width: 1536, height: 1024 });
  await page.goto("/");
  await page.getByRole("button", { name: /Buscar tarefas, relatórios/i }).click();
  await expect(page.getByRole("dialog", { name: "Busca global" })).toBeVisible();
  await page.keyboard.press("Escape");
  await page.evaluate(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true })));
  await expect(page.getByRole("dialog", { name: "Busca global" })).toBeVisible();
  await page.getByPlaceholder("Buscar tarefas, relatórios...").fill("Planejar TCC");
  await expect(page.getByRole("link", { name: /Planejar TCC/ })).toBeVisible();
  await page.getByRole("link", { name: /Planejar TCC/ }).click();
  await expect(page).toHaveURL(/tarefas/);
});

test("agenda expands hour axis for late-night events and preserves task due times", async ({ page }) => {
  await page.setViewportSize({ width: 1536, height: 1024 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/agenda");
  await page.getByRole("button", { name: /novo evento/i }).click();
  await page.getByLabel(/título/i).fill("Deploy noturno");
  await page.getByLabel(/categoria/i).fill("Trabalho");
  await page.getByLabel("Data de início").fill("2025-05-24");
  await page.getByLabel("Horário de início").fill("21:30");
  await page.getByLabel("Data de término").fill("2025-05-24");
  await page.getByLabel("Horário de término").fill("22:30");
  await page.getByRole("button", { name: "CRIAR EVENTO" }).click();
  await expect(page.getByText("Deploy noturno").first()).toBeVisible();
  await expect(page.locator(".week-time-axis").getByText("22:00")).toBeVisible();
  await expect(page.locator(".event-detail").getByText("21:30 – 22:30")).toBeVisible();

  // Regression test: changing ONLY the task time without touching the date must auto-fill today and succeed.
  await page.goto("/tarefas");
  await page.getByRole("textbox", { name: "Título" }).fill("Enviar relatório final");
  await page.getByPlaceholder("Categoria").fill("Trabalho");
  await page.getByLabel("Horário de prazo").fill("19:45");
  await expect(page.getByLabel("Data de prazo")).toHaveValue("2025-05-24");
  await page.getByRole("button", { name: /criar tarefa/i }).last().click();
  await expect(page.locator(".task-table-row").filter({ hasText: "Enviar relatório final" }).getByText("Hoje 19:45")).toBeVisible();
});

test("long task and notification lists stay bounded with internal scrollbars", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/tarefas");

  for (let index = 1; index <= 6; index += 1) {
    await page.getByRole("textbox", { name: "Título" }).fill(`Tarefa extra de rolagem ${index}`);
    await page.getByPlaceholder("Categoria").fill(index % 2 === 0 ? "Trabalho" : "Estudo");
    await page.getByRole("button", { name: /criar tarefa/i }).last().click();
    await expect(page.getByText(`Tarefa extra de rolagem ${index}`).first()).toBeVisible();
  }

  const taskScrollMetrics = await page.locator(".task-table-scroll").evaluate((element) => {
    element.scrollTop = 180;
    return {
      scrollHeight: element.scrollHeight,
      clientHeight: element.clientHeight,
      scrollTop: element.scrollTop,
    };
  });
  expect(taskScrollMetrics.scrollHeight).toBeGreaterThan(taskScrollMetrics.clientHeight);
  expect(taskScrollMetrics.scrollTop).toBeGreaterThan(0);

  const taskTableBox = await page.locator(".task-reference-table").boundingBox();
  expect(taskTableBox?.height).toBeLessThanOrEqual(520);
  await expect(page.locator(".task-table-header")).toBeInViewport();
  await expect(page.locator(".task-reference-bottom")).toBeInViewport();

  await page.getByRole("navigation", { name: "Navegação principal" }).getByRole("link", { name: "Notificações", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1, name: "NOTIFICAÇÕES" })).toBeVisible();

  const notificationScrollMetrics = await page.locator(".full-notification-list").evaluate((element) => {
    element.scrollTop = 180;
    return {
      scrollHeight: element.scrollHeight,
      clientHeight: element.clientHeight,
      scrollTop: element.scrollTop,
    };
  });
  expect(notificationScrollMetrics.scrollHeight).toBeGreaterThan(notificationScrollMetrics.clientHeight);
  expect(notificationScrollMetrics.scrollTop).toBeGreaterThan(0);

  const notificationPanelBox = await page.locator(".notification-screen-panel").boundingBox();
  expect((notificationPanelBox?.y ?? 0) + (notificationPanelBox?.height ?? 0)).toBeLessThanOrEqual(960);
  const pageScrollHeight = await page.evaluate(() => document.documentElement.scrollHeight);
  expect(pageScrollHeight).toBeLessThanOrEqual(960);
});

test("persistent AppShell keeps sidebar and brand images mounted across route navigation", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.clock.install({ time: new Date("2025-05-24T14:32:08") });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "DASHBOARD" })).toBeVisible();

  await page.evaluate(() => {
    const win = window as unknown as Record<string, Element | null>;
    win.__persistedSidebar = document.querySelector(".sidebar");
    win.__persistedLockupImg = document.querySelector(".brand-lockup img");
    win.__persistedAvatarImg = document.querySelector(".profile-avatar img");
  });

  const nav = page.getByRole("navigation", { name: "Navegação principal" });
  for (const [label, heading] of [
    ["Tarefas", "TAREFAS"],
    ["Agenda", "AGENDA"],
    ["Notificações", "NOTIFICAÇÕES"],
    ["Relatórios", "RELATÓRIOS"],
    ["Configurações", "CONFIGURAÇÕES"],
    ["Dashboard", "DASHBOARD"],
  ] as const) {
    await nav.getByRole("link", { name: label, exact: true }).click();
    await expect(page.getByRole("heading", { level: 1, name: heading })).toBeVisible();
    const check = await page.evaluate(() => {
      const win = window as unknown as Record<string, Element | null>;
      const h1 = document.querySelector(".view-heading h1");
      const navLink = document.querySelector(".nav-link");
      return {
        sameNodes:
          win.__persistedSidebar === document.querySelector(".sidebar")
          && win.__persistedLockupImg === document.querySelector(".brand-lockup img")
          && win.__persistedAvatarImg === document.querySelector(".profile-avatar img"),
        headingFont: h1 ? getComputedStyle(h1).fontFamily : "",
        navFont: navLink ? getComputedStyle(navLink).fontFamily : "",
      };
    });
    expect(check.sameNodes, `Sidebar or brand images remounted when navigating to ${label}`).toBe(true);
    expect(check.headingFont, `Expected Inter on ${label} heading`).toContain("Inter");
    expect(check.headingFont).not.toContain("Barlow");
    expect(check.navFont, `Expected Inter on ${label} sidebar nav`).toContain("Inter");
    expect(check.navFont).not.toContain("Barlow");
  }
});
