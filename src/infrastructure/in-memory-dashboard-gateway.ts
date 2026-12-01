import type { DashboardDto } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { dashboardSeed } from "@/infrastructure/dashboard-seed";

export class InMemoryDashboardGateway implements DashboardGateway {
  private snapshot: DashboardDto = structuredClone(dashboardSeed);

  async getDashboard(): Promise<DashboardDto> {
    return structuredClone(this.snapshot);
  }

  async markAllNotificationsRead(): Promise<void> {
    this.snapshot = {
      ...this.snapshot,
      notifications: this.snapshot.notifications.map((notification) => ({ ...notification, isRead: true })),
    };
  }
}
