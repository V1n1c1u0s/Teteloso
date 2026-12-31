"use client";

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { GetDashboard } from "@/application/use-cases/get-dashboard";
import type { DashboardDto } from "@/domain/dashboard-dto";
import { parseLocalPreferences } from "@/domain/local-preferences";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";
import { subscribeNotificationUpdates } from "@/infrastructure/notifications-events";

interface AppDataContextValue {
  gateway: DashboardGateway;
  dashboard: DashboardDto | null;
  loading: boolean;
  loadError: string | null;
  setLoadError: (message: string | null) => void;
  refreshDashboard: () => Promise<DashboardDto>;
  reloadDashboard: (errorMessage?: string) => Promise<void>;
}

const AppDataContext = createContext<AppDataContextValue | null>(null);

export function AppDataProvider({ children }: { children: ReactNode }) {
  const gateway = useMemo(() => createDashboardGateway(), []);
  const [dashboard, setDashboard] = useState<DashboardDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const refreshDashboard = useCallback(async () => {
    const snapshot = await new GetDashboard(gateway).execute();
    setDashboard(snapshot);
    setLoadError(null);
    return snapshot;
  }, [gateway]);

  const reloadDashboard = useCallback(async (errorMessage = "Não foi possível carregar os dados do painel.") => {
    setLoading(true);
    try {
      await refreshDashboard();
    } catch {
      setLoadError(errorMessage);
    } finally {
      setLoading(false);
    }
  }, [refreshDashboard]);

  useEffect(() => {
    void reloadDashboard();
    return subscribeNotificationUpdates(() => {
      void refreshDashboard().catch(() => {
        /* Keep last known snapshot when background notification refresh fails. */
      });
    });
  }, [refreshDashboard, reloadDashboard]);

  useEffect(() => {
    try {
      const saved = localStorage.getItem("teteloso.preferences");
      if (!saved) return;
      const preferences = parseLocalPreferences(saved);
      const media = window.matchMedia("(prefers-color-scheme: light)");
      const applyTheme = () => {
        document.documentElement.dataset.theme = preferences.theme === "Automático"
          ? media.matches ? "claro" : "escuro"
          : preferences.theme.toLowerCase();
      };
      applyTheme();
      document.documentElement.dataset.iconStyle = preferences.iconStyle.toLowerCase();
      document.documentElement.style.setProperty("--cyan", preferences.accent);
      if (preferences.theme === "Automático") {
        media.addEventListener("change", applyTheme);
        return () => media.removeEventListener("change", applyTheme);
      }
    } catch {
      /* Ignore storage errors and keep default dark sci-fi theme. */
    }
  }, []);

  const value = useMemo<AppDataContextValue>(() => ({
    gateway,
    dashboard,
    loading,
    loadError,
    setLoadError,
    refreshDashboard,
    reloadDashboard,
  }), [dashboard, gateway, loadError, loading, refreshDashboard, reloadDashboard]);

  return <AppDataContext.Provider value={value}>{children}</AppDataContext.Provider>;
}

export function useAppData(): AppDataContextValue {
  const context = useContext(AppDataContext);
  if (!context) {
    throw new Error("useAppData must be used inside AppDataProvider.");
  }
  return context;
}
