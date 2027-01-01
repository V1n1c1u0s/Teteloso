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
  TaskStatus,
  UpdateTaskInput,
} from "@/domain/dashboard-dto";
import {
  BACKUP_PASSPHRASE_ERROR_MESSAGE,
  isValidBackupPassphrase,
} from "@/domain/backup-passphrase";
import { formatCompactTaskDue, formatLocalIsoDateTime, parseAppDateTime } from "@/domain/date-time";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import { dashboardSeed } from "@/infrastructure/dashboard-seed";

export class InMemoryDashboardGateway implements DashboardGateway {
  private snapshot: DashboardDto = structuredClone(dashboardSeed);
  private remindersEnabled = true;
  private minimizeToTray = true;
  private deliveredReminders = new Set<string>();
  private backups: BackupRecordDto[] = [];
  private lastBackupAtMs: number | null = null;
  private lastTestNotificationAtMs: number | null = null;

  async getDashboard(): Promise<DashboardDto> {
    return structuredClone(this.snapshot);
  }

  async listTasks(query?: TaskListQuery): Promise<TaskPageDto> {
    const search = query?.search?.trim().toLocaleLowerCase("pt-BR") ?? "";
    const category = query?.category?.trim().toLocaleLowerCase("pt-BR") ?? "";
    let filtered = this.snapshot.tasks.filter((task) => {
      if (query?.status && task.status !== query.status) return false;
      if (category && task.category.toLocaleLowerCase("pt-BR") !== category) return false;
      if (search) {
        const hay = `${task.title} ${task.category} ${task.description ?? ""}`.toLocaleLowerCase("pt-BR");
        if (!hay.includes(search)) return false;
      }
      return true;
    });
    const total = filtered.length;
    const offset = query?.offset ?? 0;
    filtered = filtered.slice(offset, query?.limit !== undefined ? offset + query.limit : undefined);
    return { items: structuredClone(filtered), total };
  }

  async listCalendarEvents(query?: CalendarRangeQuery): Promise<CalendarEventDto[]> {
    const from = query?.from ? parseAppDateTime(query.from)?.getTime() : undefined;
    const to = query?.to ? parseAppDateTime(query.to)?.getTime() : undefined;
    const filtered = this.snapshot.events.filter((event) => {
      const start = parseAppDateTime(event.startsAt)?.getTime();
      const end = parseAppDateTime(event.endsAt)?.getTime();
      if (from !== undefined && end !== undefined && end < from) return false;
      if (to !== undefined && start !== undefined && start > to) return false;
      return true;
    });
    return structuredClone(filtered);
  }

  async listNotifications(query?: NotificationListQuery): Promise<NotificationPageDto> {
    const unreadCount = this.snapshot.notifications.filter((item) => !item.isRead).length;
    const category = query?.category?.trim().toLocaleLowerCase("pt-BR") ?? "";
    let filtered = this.snapshot.notifications.filter((item) => {
      if (query?.unreadOnly && item.isRead) return false;
      if (category && item.category.toLocaleLowerCase("pt-BR") !== category) return false;
      return true;
    });
    const total = filtered.length;
    const offset = query?.offset ?? 0;
    filtered = filtered.slice(offset, query?.limit !== undefined ? offset + query.limit : undefined);
    return { items: structuredClone(filtered), total, unreadCount };
  }

  async getReportsSummary(days = 30): Promise<ReportsSummaryDto> {
    return {
      totalTasks: this.snapshot.totalTasks,
      completedTasks: this.snapshot.completedTasks,
      inProgressTasks: this.snapshot.inProgressTasks,
      overdueTasks: this.snapshot.overdueTasks,
      completionRate: this.snapshot.completionRate,
      categories: structuredClone(this.snapshot.categories),
      history: structuredClone(this.snapshot.history.slice(-Math.max(1, days))),
      recentNotifications: structuredClone(this.snapshot.notifications.slice(0, 15)),
    };
  }

