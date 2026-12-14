import type { DashboardDto } from "@/domain/dashboard-dto";

export const dashboardSeed: DashboardDto = {
  totalTasks: 128,
  completedTasks: 85,
  inProgressTasks: 28,
  overdueTasks: 15,
  completionRate: 66.4,
  weeklyChange: 8.7,
  historicalDataAvailable: false,
  systemHealth: {
    databaseStatus: "available",
    lastBackup: "Hoje 02:15",
    appVersion: "0.1.0",
  },
  tasks: [
    { id: "task-1", title: "Análise de Logs do Sistema", category: "Segurança", progress: 75, status: "in_progress", dueLabel: "2h restantes", dueAt: "2026-11-30T14:00:00" },
    { id: "task-2", title: "Relatório de Desempenho Semanal", category: "Relatórios", progress: 90, status: "in_progress", dueLabel: "1h restante", dueAt: "2026-11-30T15:00:00" },
    { id: "task-3", title: "Atualização do Banco de Dados", category: "Infraestrutura", progress: 100, status: "completed", dueLabel: "Concluída hoje 10:15", dueAt: "2026-11-30T10:15:00" },
    { id: "task-4", title: "Limpeza de Arquivos Temporários", category: "Manutenção", progress: 30, status: "in_progress", dueLabel: "4h restantes", dueAt: "2026-11-30T17:00:00" },
    { id: "task-5", title: "Auditoria de Segurança", category: "Segurança", progress: 0, status: "overdue", dueLabel: "Atraso: 2h", dueAt: "2026-11-29T12:00:00" },
  ],
  categories: [
    { name: "Segurança", count: 32, color: "#1488ef" },
    { name: "Relatórios", count: 28, color: "#0878d2" },
    { name: "Infraestrutura", count: 24, color: "#05cbd1" },
    { name: "Manutenção", count: 20, color: "#9adf65" },
    { name: "Outros", count: 24, color: "#f6bd4c" },
  ],
  notifications: [
    { id: "notice-1", title: "Backup do sistema concluído com sucesso", message: "Hoje 02:15", severity: "success", isRead: false },
    { id: "notice-2", title: "Nova tarefa agendada: Relatório Mensal", message: "Hoje 10:30", severity: "info", isRead: false },
    { id: "notice-3", title: "Uso de CPU acima de 80%", message: "Hoje 10:28", severity: "warning", isRead: false },
    { id: "notice-4", title: "Falha na sincronização dos dados", message: "Hoje 10:25", severity: "error", isRead: false },
    { id: "notice-5", title: "Atualização do sistema disponível", message: "Ontem 22:15", severity: "info", isRead: true },
  ],
  upcomingTasks: [
    { id: "upcoming-1", title: "Relatório de Desempenho", category: "Relatórios", progress: 0, status: "not_started", dueLabel: "Hoje 15:00", dueAt: "2026-11-30T15:00:00" },
    { id: "upcoming-2", title: "Backup do Sistema", category: "Infraestrutura", progress: 0, status: "not_started", dueLabel: "Hoje 20:00", dueAt: "2026-11-30T20:00:00" },
    { id: "upcoming-3", title: "Sincronização de Dados", category: "Manutenção", progress: 0, status: "not_started", dueLabel: "Amanhã 09:00", dueAt: "2026-12-01T09:00:00" },
    { id: "upcoming-4", title: "Manutenção Preventiva", category: "Manutenção", progress: 0, status: "not_started", dueLabel: "02/12/2026 14:00", dueAt: "2026-12-02T14:00:00" },
  ],
};
