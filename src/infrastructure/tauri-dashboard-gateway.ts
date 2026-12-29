import { invoke } from "@tauri-apps/api/core";
import type {
  BackupRecordDto,
  CalendarEventDto,
  CalendarEventInput,
  CalendarRangeQuery,
  CreateTaskInput,
  DashboardDto,
  NotificationListQuery,
  NotificationPageDto,
  ReportsSummaryDto,
  TaskDto,
  TaskListQuery,
  TaskPageDto,
  UpdateTaskInput,
} from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";

const DEFAULT_TAURI_ERROR_MESSAGE = "Não foi possível concluir a operação solicitada.";

interface StructuredCommandError {
  code: string;
  message: string;
}

function isStructuredCommandError(value: unknown): value is StructuredCommandError {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as Record<string, unknown>).code === "string" &&
    typeof (value as Record<string, unknown>).message === "string"
  );
}

export class TauriCommandError extends Error {
  readonly code?: string;

  constructor(message: string, code?: string) {
    super(message);
    this.name = "TauriCommandError";
    this.code = code;
  }
}

export function extractTauriErrorMessage(
  error: unknown,
  fallback = DEFAULT_TAURI_ERROR_MESSAGE,
): string {
  if (isStructuredCommandError(error)) {
    const trimmed = error.message.trim();
    return trimmed.length > 0 ? trimmed : fallback;
  }
  if (error instanceof Error) {
    const trimmed = error.message.trim();
    return trimmed.length > 0 ? trimmed : fallback;
  }
  if (typeof error === "string") {
    const trimmed = error.trim();
    return trimmed.length > 0 ? trimmed : fallback;
  }
  return fallback;
}

function toTauriCommandError(error: unknown): TauriCommandError {
  if (error instanceof TauriCommandError) {
    return error;
  }
  const code = isStructuredCommandError(error) ? error.code : undefined;
  return new TauriCommandError(extractTauriErrorMessage(error), code);
}

async function invokeCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toTauriCommandError(error);
  }
}

export async function openExternalUrl(url: string): Promise<void> {
  if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
    await invokeCommand<void>("open_external_url", { url });
    return;
  }
  if (typeof window !== "undefined") {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

export class TauriDashboardGateway implements DashboardGateway {
  async getDashboard(): Promise<DashboardDto> {
    return invokeCommand<DashboardDto>("get_dashboard");
  }

  async listTasks(query?: TaskListQuery): Promise<TaskPageDto> {
    return invokeCommand<TaskPageDto>("list_tasks", { query });
  }

  async listCalendarEvents(query?: CalendarRangeQuery): Promise<CalendarEventDto[]> {
    return invokeCommand<CalendarEventDto[]>("list_calendar_events", { query });
  }

  async listNotifications(query?: NotificationListQuery): Promise<NotificationPageDto> {
    return invokeCommand<NotificationPageDto>("list_notifications", { query });
  }

  async getReportsSummary(days?: number): Promise<ReportsSummaryDto> {
    return invokeCommand<ReportsSummaryDto>("get_reports_summary", { days });
  }

  async markAllNotificationsRead(): Promise<void> {
    await invokeCommand("mark_all_notifications_read");
  }

  async markNotificationRead(notificationId: string): Promise<void> {
    await invokeCommand("mark_notification_read", { notificationId });
  }

  async deleteNotification(notificationId: string): Promise<void> {
    await invokeCommand("delete_notification", { notificationId });
  }

  createTask(input: CreateTaskInput): Promise<TaskDto> {
    return invokeCommand<TaskDto>("create_task", { request: input });
  }

  updateTaskProgress(taskId: string, progress: number): Promise<TaskDto> {
    return invokeCommand<TaskDto>("update_task_progress", { taskId, progress });
  }

  updateTask(taskId: string, input: UpdateTaskInput): Promise<TaskDto> {
    return invokeCommand<TaskDto>("update_task", { taskId, request: input });
  }

  async deleteTask(taskId: string): Promise<void> {
    await invokeCommand("delete_task", { taskId });
  }

  createCalendarEvent(input: CalendarEventInput): Promise<CalendarEventDto> {
    return invokeCommand<CalendarEventDto>("create_calendar_event", { request: input });
  }

  updateCalendarEvent(eventId: string, input: CalendarEventInput): Promise<CalendarEventDto> {
    return invokeCommand<CalendarEventDto>("update_calendar_event", { eventId, request: input });
  }

  async deleteCalendarEvent(eventId: string): Promise<void> {
    await invokeCommand("delete_calendar_event", { eventId });
  }

  async getRemindersEnabled(): Promise<boolean> {
    return invokeCommand<boolean>("get_reminders_enabled");
  }

  async setRemindersEnabled(enabled: boolean): Promise<void> {
    await invokeCommand("set_reminders_enabled", { enabled });
  }

  async getMinimizeToTray(): Promise<boolean> {
    return invokeCommand<boolean>("get_minimize_to_tray");
  }

  async setMinimizeToTray(enabled: boolean): Promise<void> {
    await invokeCommand("set_minimize_to_tray", { enabled });
  }

  async sendTestNotification(): Promise<void> {
    await invokeCommand("send_test_notification");
  }

  async syncDueNotifications(): Promise<number> {
    return invokeCommand<number>("sync_due_notifications");
  }

  async createEncryptedBackup(passphrase: string): Promise<BackupRecordDto> {
    return invokeCommand<BackupRecordDto>("create_encrypted_backup", { passphrase });
  }

  async listBackups(): Promise<BackupRecordDto[]> {
    return invokeCommand<BackupRecordDto[]>("list_backups");
  }
}
