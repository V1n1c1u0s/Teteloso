import { describe, expect, it } from "vitest";
import { InMemoryDashboardGateway } from "@/infrastructure/in-memory-dashboard-gateway";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";

describe("InMemoryDashboardGateway", () => {
  it("returns an isolated dashboard snapshot", async () => {
    const gateway = new InMemoryDashboardGateway();
    const first = await gateway.getDashboard();
    first.tasks.pop();

    const next = await gateway.getDashboard();
    expect(next.tasks).toHaveLength(6);
  });

  it("marks all notifications as read", async () => {
    const gateway = new InMemoryDashboardGateway();
    await gateway.markAllNotificationsRead();

    const dashboard = await gateway.getDashboard();
    expect(dashboard.notifications.every(({ isRead }) => isRead)).toBe(true);
  });

  it("creates a task, updates dashboard metrics, and emits a notification", async () => {
    const gateway = new InMemoryDashboardGateway();
    const before = await gateway.getDashboard();

    const created = await gateway.createTask({ title: "  Review logs  ", category: " Segurança ", description: " Details " });
    const dashboard = await gateway.getDashboard();

    expect(created.title).toBe("Review logs");
    expect(created.description).toBe("Details");
    expect(created.status).toBe("not_started");
    expect(dashboard.totalTasks).toBe(before.totalTasks + 1);
    expect(dashboard.tasks[0].id).toBe(created.id);
    expect(dashboard.categories.find(({ name }) => name === "Segurança")?.count).toBe(1);
    expect(dashboard.notifications[0].title).toBe("Nova tarefa • Segurança");
    expect(dashboard.notifications[0].message).toContain("Review logs");
    expect(dashboard.notifications[0].isRead).toBe(false);
  });

  it("persists progress updates and recalculates task status and metrics", async () => {
    const gateway = new InMemoryDashboardGateway();
    const created = await gateway.createTask({ title: "Complete report", category: "Reports" });
    const updated = await gateway.updateTaskProgress(created.id, 100);
    const dashboard = await gateway.getDashboard();

    expect(updated.status).toBe("completed");
    expect(dashboard.completedTasks).toBe(3);
    expect(dashboard.completionRate).toBeCloseTo((3 / 7) * 100);
  });

  it("updates and deletes task metadata without leaving stale aggregates", async () => {
    const gateway = new InMemoryDashboardGateway();
    const initial = (await gateway.getDashboard()).tasks[0];
    const updated = await gateway.updateTask(initial.id, {
      title: "Título revisado",
      category: "Trabalho",
      priority: "high",
      tags: ["Importante", "Rotina"],
    });
    expect(updated.title).toBe("Título revisado");
    expect(updated.priority).toBe("high");
    expect(updated.tags).toEqual(["Importante", "Rotina"]);
    await gateway.deleteTask(initial.id);
    const dashboard = await gateway.getDashboard();
    expect(dashboard.tasks).toHaveLength(5);
    expect(dashboard.totalTasks).toBe(5);
    expect(dashboard.categories.reduce((sum, item) => sum + item.count, 0)).toBe(5);
  });

  it("persists calendar event create, update, and delete in browser mode", async () => {
    const gateway = new InMemoryDashboardGateway();
    const created = await gateway.createCalendarEvent({
      title: "Consulta",
      category: "Saúde",
      startsAt: "2025-05-24T16:00",
      endsAt: "2025-05-24T17:00",
      reminderMinutes: 30,
    });
    expect((await gateway.getDashboard()).events.some(({ id }) => id === created.id)).toBe(true);
    await gateway.updateCalendarEvent(created.id, { title: "Consulta revisada", category: created.category, startsAt: created.startsAt, endsAt: created.endsAt, reminderMinutes: created.reminderMinutes });
    expect((await gateway.getDashboard()).events.find(({ id }) => id === created.id)?.title).toBe("Consulta revisada");
    await gateway.deleteCalendarEvent(created.id);
    expect((await gateway.getDashboard()).events.some(({ id }) => id === created.id)).toBe(false);
  });

  it("marks one notification read without changing the others", async () => {
    const gateway = new InMemoryDashboardGateway();
    const before = await gateway.getDashboard();
    await gateway.markNotificationRead(before.notifications[0].id);
    const after = await gateway.getDashboard();
    expect(after.notifications[0].isRead).toBe(true);
    expect(after.notifications.filter(({ isRead }) => !isRead)).toHaveLength(before.notifications.filter(({ isRead }) => !isRead).length - 1);
  });

  it("shares browser-mode task state across gateway factory calls", async () => {
    const firstGateway = createDashboardGateway();
    const secondGateway = createDashboardGateway();
    const created = await firstGateway.createTask({ title: "Shared task", category: "Other" });

    expect((await secondGateway.getDashboard()).tasks.some(({ id }) => id === created.id)).toBe(true);
  });

  it("rejects invalid task input in browser mode", async () => {
    const gateway = new InMemoryDashboardGateway();
    await expect(gateway.createTask({ title: "  ", category: "Reports" })).rejects.toThrow();
    await expect(gateway.updateTaskProgress("missing", 50)).rejects.toThrow();
    await expect(gateway.updateTaskProgress("task-1", 101)).rejects.toThrow();
  });

  it("emits notifications for task completion, calendar events, and test alerts while toggling reminders", async () => {
    const gateway = new InMemoryDashboardGateway();
    expect(await gateway.getRemindersEnabled()).toBe(true);
    await gateway.setRemindersEnabled(false);
    expect(await gateway.getRemindersEnabled()).toBe(false);
    expect(await gateway.getMinimizeToTray()).toBe(true);
    await gateway.setMinimizeToTray(false);
    expect(await gateway.getMinimizeToTray()).toBe(false);

    const task = await gateway.createTask({ title: "Finalizar testes", category: "Qualidade" });
    await gateway.updateTaskProgress(task.id, 100);
    await gateway.createCalendarEvent({
      title: "Revisão de release",
      category: "Trabalho",
      startsAt: "2025-05-24T16:00",
      endsAt: "2025-05-24T17:00",
      reminderMinutes: 30,
    });
    await gateway.sendTestNotification();

    const notices = (await gateway.getDashboard()).notifications;
    expect(notices.some(({ title, message, severity }) => title === "Tarefa concluída • Qualidade" && message.includes("Finalizar testes") && severity === "success")).toBe(true);
    expect(notices.some(({ title, message, category }) => title === "Evento agendado • Trabalho" && message.includes("Revisão de release") && category === "Agenda")).toBe(true);
    expect(notices.some(({ title }) => title === "Teteloso • Notificações ativas")).toBe(true);
  });

  it("validates recovery passphrase policy, enforces cooldown, and updates backup telemetry in browser mode", async () => {
    const gateway = new InMemoryDashboardGateway();
    await expect(gateway.createEncryptedBackup("short")).rejects.toThrow("12 caracteres");
    await expect(gateway.createEncryptedBackup("aaaaaaaaaaaa")).rejects.toThrow("12 caracteres");
    await expect(gateway.createEncryptedBackup(" frase-chave-segura-2026 ")).rejects.toThrow(
      "12 caracteres",
    );

    const record = await gateway.createEncryptedBackup("frase-chave-segura-2026");
    expect(record.status).toBe("completed");
    expect(record.fileName).toMatch(/^teteloso-backup-\d{14}-.*\.sqlite3$/);

    await expect(gateway.createEncryptedBackup("frase-chave-segura-2026")).rejects.toThrow(
      "Aguarde",
    );

    const history = await gateway.listBackups();
    expect(history).toHaveLength(1);
    expect(history[0].id).toBe(record.id);

    const dashboard = await gateway.getDashboard();
    expect(dashboard.systemHealth.lastBackup).toBe(record.completedAt);
  });

  it("supports split paginated/filtered endpoints for tasks, events, notifications, and reports", async () => {
    const gateway = new InMemoryDashboardGateway();
    const page = await gateway.listTasks({ limit: 2, offset: 1 });
    expect(page.total).toBe(6);
    expect(page.items).toHaveLength(2);

    const createdEvent = await gateway.createCalendarEvent({
      title: "Janela de filtro",
      category: "Trabalho",
      startsAt: "2026-06-15T10:00:00Z",
      endsAt: "2026-06-15T11:00:00Z",
      reminderMinutes: 15,
    });
    const events = await gateway.listCalendarEvents({ from: "2026-06-01T00:00:00Z", to: "2026-06-30T23:59:59Z" });
    expect(events.some((item) => item.id === createdEvent.id)).toBe(true);

    const notices = await gateway.listNotifications({ unreadOnly: true });
    expect(notices.items.every((item) => !item.isRead)).toBe(true);
    expect(notices.total).toBe(notices.unreadCount);

    const reports = await gateway.getReportsSummary(7);
    expect(reports.totalTasks).toBe(6);
    expect(reports.history.length).toBeLessThanOrEqual(7);
  });
});
