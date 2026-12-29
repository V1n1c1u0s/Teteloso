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

export interface DashboardGateway {
  getDashboard(): Promise<DashboardDto>;
  listTasks(query?: TaskListQuery): Promise<TaskPageDto>;
  listCalendarEvents(query?: CalendarRangeQuery): Promise<CalendarEventDto[]>;
  listNotifications(query?: NotificationListQuery): Promise<NotificationPageDto>;
  getReportsSummary(days?: number): Promise<ReportsSummaryDto>;
  markAllNotificationsRead(): Promise<void>;
  markNotificationRead(notificationId: string): Promise<void>;
  deleteNotification(notificationId: string): Promise<void>;
  createTask(input: CreateTaskInput): Promise<TaskDto>;
  updateTaskProgress(taskId: string, progress: number): Promise<TaskDto>;
  updateTask(taskId: string, input: UpdateTaskInput): Promise<TaskDto>;
  deleteTask(taskId: string): Promise<void>;
  createCalendarEvent(input: CalendarEventInput): Promise<CalendarEventDto>;
  updateCalendarEvent(eventId: string, input: CalendarEventInput): Promise<CalendarEventDto>;
  deleteCalendarEvent(eventId: string): Promise<void>;
  getRemindersEnabled(): Promise<boolean>;
  setRemindersEnabled(enabled: boolean): Promise<void>;
  getMinimizeToTray(): Promise<boolean>;
  setMinimizeToTray(enabled: boolean): Promise<void>;
  sendTestNotification(): Promise<void>;
  syncDueNotifications(): Promise<number>;
  createEncryptedBackup(passphrase: string): Promise<BackupRecordDto>;
  listBackups(): Promise<BackupRecordDto[]>;
}
