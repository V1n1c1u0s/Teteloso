import { invoke } from "@tauri-apps/api/core";
import type { DashboardDto, SystemHealthDto } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { InMemoryDashboardGateway } from "@/infrastructure/in-memory-dashboard-gateway";

export class TauriDashboardGateway implements DashboardGateway {
  private readonly fallback = new InMemoryDashboardGateway();

  async getDashboard(): Promise<DashboardDto> {
    const dashboard = await this.fallback.getDashboard();
    const health = await invoke<SystemHealthDto>("get_system_health");
    return { ...dashboard, systemHealth: health };
  }

  markAllNotificationsRead(): Promise<void> {
    return this.fallback.markAllNotificationsRead();
  }
}
