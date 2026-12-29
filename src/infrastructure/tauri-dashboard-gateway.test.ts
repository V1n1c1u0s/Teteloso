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
});
