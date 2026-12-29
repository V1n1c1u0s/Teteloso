export type TaskStatus = "not_started" | "in_progress" | "completed" | "overdue";
export type NotificationSeverity = "success" | "info" | "warning" | "error";
export type TaskPriority = "high" | "medium" | "low";

export interface TaskDto {
  id: string;
  title: string;
  category: string;
  description?: string | null;
  progress: number;
  status: TaskStatus;
  dueLabel: string;
  dueAt: string;
  priority: TaskPriority;
  tags: string[];
}

export interface CreateTaskInput {
  title: string;
  category: string;
  description?: string;
  dueAt?: string | null;
  priority?: TaskPriority;
  tags?: string[];
}

export type UpdateTaskInput = CreateTaskInput;

export interface CalendarEventDto {
  id: string;
  title: string;
  category: string;
  description: string | null;
  startsAt: string;
  endsAt: string;
  reminderMinutes: number | null;
}

export interface CalendarEventInput {
  title: string;
  category: string;
  description?: string;
  startsAt: string;
  endsAt: string;
  reminderMinutes?: number | null;
}

export interface PerformancePoint {
  date: string;
  completed: number;
  inProgress: number;
  overdue: number;
}

export interface NotificationDto {
  id: string;
  title: string;
  message: string;
  category: string;
  severity: NotificationSeverity;
  isRead: boolean;
  createdAt?: string;
}

export interface CategoryMetricDto {
  name: string;
  count: number;
  color: string;
}

export interface SystemHealthDto {
  databaseStatus: "available" | "unavailable";
  lastBackup: string | null;
  appVersion: string;
}

export interface BackupRecordDto {
  id: string;
  completedAt: string;
  status: "completed" | "failed" | string;
  fileName: string;
}

export interface TaskListQuery {
  status?: TaskStatus;
  category?: string;
  search?: string;
  limit?: number;
  offset?: number;
}

export interface TaskPageDto {
  items: TaskDto[];
  total: number;
}

export interface CalendarRangeQuery {
  from?: string;
  to?: string;
}

export interface NotificationListQuery {
  unreadOnly?: boolean;
  category?: string;
  limit?: number;
  offset?: number;
}

export interface NotificationPageDto {
  items: NotificationDto[];
  total: number;
  unreadCount: number;
}

export interface ReportsSummaryDto {
  totalTasks: number;
  completedTasks: number;
  inProgressTasks: number;
  overdueTasks: number;
  completionRate: number;
  categories: CategoryMetricDto[];
  history: PerformancePoint[];
  recentNotifications: NotificationDto[];
}

export interface DashboardDto {
  totalTasks: number;
  completedTasks: number;
  inProgressTasks: number;
  overdueTasks: number;
  completionRate: number;
  weeklyChange: number;
  weeklyComparisonAvailable: boolean;
  historicalDataAvailable: boolean;
  tasks: TaskDto[];
  categories: CategoryMetricDto[];
  notifications: NotificationDto[];
  upcomingTasks: TaskDto[];
  events: CalendarEventDto[];
  history: PerformancePoint[];
  systemHealth: SystemHealthDto;
}
