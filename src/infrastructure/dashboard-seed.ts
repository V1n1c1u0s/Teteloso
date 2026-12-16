import type { DashboardDto, TaskDto } from "@/domain/dashboard-dto";

const pad = (value: number) => String(value).padStart(2, "0");
const localDateTime = (value: Date) => `${value.getFullYear()}-${pad(value.getMonth() + 1)}-${pad(value.getDate())}T${pad(value.getHours())}:${pad(value.getMinutes())}:00`;
const shortDate = (value: Date) => value.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit", year: "numeric" });
const dateAfter = (base: Date, days: number, hour: number, minute = 0) => {
  const date = new Date(base);
  date.setDate(date.getDate() + days);
  date.setHours(hour, minute, 0, 0);
  return date;
};
const weekStart = (date: Date) => {
  const start = new Date(date);
  start.setDate(date.getDate() - ((date.getDay() + 6) % 7));
  start.setHours(0, 0, 0, 0);
  return start;
};

function createDashboardSeed(now = new Date()): DashboardDto {
  const todayDeadline = now.getHours() >= 21
    ? dateAfter(now, 1, 17)
    : dateAfter(now, 0, Math.max(now.getHours() + 2, 17));
  const yesterday = dateAfter(now, -1, 12);
  const tomorrow = dateAfter(now, 1, 18);
  const inTwoDays = dateAfter(now, 2, 10);
  const inThreeDays = dateAfter(now, 3, 16);
  const inSixDays = dateAfter(now, 6, 16);
  const tasks: TaskDto[] = [
    { id: "fixture-task-1", title: "Implementar autenticação no sistema", category: "Trabalho", description: "Adicionar autenticação e revisar o fluxo de acesso.", progress: 0, status: "not_started", dueLabel: `Hoje ${todayDeadline.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}`, dueAt: localDateTime(todayDeadline), priority: "high", tags: ["Segurança", "Sprint"] },
    { id: "fixture-task-2", title: "Estudar algoritmos de busca", category: "Estudo", description: "Revisar busca binária e árvores.", progress: 100, status: "completed", dueLabel: "Concluída hoje", dueAt: localDateTime(yesterday), priority: "medium", tags: ["Faculdade"] },
    { id: "fixture-task-3", title: "Finalizar relatório do projeto", category: "Trabalho", description: "Incluir gráficos e análises.", progress: 0, status: "not_started", dueLabel: shortDate(tomorrow), dueAt: localDateTime(tomorrow), priority: "medium", tags: ["Sprint"] },
    { id: "fixture-task-4", title: "Configurar backup automático", category: "Trabalho", description: "Validar retenção e recuperação dos arquivos.", progress: 0, status: "not_started", dueLabel: shortDate(inTwoDays), dueAt: localDateTime(inTwoDays), priority: "low", tags: ["Infraestrutura"] },
    { id: "fixture-task-5", title: "Ler sobre containers", category: "Estudo", description: "Estudar Docker e OCI.", progress: 100, status: "completed", dueLabel: "Concluída", dueAt: localDateTime(inThreeDays), priority: "low", tags: ["Leitura"] },
    { id: "fixture-task-6", title: "Planejar TCC", category: "Pessoal", description: "Definir tema, escopo e objetivos.", progress: 0, status: "not_started", dueLabel: shortDate(inSixDays), dueAt: localDateTime(inSixDays), priority: "high", tags: ["Faculdade", "Projeto"] },
  ];
  const monday = weekStart(now);
  const at = (day: number, hour: number) => localDateTime(dateAfter(monday, day, hour));
  const history = Array.from({ length: 7 }, (_, index) => {
    const date = new Date(now);
    date.setDate(now.getDate() - (6 - index));
    const count = index + 1;
    return { date: `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`, completed: Math.max(0, count - 2), inProgress: Math.max(0, 4 - index), overdue: Math.max(0, 2 - Math.floor(index / 3)) };
  });
  const notifications: DashboardDto["notifications"] = [
    { id: "fixture-notice-1", title: "Prazo da tarefa: Finalizar relatório do projeto", message: "A tarefa vence amanhã às 18:00.", category: "Tarefas", severity: "error", isRead: false, createdAt: new Date(now.getTime() - 12 * 60_000).toISOString() },
    { id: "fixture-notice-2", title: "Evento confirmado: Reunião do Projeto", message: "Hoje às 14:00 – 15:00.", category: "Agenda", severity: "info", isRead: false, createdAt: new Date(now.getTime() - 42 * 60_000).toISOString() },
    { id: "fixture-notice-3", title: "Tarefa concluída: Estudar algoritmos de busca", message: "Parabéns! A tarefa foi concluída.", category: "Tarefas", severity: "success", isRead: true, createdAt: new Date(now.getTime() - 3 * 60 * 60_000).toISOString() },
    { id: "fixture-notice-4", title: "Backup do sistema realizado com sucesso", message: "Dados salvos hoje às 02:15.", category: "Sistema", severity: "info", isRead: true, createdAt: new Date(now.getTime() - 12 * 60 * 60_000).toISOString() },
    { id: "fixture-notice-5", title: "Bem-vindo ao Teteloso!", message: "Organize sua rotina com mais eficiência.", category: "Sistema", severity: "info", isRead: true, createdAt: new Date(now.getTime() - 30 * 60 * 60_000).toISOString() },
  ];
  const events: DashboardDto["events"] = [
    { id: "fixture-event-1", title: "Reunião do Projeto", category: "Trabalho", description: "Alinhamento semanal do time.", startsAt: at(0, 9), endsAt: at(0, 10), reminderMinutes: 30 },
    { id: "fixture-event-2", title: "Estudar Estruturas de Dados", category: "Estudo", description: "Revisão de estruturas de dados.", startsAt: at(2, 10), endsAt: at(2, 12), reminderMinutes: 15 },
    { id: "fixture-event-3", title: "Academia", category: "Saúde", description: "Treino de musculação na academia da cidade.", startsAt: at(5, 14), endsAt: at(5, 15), reminderMinutes: 30 },
    { id: "fixture-event-4", title: "Academia", category: "Saúde", description: "Treino de musculação.", startsAt: at(5, 17), endsAt: at(5, 18), reminderMinutes: 30 },
  ];
  const completedTasks = tasks.filter(({ status }) => status === "completed").length;
  return {
    totalTasks: tasks.length,
    completedTasks,
    inProgressTasks: tasks.filter(({ status }) => status === "in_progress").length,
    overdueTasks: tasks.filter(({ status }) => status === "overdue").length,
    completionRate: completedTasks / tasks.length * 100,
    weeklyChange: 0,
    weeklyComparisonAvailable: false,
    historicalDataAvailable: true,
    history,
    systemHealth: { databaseStatus: "available", lastBackup: "Hoje 02:15", appVersion: "0.1.0" },
    tasks,
    categories: [
      { name: "Trabalho", count: 3, color: "#078ef4" },
      { name: "Estudo", count: 2, color: "#00d3b7" },
      { name: "Pessoal", count: 1, color: "#8c64ff" },
    ],
    events,
    notifications,
    upcomingTasks: tasks.filter((task) => task.status !== "completed" && task.dueAt >= localDateTime(now)),
  };
}

export const dashboardSeed = createDashboardSeed();
