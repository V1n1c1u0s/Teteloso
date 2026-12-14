import type { CreateTaskInput, DashboardDto, TaskDto } from "@/domain/dashboard-dto";

export interface DashboardGateway {
  getDashboard(): Promise<DashboardDto>;
  markAllNotificationsRead(): Promise<void>;
  createTask(input: CreateTaskInput): Promise<TaskDto>;
  updateTaskProgress(taskId: string, progress: number): Promise<TaskDto>;
}
