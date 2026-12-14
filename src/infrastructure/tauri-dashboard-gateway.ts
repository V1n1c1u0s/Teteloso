import { invoke } from "@tauri-apps/api/core";
import type { CreateTaskInput, DashboardDto, TaskDto } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";

export class TauriDashboardGateway implements DashboardGateway {
  async getDashboard(): Promise<DashboardDto> {
    return invoke<DashboardDto>("get_dashboard");
  }

  async markAllNotificationsRead(): Promise<void> {
    await invoke("mark_all_notifications_read");
  }

  createTask(input: CreateTaskInput): Promise<TaskDto> {
    return invoke<TaskDto>("create_task", { request: input });
  }

  updateTaskProgress(taskId: string, progress: number): Promise<TaskDto> {
    return invoke<TaskDto>("update_task_progress", { taskId, progress });
  }
}
