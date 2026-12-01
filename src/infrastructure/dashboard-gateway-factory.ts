import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { InMemoryDashboardGateway } from "@/infrastructure/in-memory-dashboard-gateway";
import { TauriDashboardGateway } from "@/infrastructure/tauri-dashboard-gateway";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function createDashboardGateway(): DashboardGateway {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    return new TauriDashboardGateway();
  }
  return new InMemoryDashboardGateway();
}