  async markAllNotificationsRead(): Promise<void> {
    this.snapshot = {
      ...this.snapshot,
      notifications: this.snapshot.notifications.map((notification) => ({ ...notification, isRead: true })),
    };
  }

  async markNotificationRead(notificationId: string): Promise<void> {
    if (!this.snapshot.notifications.some(({ id }) => id === notificationId)) throw new Error("Notificação não encontrada.");
    this.snapshot = { ...this.snapshot, notifications: this.snapshot.notifications.map((item) => item.id === notificationId ? { ...item, isRead: true } : item) };
  }

  async deleteNotification(notificationId: string): Promise<void> {
    if (!this.snapshot.notifications.some(({ id }) => id === notificationId)) throw new Error("Notificação não encontrada.");
    this.snapshot = { ...this.snapshot, notifications: this.snapshot.notifications.filter(({ id }) => id !== notificationId) };
  }

  async createTask(input: CreateTaskInput): Promise<TaskDto> {
    const title = input.title.trim();
    const categoryName = input.category.trim();
    const description = input.description?.trim() || null;
    if (!title || title.length > 120) throw new Error("O título é obrigatório e deve ter até 120 caracteres.");
    if (!categoryName || categoryName.length > 60) throw new Error("A categoria é obrigatória e deve ter até 60 caracteres.");
    if (description && description.length > 1000) throw new Error("A descrição deve ter até 1000 caracteres.");
    const tags = [...new Set((input.tags ?? []).map((tag) => tag.trim()).filter(Boolean))];
    if (tags.length > 10 || tags.some((tag) => tag.length > 40) || tags.length !== (input.tags ?? []).length) throw new Error("Informe até 10 tags únicas, com até 40 caracteres cada.");
    const rawDueAt = input.dueAt?.trim() || "";
    const parsedDueAt = rawDueAt ? parseAppDateTime(rawDueAt) : null;
    if (rawDueAt && !parsedDueAt) throw new Error("A data informada é inválida.");
    const dueAt = parsedDueAt ? formatLocalIsoDateTime(parsedDueAt) : "";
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
      priority: input.priority ?? "medium",
      tags,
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
        title: `Nova tarefa • ${task.category}`,
        message: `“${task.title}” • Prioridade ${priorityLabel(task.priority)} • Prazo: ${task.dueLabel}.`,
        category: "Tarefas",
        severity: "info",
        isRead: false,
        createdAt: timestamp,
      }, ...this.snapshot.notifications],
    };
    this.snapshot = recordHistory(this.snapshot, task.status);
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
    const completionNotice = existing.status !== "completed" && status === "completed"
      ? [{
        id: globalThis.crypto?.randomUUID?.() ?? `notice-${Date.now()}-${Math.random()}`,
        title: `Tarefa concluída • ${existing.category}`,
        message: `“${existing.title}” finalizada (100%) • Prioridade ${priorityLabel(existing.priority)}.`,
        category: "Tarefas",
        severity: "success" as const,
        isRead: false,
        createdAt: formatLocalIsoDateTime(new Date()),
      }]
      : [];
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
      history: appendStatusHistory(this.snapshot.history, status),
      notifications: [...completionNotice, ...this.snapshot.notifications],
    };
    return structuredClone(updated);
  }

  async updateTask(taskId: string, input: UpdateTaskInput): Promise<TaskDto> {
    const existing = this.snapshot.tasks.find(({ id }) => id === taskId);
    if (!existing) throw new Error("Tarefa não encontrada.");
    const title = input.title.trim();
    const category = input.category.trim();
    const description = input.description?.trim() || null;
    const rawDueAt = input.dueAt?.trim() || "";
    const parsedDueAt = rawDueAt ? parseAppDateTime(rawDueAt) : null;
    const tags = [...new Set((input.tags ?? []).map((tag) => tag.trim()).filter(Boolean))];
    if (!title || title.length > 120 || !category || category.length > 60 || (description?.length ?? 0) > 1000) throw new Error("Verifique o título, a categoria e a descrição.");
    if (tags.length > 10 || tags.some((tag) => tag.length > 40) || tags.length !== (input.tags ?? []).length) throw new Error("Informe até 10 tags únicas, com até 40 caracteres cada.");
    if (rawDueAt && !parsedDueAt) throw new Error("A data informada é inválida.");
    const dueAt = parsedDueAt ? formatLocalIsoDateTime(parsedDueAt) : "";
    const status = getTaskStatus(existing.progress, dueAt);
    const updated = { ...existing, title, category, description, dueAt, priority: input.priority ?? "medium", tags, status, dueLabel: formatDueLabel(dueAt, status) };
    this.snapshot = recordHistory(recalculate(this.snapshot, this.snapshot.tasks.map((task) => task.id === taskId ? updated : task)), updated.status);
    return structuredClone(updated);
  }

  async deleteTask(taskId: string): Promise<void> {
    if (!this.snapshot.tasks.some(({ id }) => id === taskId)) throw new Error("Tarefa não encontrada.");
    this.snapshot = recalculate(this.snapshot, this.snapshot.tasks.filter((task) => task.id !== taskId));
  }

  async createCalendarEvent(input: CalendarEventInput): Promise<CalendarEventDto> {
    const event = normalizeEvent(input, `event-${globalThis.crypto?.randomUUID?.() ?? Date.now()}`);
    const parsedStart = parseAppDateTime(event.startsAt);
    const parsedEnd = parseAppDateTime(event.endsAt);
    const schedule = parsedStart && parsedEnd
      ? `${parsedStart.toLocaleDateString("pt-BR")} às ${parsedStart.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })} – ${parsedEnd.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}.`
      : `${event.startsAt} – ${event.endsAt}.`;
    this.snapshot.events = [...this.snapshot.events, event].sort((a, b) => a.startsAt.localeCompare(b.startsAt));
    this.snapshot.notifications = [{
      id: globalThis.crypto?.randomUUID?.() ?? `notice-${Date.now()}-${Math.random()}`,
      title: `Evento agendado • ${event.category}`,
      message: `“${event.title}” em ${schedule}`,
      category: "Agenda",
      severity: "info",
      isRead: false,
      createdAt: formatLocalIsoDateTime(new Date()),
    }, ...this.snapshot.notifications];
    return structuredClone(event);
  }

  async updateCalendarEvent(eventId: string, input: CalendarEventInput): Promise<CalendarEventDto> {
    if (!this.snapshot.events.some(({ id }) => id === eventId)) throw new Error("Evento não encontrado.");
    const updated = normalizeEvent(input, eventId);
    this.snapshot.events = this.snapshot.events.map((event) => event.id === eventId ? updated : event).sort((a, b) => a.startsAt.localeCompare(b.startsAt));
    return structuredClone(updated);
  }

  async deleteCalendarEvent(eventId: string): Promise<void> {
    this.snapshot.events = this.snapshot.events.filter(({ id }) => id !== eventId);
  }

  async getRemindersEnabled(): Promise<boolean> {
    return this.remindersEnabled;
  }

  async setRemindersEnabled(enabled: boolean): Promise<void> {
    this.remindersEnabled = enabled;
  }

  async getMinimizeToTray(): Promise<boolean> {
    return this.minimizeToTray;
  }

  async setMinimizeToTray(enabled: boolean): Promise<void> {
    this.minimizeToTray = enabled;
  }

  async sendTestNotification(): Promise<void> {
    const nowMs = Date.now();
    if (this.lastTestNotificationAtMs !== null && nowMs - this.lastTestNotificationAtMs < 5_000) {
      throw new Error("Aguarde alguns segundos antes de enviar outra notificação de teste.");
    }
    this.lastTestNotificationAtMs = nowMs;
    this.snapshot = {
      ...this.snapshot,
      notifications: [{
        id: globalThis.crypto?.randomUUID?.() ?? `notice-${Date.now()}-${Math.random()}`,
        title: "Teteloso • Notificações ativas",
        message: "Os alertas nativos do sistema estão prontos para avisar sobre prazos de tarefas, atrasos e lembretes da agenda.",
        category: "Sistema",
        severity: "info",
        isRead: false,
        createdAt: formatLocalIsoDateTime(new Date()),
      }, ...this.snapshot.notifications],
    };
  }

  async syncDueNotifications(): Promise<number> {
    const now = Date.now();
    let count = 0;
    const added: DashboardDto["notifications"] = [];
    for (const event of this.snapshot.events) {
      if (event.reminderMinutes === null) continue;
      const starts = parseAppDateTime(event.startsAt);
      const ends = parseAppDateTime(event.endsAt);
      if (!starts || !ends) continue;
      const triggerAt = starts.getTime() - event.reminderMinutes * 60_000;
      const key = `event-reminder:${event.id}:${event.startsAt}:${event.reminderMinutes}`;
      if (triggerAt <= now && now <= ends.getTime() && !this.deliveredReminders.has(key)) {
        this.deliveredReminders.add(key);
        count += 1;
        added.push({
          id: globalThis.crypto?.randomUUID?.() ?? `notice-${Date.now()}-${Math.random()}`,
          title: `Lembrete: ${event.title}`,
          message: `Começa às ${starts.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}.`,
          category: "Agenda",
          severity: "warning",
          isRead: false,
          createdAt: formatLocalIsoDateTime(new Date()),
        });
      }
    }
    if (added.length) {
      this.snapshot = { ...this.snapshot, notifications: [...added, ...this.snapshot.notifications] };
    }
    return count;
  }

  async createEncryptedBackup(passphrase: string): Promise<BackupRecordDto> {
    if (!isValidBackupPassphrase(passphrase)) {
      throw new Error(BACKUP_PASSPHRASE_ERROR_MESSAGE);
    }
    const nowMs = Date.now();
    if (this.lastBackupAtMs !== null) {
      const elapsedSeconds = Math.floor((nowMs - this.lastBackupAtMs) / 1000);
      if (elapsedSeconds < 60) {
        throw new Error(
          `Aguarde ${60 - elapsedSeconds}s antes de criar outro backup criptografado.`,
        );
      }
    }
    this.lastBackupAtMs = nowMs;
    const now = new Date(nowMs);
    const stamp = formatLocalIsoDateTime(now).replace(/\D/g, "").slice(0, 14);
    const id = globalThis.crypto?.randomUUID?.() ?? `backup-${nowMs}`;
    const timeLabel = `Hoje ${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
    const record: BackupRecordDto = {
      id,
      completedAt: timeLabel,
      status: "completed",
      fileName: `teteloso-backup-${stamp}-${id.slice(0, 8)}.sqlite3`,
    };
    this.backups = [record, ...this.backups].slice(0, 10);
    this.snapshot = {
      ...this.snapshot,
      systemHealth: {
        ...this.snapshot.systemHealth,
        lastBackup: timeLabel,
      },
    };
    return structuredClone(record);
  }

  async listBackups(): Promise<BackupRecordDto[]> {
    return structuredClone(this.backups);
  }
}

function recalculate(snapshot: DashboardDto, tasks: TaskDto[]): DashboardDto {
  const existingColors = new Map(snapshot.categories.map(({ name, color }) => [name, color]));
  const categoryCounts = new Map<string, number>();
  for (const task of tasks) {
    categoryCounts.set(task.category, (categoryCounts.get(task.category) ?? 0) + 1);
  }
  const categories = [...categoryCounts].sort(([left], [right]) => left.localeCompare(right, "pt-BR")).map(([name, count], index) => ({
    name,
    count,
    color: existingColors.get(name) ?? ["#078ef4", "#00d3b7", "#8c64ff", "#f6bd49"][index % 4],
  }));
  const completedTasks = tasks.filter(({ status }) => status === "completed").length;
  const totalTasks = tasks.length;
  return {
    ...snapshot,
    tasks,
    categories,
    totalTasks,
    completedTasks,
    inProgressTasks: tasks.filter(({ status }) => status === "in_progress").length,
    overdueTasks: tasks.filter(({ status }) => status === "overdue").length,
    completionRate: totalTasks ? completedTasks / totalTasks * 100 : 0,
    upcomingTasks: tasks
      .filter(({ status, dueAt }) => {
        const parsed = parseAppDateTime(dueAt);
        return status !== "completed" && status !== "overdue" && parsed !== null && parsed.getTime() >= Date.now();
      })
      .sort((left, right) => left.dueAt.localeCompare(right.dueAt)),
  };
}

function recordHistory(snapshot: DashboardDto, status: TaskStatus): DashboardDto {
  return { ...snapshot, history: appendStatusHistory(snapshot.history, status), historicalDataAvailable: true };
}

function appendStatusHistory(history: DashboardDto["history"], status: TaskStatus): DashboardDto["history"] {
  const now = new Date();
  const date = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
  const points = [...history];
  const point = points.find((item) => item.date === date) ?? { date, completed: 0, inProgress: 0, overdue: 0 };
  if (!points.some((item) => item.date === date)) points.push(point);
  if (status === "completed") point.completed += 1;
  else if (status === "in_progress") point.inProgress += 1;
  else if (status === "overdue") point.overdue += 1;
  return points.sort((left, right) => left.date.localeCompare(right.date)).slice(-30);
}

const statusForMetric: Record<"completedTasks" | "inProgressTasks" | "overdueTasks", TaskStatus> = {
  completedTasks: "completed",
  inProgressTasks: "in_progress",
  overdueTasks: "overdue",
};

function priorityLabel(priority: TaskDto["priority"]): string {
  return priority === "high" ? "Alta" : priority === "low" ? "Baixa" : "Média";
}

function getTaskStatus(progress: number, dueAt: string): TaskStatus {
  if (progress === 100) return "completed";
  const parsed = parseAppDateTime(dueAt);
  if (parsed && parsed.getTime() < Date.now()) return "overdue";
  return progress === 0 ? "not_started" : "in_progress";
}

function formatDueLabel(dueAt: string, status: TaskStatus): string {
  if (status === "completed") return "Concluída";
  if (status === "overdue") return "Atrasada";
  if (!dueAt) return "Sem prazo";
  return formatCompactTaskDue(dueAt, "Sem prazo");
}

function normalizeEvent(input: CalendarEventInput, id: string): CalendarEventDto {
  const title = input.title.trim();
  const category = input.category.trim();
  const parsedStart = parseAppDateTime(input.startsAt);
  const parsedEnd = parseAppDateTime(input.endsAt);
  const reminderMinutes = input.reminderMinutes ?? null;
  if (!title || title.length > 120 || !category || category.length > 60) throw new Error("Informe um título e uma categoria válidos.");
  if (!parsedStart || !parsedEnd || parsedEnd.getTime() <= parsedStart.getTime()) throw new Error("Informe um intervalo de horário válido.");
  if (reminderMinutes !== null && (!Number.isInteger(reminderMinutes) || reminderMinutes < 0 || reminderMinutes > 10080)) throw new Error("O lembrete deve estar entre 0 e 10080 minutos.");
  return {
    id,
    title,
    category,
    description: input.description?.trim() || null,
    startsAt: formatLocalIsoDateTime(parsedStart),
    endsAt: formatLocalIsoDateTime(parsedEnd),
    reminderMinutes,
  };
}
