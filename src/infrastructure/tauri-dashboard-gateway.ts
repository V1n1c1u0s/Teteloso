import { invoke } from "@tauri-apps/api/core";
import type { DashboardDto } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";

export class TauriDashboardGateway implements DashboardGateway {
  async getDashboard(): Promise<DashboardDto> {
    return invoke<DashboardDto>("get_dashboard");
  }

  async markAllNotificationsRead(): Promise<void> {
    await invoke("mark_all_notifications_read");
  }
}
