import type { DashboardDto } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";

export class GetDashboard {
  constructor(private readonly gateway: DashboardGateway) {}

  execute(): Promise<DashboardDto> {
    return this.gateway.getDashboard();
  }
}
