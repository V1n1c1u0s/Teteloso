import { describe, expect, it, vi } from "vitest";

const invokeMock = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

import {
  extractTauriErrorMessage,
  TauriCommandError,
  TauriDashboardGateway,
} from "@/infrastructure/tauri-dashboard-gateway";

describe("TauriDashboardGateway sanitized error handling", () => {
  it("extracts pt-BR messages from structured CommandErrorDto payloads", () => {
    expect(
      extractTauriErrorMessage({
        code: "PERSISTENCE_ERROR",
        message: "Não foi possível concluir a operação no banco de dados local.",
      }),
    ).toBe("Não foi possível concluir a operação no banco de dados local.");
  });

  it("falls back to safe default pt-BR copy for empty or unexpected errors", () => {
    expect(extractTauriErrorMessage({ code: "INTERNAL_ERROR", message: "   " })).toBe(
      "Não foi possível concluir a operação solicitada.",
    );
    expect(extractTauriErrorMessage(null)).toBe(
      "Não foi possível concluir a operação solicitada.",
    );
    expect(extractTauriErrorMessage({ unrelated: true })).toBe(
      "Não foi possível concluir a operação solicitada.",
    );
  });

  it("wraps rejected invoke structured errors into TauriCommandError with code and message", async () => {
    invokeMock.mockRejectedValueOnce({
      code: "NOTIFICATION_PERMISSION_DENIED",
      message: "Notificações desativadas no sistema operacional.",
    });

    const gateway = new TauriDashboardGateway();
    await expect(gateway.sendTestNotification()).rejects.toSatisfy((error: unknown) => {
      return (
        error instanceof TauriCommandError &&
        error.code === "NOTIFICATION_PERMISSION_DENIED" &&
        error.message === "Notificações desativadas no sistema operacional."
      );
    });
  });

  it("surfaces sanitized pt-BR validation errors when encrypted backup fails", async () => {
    invokeMock.mockRejectedValueOnce({
      code: "INVALID_BACKUP_PASSPHRASE",
      message: "A frase-chave de recuperação deve ter pelo menos 12 caracteres.",
    });

    const gateway = new TauriDashboardGateway();
    await expect(gateway.createEncryptedBackup("curta")).rejects.toSatisfy((error: unknown) => {
      return (
        error instanceof TauriCommandError &&
        error.code === "INVALID_BACKUP_PASSPHRASE" &&
        error.message === "A frase-chave de recuperação deve ter pelo menos 12 caracteres."
      );
    });
  });

  it("invokes split screen commands with typed query parameters", async () => {
    invokeMock.mockResolvedValueOnce({ items: [], total: 0 });
    invokeMock.mockResolvedValueOnce([]);
    invokeMock.mockResolvedValueOnce({ items: [], total: 0, unreadCount: 0 });
    invokeMock.mockResolvedValueOnce({
      totalTasks: 0,
      completedTasks: 0,
      inProgressTasks: 0,
      overdueTasks: 0,
      completionRate: 0,
      categories: [],
      history: [],
      recentNotifications: [],
    });

    const gateway = new TauriDashboardGateway();
    await gateway.listTasks({ status: "overdue", limit: 10, offset: 0 });
    await gateway.listCalendarEvents({ from: "2026-12-01T00:00:00Z", to: "2026-12-31T23:59:59Z" });
    await gateway.listNotifications({ unreadOnly: true, limit: 20 });
    await gateway.getReportsSummary(14);

    expect(invokeMock).toHaveBeenCalledWith("list_tasks", { query: { status: "overdue", limit: 10, offset: 0 } });
    expect(invokeMock).toHaveBeenCalledWith("list_calendar_events", { query: { from: "2026-12-01T00:00:00Z", to: "2026-12-31T23:59:59Z" } });
    expect(invokeMock).toHaveBeenCalledWith("list_notifications", { query: { unreadOnly: true, limit: 20 } });
    expect(invokeMock).toHaveBeenCalledWith("get_reports_summary", { days: 14 });
  });
});
