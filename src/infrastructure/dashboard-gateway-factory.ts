import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { InMemoryDashboardGateway } from "@/infrastructure/in-memory-dashboard-gateway";
import { TauriDashboardGateway } from "@/infrastructure/tauri-dashboard-gateway";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

let inMemoryGateway: InMemoryDashboardGateway | null = null;

export function isDesktopRuntime(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

export function isBrowserDemoMode(): boolean {
  return typeof window !== "undefined" && !window.__TAURI_INTERNALS__;
}

export function createDashboardGateway(): DashboardGateway {
  if (isDesktopRuntime()) {
    return new TauriDashboardGateway();
  }
  inMemoryGateway ??= new InMemoryDashboardGateway();
  return inMemoryGateway;
}
