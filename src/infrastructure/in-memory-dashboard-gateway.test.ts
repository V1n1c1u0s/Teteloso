import { describe, expect, it } from "vitest";
import { InMemoryDashboardGateway } from "@/infrastructure/in-memory-dashboard-gateway";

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
});
