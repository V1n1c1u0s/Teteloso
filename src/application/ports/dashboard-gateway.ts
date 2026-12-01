import type { DashboardDto } from "@/domain/dashboard-dto";

export interface DashboardGateway {
  getDashboard(): Promise<DashboardDto>;
  markAllNotificationsRead(): Promise<void>;
}
