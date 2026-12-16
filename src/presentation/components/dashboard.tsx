"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import Link from "next/link";
import {
  AlertTriangle, CalendarDays, Check, CheckCircle2, ChevronLeft, ChevronRight,
  CircleHelp, Database, FileBarChart2, Info, LockKeyhole, Settings, ShieldCheck, UsersRound,
} from "lucide-react";
import type { DashboardDto, NotificationDto, TaskDto, TaskStatus } from "@/domain/dashboard-dto";
import { GetDashboard } from "@/application/use-cases/get-dashboard";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";
import { AppShell } from "@/presentation/components/app-shell";

const initialCalendarDate = new Date();
const statusLabels: Record<TaskStatus, string> = {
  not_started: "NÃO INICIADA",
  in_progress: "EM ANDAMENTO",
  completed: "CONCLUÍDA",
  overdue: "ATRASADA",
};

function formatNumber(value: number): string {
  return new Intl.NumberFormat("pt-BR").format(value);
}

function formatPercentage(value: number, total: number): string {
  return (total === 0 ? 0 : (value / total) * 100).toFixed(1);
}

function formatNotificationTimestamp(value: string): string {
  const normalized = value.includes("T") ? value : value.replace(" ", "T");
  const timestamp = new Date(`${normalized}${/[zZ]|[+-]\d{2}:?\d{2}$/.test(normalized) ? "" : "Z"}`);
  return Number.isNaN(timestamp.getTime()) ? value : timestamp.toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" });
}

export function Dashboard() {
  const gateway = useMemo(() => createDashboardGateway(), []);
  const [data, setData] = useState<DashboardDto | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [activeFilter, setActiveFilter] = useState<"Todas" | "Em andamento" | "Atrasadas">("Todas");
  const [calendarDate, setCalendarDate] = useState(initialCalendarDate);

  const loadDashboard = useCallback(async () => {
    try {
      const snapshot = await new GetDashboard(gateway).execute();
      setData(snapshot);
      setLoadError(null);
    } catch {
      setLoadError("Não foi possível carregar os dados do painel.");
    }
  }, [gateway]);

  useEffect(() => {
    void loadDashboard();
  }, [loadDashboard]);

  const filteredTasks = useMemo(() => {
    if (!data) return [];
    if (activeFilter === "Em andamento") return data.tasks.filter((task) => task.status === "in_progress");
    if (activeFilter === "Atrasadas") return data.tasks.filter((task) => task.status === "overdue");
    return data.tasks;
  }, [activeFilter, data]);

  if (!data) {
    if (loadError) return <main className="loading-state error-state"><p role="alert">{loadError}</p><button onClick={() => void loadDashboard()} type="button">Tentar novamente</button></main>;
    return <main className="loading-state">Carregando painel…</main>;
  }

  const monthLabel = calendarDate.toLocaleDateString("pt-BR", { month: "long", year: "numeric" });

  return (
    <AppShell activeView="Dashboard" systemHealth={data.systemHealth} notifications={data.notifications} searchableTasks={[...data.tasks, ...data.upcomingTasks]} searchableEvents={data.events}>
      {loadError && <div className="load-error" role="alert">{loadError} <button onClick={() => void loadDashboard()} type="button">Tentar novamente</button></div>}
        <div className="dashboard-content">
          <section className="main-column" aria-label="Resumo do dashboard">
            <div className="kpi-grid">
              <KpiCard title="TAREFAS TOTAIS" value={formatNumber(data.totalTasks)} trend="Resumo local" icon={<UsersRound />} tone="blue" />
              <KpiCard title="CONCLUÍDAS" value={formatNumber(data.completedTasks)} trend={`${formatPercentage(data.completedTasks, data.totalTasks)}% do total`} icon={<Check />} tone="green" />
              <KpiCard title="EM ANDAMENTO" value={formatNumber(data.inProgressTasks)} trend={`${formatPercentage(data.inProgressTasks, data.totalTasks)}% do total`} icon={<CalendarDays />} tone="blue" />
              <KpiCard title="ATRASADAS" value={formatNumber(data.overdueTasks)} trend={`${formatPercentage(data.overdueTasks, data.totalTasks)}% do total`} icon={<AlertTriangle />} tone="red" />
            </div>

            <PerformancePanel data={data} />

            <div className="lower-grid">
              <TasksPanel tasks={filteredTasks} activeFilter={activeFilter} onFilter={setActiveFilter} />
              <CategoryPanel data={data} />
            </div>
          </section>

          <aside className="right-column">
            <CalendarPanel date={calendarDate} monthLabel={monthLabel} onMonthChange={setCalendarDate} tasks={data.upcomingTasks} />
            <NotificationsPanel notifications={data.notifications} onMarkAll={async () => { try { await gateway.markAllNotificationsRead(); await loadDashboard(); } catch { setLoadError("Não foi possível atualizar as notificações."); } }} />
          </aside>
        </div>
    </AppShell>
  );
}

