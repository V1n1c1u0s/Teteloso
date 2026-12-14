import { describe, expect, it } from "vitest";
import { InMemoryDashboardGateway } from "@/infrastructure/in-memory-dashboard-gateway";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";

describe("InMemoryDashboardGateway", () => {
  it("returns an isolated dashboard snapshot", async () => {
    const gateway = new InMemoryDashboardGateway();
    const first = await gateway.getDashboard();
    first.tasks.pop();

    const next = await gateway.getDashboard();
    expect(next.tasks).toHaveLength(5);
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
    expect(dashboard.categories.find(({ name }) => name === "Segurança")?.count).toBe(33);
    expect(dashboard.notifications[0].title).toBe("Nova tarefa criada");
    expect(dashboard.notifications[0].isRead).toBe(false);
  });

  it("persists progress updates and recalculates task status and metrics", async () => {
    const gateway = new InMemoryDashboardGateway();
    const created = await gateway.createTask({ title: "Complete report", category: "Reports" });
    const updated = await gateway.updateTaskProgress(created.id, 100);
    const dashboard = await gateway.getDashboard();

    expect(updated.status).toBe("completed");
    expect(dashboard.completedTasks).toBe(86);
    expect(dashboard.completionRate).toBeCloseTo((86 / 129) * 100);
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
});
