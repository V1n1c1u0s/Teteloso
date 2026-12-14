import type { CreateTaskInput, DashboardDto, TaskDto, TaskStatus } from "@/domain/dashboard-dto";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { dashboardSeed } from "@/infrastructure/dashboard-seed";

export class InMemoryDashboardGateway implements DashboardGateway {
  private snapshot: DashboardDto = structuredClone(dashboardSeed);

  async getDashboard(): Promise<DashboardDto> {
    return structuredClone(this.snapshot);
  }

  async markAllNotificationsRead(): Promise<void> {
    this.snapshot = {
      ...this.snapshot,
      notifications: this.snapshot.notifications.map((notification) => ({ ...notification, isRead: true })),
    };
  }

  async createTask(input: CreateTaskInput): Promise<TaskDto> {
    const title = input.title.trim();
    const categoryName = input.category.trim();
    const description = input.description?.trim() || null;
    if (!title || title.length > 120) throw new Error("O título é obrigatório e deve ter até 120 caracteres.");
    if (!categoryName || categoryName.length > 60) throw new Error("A categoria é obrigatória e deve ter até 60 caracteres.");
    if (description && description.length > 1000) throw new Error("A descrição deve ter até 1000 caracteres.");
    const dueAt = input.dueAt?.trim() || "";
    if (dueAt && Number.isNaN(new Date(dueAt).getTime())) throw new Error("A data informada é inválida.");
    const status = getTaskStatus(0, dueAt);
    const task: TaskDto = {
      id: globalThis.crypto?.randomUUID?.() ?? `task-${Date.now()}-${Math.random()}`,
      title,
      description,
      category: categoryName,
      progress: 0,
      status,
      dueAt,
      dueLabel: formatDueLabel(dueAt, status),
    };
    const timestamp = new Date().toISOString();
    const category = this.snapshot.categories.find(({ name }) => name === task.category);
    this.snapshot = {
      ...this.snapshot,
      totalTasks: this.snapshot.totalTasks + 1,
      overdueTasks: this.snapshot.overdueTasks + Number(task.status === "overdue"),
      categories: category
        ? this.snapshot.categories.map((item) => item.name === task.category ? { ...item, count: item.count + 1 } : item)
        : [...this.snapshot.categories, { name: task.category, count: 1, color: "#f6bd4c" }],
      completionRate: (this.snapshot.completedTasks / (this.snapshot.totalTasks + 1)) * 100,
      tasks: [task, ...this.snapshot.tasks],
      upcomingTasks: task.dueAt && task.status !== "overdue"
        ? [task, ...this.snapshot.upcomingTasks].sort((left, right) => left.dueAt.localeCompare(right.dueAt))
        : this.snapshot.upcomingTasks,
      notifications: [{
        id: globalThis.crypto?.randomUUID?.() ?? `notice-${Date.now()}-${Math.random()}`,
        title: "Nova tarefa criada",
        message: `${task.title} foi adicionada às tarefas.`,
        severity: "info",
        isRead: false,
        createdAt: timestamp,
      }, ...this.snapshot.notifications],
    };
    return structuredClone(task);
  }

  async updateTaskProgress(taskId: string, progress: number): Promise<TaskDto> {
    if (!Number.isInteger(progress) || progress < 0 || progress > 100) {
      throw new Error("O progresso deve estar entre 0% e 100%.");
    }
    const existing = this.snapshot.tasks.find(({ id }) => id === taskId);
    if (!existing) throw new Error("Tarefa não encontrada.");
    const status = getTaskStatus(progress, existing.dueAt);
    const updated: TaskDto = { ...existing, progress, status, dueLabel: formatDueLabel(existing.dueAt, status) };
    const statusDelta = (field: "completedTasks" | "inProgressTasks" | "overdueTasks") =>
      Number(status === statusForMetric[field]) - Number(existing.status === statusForMetric[field]);
    this.snapshot = {
      ...this.snapshot,
      tasks: this.snapshot.tasks.map((task) => task.id === taskId ? updated : task),
      upcomingTasks: [
        ...this.snapshot.upcomingTasks.filter((task) => task.id !== taskId),
        ...(updated.dueAt && updated.status !== "completed" && updated.status !== "overdue" ? [updated] : []),
      ].sort((left, right) => left.dueAt.localeCompare(right.dueAt)),
      completedTasks: this.snapshot.completedTasks + statusDelta("completedTasks"),
      inProgressTasks: this.snapshot.inProgressTasks + statusDelta("inProgressTasks"),
      overdueTasks: this.snapshot.overdueTasks + statusDelta("overdueTasks"),
      completionRate: (this.snapshot.completedTasks + statusDelta("completedTasks")) / this.snapshot.totalTasks * 100,
    };
    return structuredClone(updated);
  }
}

const statusForMetric: Record<"completedTasks" | "inProgressTasks" | "overdueTasks", TaskStatus> = {
  completedTasks: "completed",
  inProgressTasks: "in_progress",
  overdueTasks: "overdue",
};

function getTaskStatus(progress: number, dueAt: string): TaskStatus {
  if (progress === 100) return "completed";
  if (dueAt && new Date(dueAt).getTime() < Date.now()) return "overdue";
  return progress === 0 ? "not_started" : "in_progress";
}

function formatDueLabel(dueAt: string, status: TaskStatus): string {
  if (status === "completed") return "Concluída";
  if (status === "overdue") return "Atrasada";
  if (!dueAt) return "Sem prazo";
  const date = new Date(dueAt);
  return Number.isNaN(date.getTime()) ? "Sem prazo" : date.toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" });
}
