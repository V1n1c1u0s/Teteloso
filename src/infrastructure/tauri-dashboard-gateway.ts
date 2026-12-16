import { invoke } from "@tauri-apps/api/core";
import type { CalendarEventDto, CalendarEventInput, CreateTaskInput, DashboardDto, TaskDto, UpdateTaskInput } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";

export class TauriDashboardGateway implements DashboardGateway {
  async getDashboard(): Promise<DashboardDto> {
    return invoke<DashboardDto>("get_dashboard");
  }

  async markAllNotificationsRead(): Promise<void> {
    await invoke("mark_all_notifications_read");
  }

  async markNotificationRead(notificationId: string): Promise<void> {
    await invoke("mark_notification_read", { notificationId });
  }

  async deleteNotification(notificationId: string): Promise<void> {
    await invoke("delete_notification", { notificationId });
  }

  createTask(input: CreateTaskInput): Promise<TaskDto> {
    return invoke<TaskDto>("create_task", { request: input });
  }

  updateTaskProgress(taskId: string, progress: number): Promise<TaskDto> {
    return invoke<TaskDto>("update_task_progress", { taskId, progress });
  }

  updateTask(taskId: string, input: UpdateTaskInput): Promise<TaskDto> {
    return invoke<TaskDto>("update_task", { taskId, request: input });
  }

  async deleteTask(taskId: string): Promise<void> {
    await invoke("delete_task", { taskId });
  }

  createCalendarEvent(input: CalendarEventInput): Promise<CalendarEventDto> {
    return invoke<CalendarEventDto>("create_calendar_event", { request: input });
  }

  updateCalendarEvent(eventId: string, input: CalendarEventInput): Promise<CalendarEventDto> {
    return invoke<CalendarEventDto>("update_calendar_event", { eventId, request: input });
  }

  async deleteCalendarEvent(eventId: string): Promise<void> {
    await invoke("delete_calendar_event", { eventId });
  }
}