function KpiCard({ title, value, trend, icon, tone }: { title: string; value: string; trend: string; icon: React.ReactNode; tone: string }) {
  return (
    <article className={`kpi-card panel tone-${tone}`}>
      <div className="kpi-icon">{icon}</div>
      <div className="kpi-content"><span>{title}</span><strong>{value}</strong><small>{trend}</small></div>
    </article>
  );
}

function PerformancePanel({ data }: { data: DashboardDto }) {
  const points = data.history.slice(-7);
  const chartX = (index: number) => points.length < 2 ? 38 : 38 + index * (627 / (points.length - 1));
  const dailyTotal = (point: DashboardDto["history"][number]) => point.completed + point.inProgress + point.overdue;
  const chartY = (value: number, point: DashboardDto["history"][number]) => {
    const total = dailyTotal(point);
    return 202 - (total ? value / total : 0) * 180;
  };
  const linePoints = (key: "completed" | "inProgress" | "overdue") => points.map((point, index) => `${chartX(index)},${chartY(point[key], point)}`).join(" ");
  const fillPoints = points.length ? `${chartX(0)},202 ${linePoints("completed")} ${chartX(points.length - 1)},202` : "";
  return (
    <section className="performance-panel panel">
      <div className="panel-heading"><h2>DESEMPENHO DAS TAREFAS</h2>{!data.historicalDataAvailable && <span className="history-note">Sem histórico local</span>}<button className="dots-button" aria-label="Mais opções" type="button">⠿</button></div>
      <div className="performance-content">
        <div className="chart-wrap">
          <div className="chart-legend"><span className="legend-complete">Concluídas</span><span className="legend-progress">Em Andamento</span><span className="legend-late">Atrasadas</span></div>
          <svg className="performance-chart" viewBox="0 0 680 245" role="img" aria-label={data.historicalDataAvailable ? "Distribuição de atualizações reais de tarefas por dia" : "Sem histórico de tarefas disponível"}>
            <defs><linearGradient id="chart-fill" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#00e4d1" stopOpacity=".22" /><stop offset="1" stopColor="#00e4d1" stopOpacity="0" /></linearGradient></defs>
            {[22, 67, 112, 157, 202].map((y) => <line key={y} x1="38" x2="665" y1={y} y2={y} className="chart-grid-line" />)}
            {[38, 142, 246, 350, 454, 558, 665].map((x) => <line key={x} x1={x} x2={x} y1="22" y2="202" className="chart-grid-line vertical" />)}
            {data.historicalDataAvailable && <><polygon points={fillPoints} fill="url(#chart-fill)" /><polyline points={linePoints("completed")} className="chart-line complete-line" /><polyline points={linePoints("inProgress")} className="chart-line progress-line" /><polyline points={linePoints("overdue")} className="chart-line late-line" />{points.map((point, index) => <text key={point.date} x={chartX(index)} y="229" className="chart-axis-label" textAnchor="middle">{point.date.slice(5).replace("-", "/")}</text>)}</>}
            {!data.historicalDataAvailable && <text x="350" y="115" className="chart-axis-label" textAnchor="middle">O histórico será exibido após registrar atividades.</text>}
            {[100, 80, 60, 40, 20].map((value, index) => <text key={value} x="25" y={26 + index * 44} className="chart-axis-label" textAnchor="end">{value}</text>)}
          </svg>
        </div>
        <div className="completion-gauge"><h3>TAXA DE CONCLUSÃO</h3><div className="gauge-ring"><div><strong>{data.completionRate.toFixed(1)}<small>%</small></strong></div></div><p>{data.weeklyComparisonAvailable ? `${data.weeklyChange}% vs semana anterior` : "Sem histórico para comparar"}</p></div>
      </div>
    </section>
  );
}

function CalendarPanel({ date, monthLabel, onMonthChange, tasks }: { date: Date; monthLabel: string; onMonthChange: (date: Date) => void; tasks: TaskDto[] }) {
  const year = date.getFullYear();
  const month = date.getMonth();
  const offset = new Date(year, month, 1).getDay();
  const days = new Date(year, month + 1, 0).getDate();
  const previousDays = new Date(year, month, 0).getDate();
  const cellCount = Math.ceil((offset + days) / 7) * 7;
  const cells = Array.from({ length: cellCount }, (_, index) => {
    const day = index - offset + 1;
    if (day < 1) return { day: previousDays + day, muted: true };
    if (day > days) return { day: day - days, muted: true };
    return { day, muted: false };
  });
  const today = new Date();
  const shiftMonth = (amount: number) => onMonthChange(new Date(year, month + amount, 1));

  return (
    <section className="calendar-panel panel">
      <div className="panel-heading"><h2>CALENDÁRIO</h2><span className="calendar-dots">••••</span></div>
      <div className="calendar-controls"><button onClick={() => shiftMonth(-1)} aria-label="Mês anterior" type="button"><ChevronLeft size={16} /></button><strong>{monthLabel}</strong><button onClick={() => shiftMonth(1)} aria-label="Próximo mês" type="button"><ChevronRight size={16} /></button></div>
      <div className="calendar-grid calendar-weekdays">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span key={day}>{day}</span>)}</div>
      <div className="calendar-grid calendar-days">{cells.map((cell, index) => <span className={`${cell.muted ? "muted" : ""} ${!cell.muted && cell.day === today.getDate() && month === today.getMonth() && year === today.getFullYear() ? "today" : ""}`} key={`${index}-${cell.day}`}>{cell.day}</span>)}</div>
      <div className="upcoming-list"><div className="upcoming-heading"><h3>PRÓXIMAS TAREFAS AGENDADAS</h3><Link href="/tarefas">Ver todas</Link></div>{tasks.length ? tasks.map((task, index) => <div className="upcoming-item" key={task.id}><i className={`category-dot category-${index % 4}`} /><span>{task.title}</span><time>{task.dueLabel}</time><b /></div>) : <p className="empty-state">Nenhuma tarefa agendada.</p>}</div>
    </section>
  );
}

