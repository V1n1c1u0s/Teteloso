export type TaskStatus = "not_started" | "in_progress" | "completed" | "overdue";
export type NotificationSeverity = "success" | "info" | "warning" | "error";

export interface TaskDto {
  id: string;
  title: string;
  category: string;
  description?: string | null;
  progress: number;
  status: TaskStatus;
  dueLabel: string;
  dueAt: string;
}

export interface CreateTaskInput {
  title: string;
  category: string;
  description?: string;
  dueAt?: string | null;
}

export interface NotificationDto {
  id: string;
  title: string;
  message: string;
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

export interface DashboardDto {
  totalTasks: number;
  completedTasks: number;
  inProgressTasks: number;
  overdueTasks: number;
  completionRate: number;
  weeklyChange: number;
  historicalDataAvailable: boolean;
  tasks: TaskDto[];
  categories: CategoryMetricDto[];
  notifications: NotificationDto[];
  upcomingTasks: TaskDto[];
  systemHealth: SystemHealthDto;
}