function TasksPanel({ tasks, activeFilter, onFilter }: { tasks: TaskDto[]; activeFilter: string; onFilter: (filter: "Todas" | "Em andamento" | "Atrasadas") => void }) {
  return (
    <section className="tasks-panel panel">
      <div className="panel-heading"><h2>VISÃO GERAL DAS TAREFAS</h2><button className="dots-button" aria-label="Mais opções" type="button">⠿</button></div>
      <div className="task-tabs">{(["Todas", "Em andamento", "Atrasadas"] as const).map((filter) => <button className={activeFilter === filter ? "selected" : ""} key={filter} onClick={() => onFilter(filter)} type="button">{filter.toUpperCase()}</button>)}</div>
      <div className="task-list">{tasks.length ? tasks.map((task) => <TaskRow task={task} key={task.id} />) : <p className="empty-state">Nenhuma tarefa neste filtro.</p>}</div>
      <Link className="panel-footer-link" href="/tarefas">VER TODAS AS TAREFAS <ChevronRight size={14} /></Link>
    </section>
  );
}

function TaskRow({ task }: { task: TaskDto }) {
  const Icon = task.status === "overdue" ? LockKeyhole : task.status === "completed" ? CheckCircle2 : task.category === "Relatórios" ? FileBarChart2 : task.category === "Manutenção" ? Settings : task.category === "Infraestrutura" ? Database : ShieldCheck;
  return (
    <article className={`task-row task-${task.status}`}>
      <span className="task-icon"><Icon size={17} /></span>
      <div className="task-title"><strong>{task.title}</strong><small>{task.category}</small></div>
      <div className="task-progress"><div><span style={{ width: `${task.progress}%` }} /></div><small>{task.progress}%</small></div>
      <div className="task-status"><strong>{statusLabels[task.status]}</strong><small>{task.dueLabel}</small></div>
    </article>
  );
}

function CategoryPanel({ data }: { data: DashboardDto }) {
  const total = data.categories.reduce((sum, category) => sum + category.count, 0);
  let running = 0;
  const gradient = total === 0 ? "#102638 0% 100%" : data.categories.map((category) => {
    const start = running;
    running += (category.count / total) * 100;
    return `${category.color} ${start}% ${running}%`;
  }).join(", ");
  return (
    <section className="category-panel panel">
      <div className="panel-heading"><h2>DISTRIBUIÇÃO POR CATEGORIA</h2><button className="dots-button" aria-label="Mais opções" type="button">⠿</button></div>
      <div className="donut-chart" style={{ background: `conic-gradient(${gradient})` }}><div><strong>{formatNumber(data.totalTasks)}</strong><span>TOTAL</span></div></div>
      <ul className="category-legend">{data.categories.map((category) => <li key={category.name}><i style={{ backgroundColor: category.color }} /><span>{category.name}</span><strong>{category.count} <small>({formatPercentage(category.count, total)}%)</small></strong></li>)}</ul>
    </section>
  );
}

function NotificationsPanel({ notifications, onMarkAll }: { notifications: NotificationDto[]; onMarkAll: () => Promise<void> }) {
  const icons = { success: CheckCircle2, info: Info, warning: AlertTriangle, error: CircleHelp };
  return (
    <section className="notifications-panel panel">
      <div className="panel-heading"><h2>NOTIFICAÇÕES</h2><button className="mark-read" onClick={() => void onMarkAll()} type="button">Marcar todas como lidas</button></div>
      <div className="notification-list">{notifications.length === 0 && <p className="empty-state">Nenhuma notificação.</p>}{notifications.map((notification) => {
        const Icon = icons[notification.severity];
        return <article className={`notification-item severity-${notification.severity} ${notification.isRead ? "read" : ""}`} key={notification.id}><span className="notification-icon"><Icon size={18} /></span><div><strong>{notification.title}</strong><small>{notification.message}</small>{notification.createdAt && <time>{formatNotificationTimestamp(notification.createdAt)}</time>}</div><i /></article>;
      })}</div>
      <Link className="panel-footer-link" href="/notificacoes">VER TODAS AS NOTIFICAÇÕES <ChevronRight size={14} /></Link>
    </section>
  );
}
