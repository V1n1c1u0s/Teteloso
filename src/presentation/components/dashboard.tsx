"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import Link from "next/link";
import {
  AlertTriangle, ArrowRight, BookOpen, Briefcase, CalendarDays, Check, CheckCircle2,
  ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight, Database, FileBarChart2,
  Info, LockKeyhole, Settings, ShieldCheck, User, UsersRound, XCircle,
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

function formatDayMonth(isoDate: string): string {
  const parts = isoDate.split("-");
  return parts.length >= 3 ? `${parts[2].slice(0, 2)}/${parts[1]}` : isoDate;
}

function formatMonthYear(date: Date): string {
  const month = date.toLocaleDateString("pt-BR", { month: "long" });
  return `${month.charAt(0).toLocaleUpperCase("pt-BR")}${month.slice(1)} ${date.getFullYear()}`;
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

  const monthLabel = formatMonthYear(calendarDate);
  const recentHistory = data.history.slice(-7);
  const totalSeries = recentHistory.map((point) => point.completed + point.inProgress + point.overdue);
  const completedSeries = recentHistory.map((point) => point.completed);
  const inProgressSeries = recentHistory.map((point) => point.inProgress);
  const overdueSeries = recentHistory.map((point) => point.overdue);

  return (
    <AppShell activeView="Dashboard" systemHealth={data.systemHealth} notifications={data.notifications} searchableTasks={[...data.tasks, ...data.upcomingTasks]} searchableEvents={data.events}>
      {loadError && <div className="load-error" role="alert">{loadError} <button onClick={() => void loadDashboard()} type="button">Tentar novamente</button></div>}
        <div className="dashboard-content">
          <section className="main-column" aria-label="Resumo do dashboard">
            <div className="kpi-grid">
              <KpiCard title="TAREFAS TOTAIS" value={formatNumber(data.totalTasks)} trend="Resumo local" icon={<UsersRound />} tone="blue" sparkline={totalSeries} />
              <KpiCard title="CONCLUÍDAS" value={formatNumber(data.completedTasks)} trend={`${formatPercentage(data.completedTasks, data.totalTasks)}% do total`} icon={<Check />} tone="green" sparkline={completedSeries} />
              <KpiCard title="EM ANDAMENTO" value={formatNumber(data.inProgressTasks)} trend={`${formatPercentage(data.inProgressTasks, data.totalTasks)}% do total`} icon={<CalendarDays />} tone="blue" sparkline={inProgressSeries} />
              <KpiCard title="ATRASADAS" value={formatNumber(data.overdueTasks)} trend={`${formatPercentage(data.overdueTasks, data.totalTasks)}% do total`} icon={<AlertTriangle />} tone="red" sparkline={overdueSeries} />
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

function KpiCard({ title, value, trend, icon, tone, sparkline }: { title: string; value: string; trend: string; icon: React.ReactNode; tone: string; sparkline: number[] }) {
  const series = sparkline.length >= 2 ? sparkline : [0, 0, 0, 0];
  const max = Math.max(1, ...series);
  const coords = series.map((point, index) => {
    const x = (index / (series.length - 1)) * 200;
    const y = 30 - (point / max) * 24;
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  });
  const line = coords.join(" ");
  const area = `0,34 ${line} 200,34`;
  const gradId = `kpi-grad-${tone}-${title.replace(/\s+/g, "-")}`;
  return (
    <article className={`kpi-card panel tone-${tone}`}>
      <div className="kpi-icon">{icon}</div>
      <div className="kpi-content"><span>{title}</span><strong>{value}</strong><small>{trend}</small></div>
      <svg className="kpi-sparkline" viewBox="0 0 200 34" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id={gradId} x1="0" x2="0" y1="0" y2="1">
            <stop offset="0%" stopColor="currentColor" stopOpacity="0.28" />
            <stop offset="100%" stopColor="currentColor" stopOpacity="0" />
          </linearGradient>
        </defs>
        <polygon points={area} fill={`url(#${gradId})`} />
        <polyline points={line} />
      </svg>
    </article>
  );
}

function PerformancePanel({ data }: { data: DashboardDto }) {
  const [range, setRange] = useState<"7" | "14" | "30">("7");
  const points = data.history.slice(-Number(range));
  const chartX = (index: number) => points.length < 2 ? 42 : 42 + index * (620 / (points.length - 1));
  const dailyTotal = (point: DashboardDto["history"][number]) => point.completed + point.inProgress + point.overdue;
  const chartY = (value: number, point: DashboardDto["history"][number]) => {
    const total = dailyTotal(point);
    return 198 - (total ? value / total : 0) * 176;
  };
  const linePoints = (key: "completed" | "inProgress" | "overdue") => points.map((point, index) => `${chartX(index)},${chartY(point[key], point)}`).join(" ");
  const areaPoints = (key: "completed" | "inProgress" | "overdue") => points.length ? `${chartX(0)},198 ${linePoints(key)} ${chartX(points.length - 1)},198` : "";
  const completionSweep = Math.max(0, Math.min(280, (data.completionRate / 100) * 280));
  const greenSweep = Math.min(completionSweep, 165);
  const gaugeBackground = `conic-gradient(from 220deg, #00e8c6 0deg ${greenSweep}deg, #0ea5e9 ${greenSweep}deg ${completionSweep}deg, rgba(16, 46, 68, 0.72) ${completionSweep}deg 280deg, transparent 280deg 360deg)`;

  return (
    <section className="performance-panel panel">
      <div className="panel-heading">
        <h2>DESEMPENHO DAS TAREFAS</h2>
        {!data.historicalDataAvailable && <span className="history-note">Sem histórico local</span>}
        <select aria-label="Período do gráfico" className="select-button" value={range} onChange={(event) => setRange(event.target.value as "7" | "14" | "30")}>
          <option value="7">Últimos 7 dias</option>
          <option value="14">Últimos 14 dias</option>
          <option value="30">Últimos 30 dias</option>
        </select>
        <button className="dots-button" aria-label="Mais opções" type="button">⠿</button>
      </div>
      <div className="performance-content">
        <div className="chart-wrap">
          <div className="chart-legend"><span className="legend-complete">Concluídas</span><span className="legend-progress">Em Andamento</span><span className="legend-late">Atrasadas</span></div>
          <svg className="performance-chart" viewBox="0 0 680 236" role="img" aria-label={data.historicalDataAvailable ? "Distribuição de atualizações reais de tarefas por dia" : "Sem histórico de tarefas disponível"}>
            <defs>
              <linearGradient id="chart-fill-complete" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#00e8c6" stopOpacity=".24" /><stop offset="1" stopColor="#00e8c6" stopOpacity="0" /></linearGradient>
              <linearGradient id="chart-fill-progress" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#0ea5e9" stopOpacity=".18" /><stop offset="1" stopColor="#0ea5e9" stopOpacity="0" /></linearGradient>
              <linearGradient id="chart-fill-late" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#ff465f" stopOpacity=".16" /><stop offset="1" stopColor="#ff465f" stopOpacity="0" /></linearGradient>
            </defs>
            {[22, 66, 110, 154, 198].map((y) => <line key={y} x1="42" x2="662" y1={y} y2={y} className="chart-grid-line" />)}
            {points.map((point, index) => <line key={`grid-${point.date}`} x1={chartX(index)} x2={chartX(index)} y1="22" y2="198" className="chart-grid-line vertical" />)}
            {data.historicalDataAvailable && (
              <>
                <polygon points={areaPoints("completed")} fill="url(#chart-fill-complete)" />
                <polygon points={areaPoints("inProgress")} fill="url(#chart-fill-progress)" />
                <polygon points={areaPoints("overdue")} fill="url(#chart-fill-late)" />
                <polyline points={linePoints("completed")} className="chart-line complete-line" />
                <polyline points={linePoints("inProgress")} className="chart-line progress-line" />
                <polyline points={linePoints("overdue")} className="chart-line late-line" />
                {points.map((point, index) => {
                  const x = chartX(index);
                  return (
                    <g key={point.date}>
                      <circle cx={x} cy={chartY(point.completed, point)} r="3.4" className="chart-dot dot-complete" />
                      <circle cx={x} cy={chartY(point.inProgress, point)} r="3.2" className="chart-dot dot-progress" />
                      <circle cx={x} cy={chartY(point.overdue, point)} r="3.2" className="chart-dot dot-late" />
                      <text x={x} y="222" className="chart-axis-label" textAnchor="middle">{formatDayMonth(point.date)}</text>
                    </g>
                  );
                })}
              </>
            )}
            {!data.historicalDataAvailable && <text x="350" y="114" className="chart-axis-label" textAnchor="middle">O histórico será exibido após registrar atividades.</text>}
            {[100, 80, 60, 40, 20].map((value, index) => <text key={value} x="30" y={26 + index * 44} className="chart-axis-label" textAnchor="end">{value}</text>)}
          </svg>
        </div>
        <div className="completion-gauge">
          <h3>TAXA DE CONCLUSÃO</h3>
          <div className="gauge-ring" style={{ background: gaugeBackground }}><div><strong>{data.completionRate.toFixed(1)}<small>%</small></strong></div></div>
          <p>{data.weeklyComparisonAvailable ? `${data.weeklyChange > 0 ? "↑ " : ""}${data.weeklyChange}% vs semana anterior` : "Sem histórico para comparar"}</p>
        </div>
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
  const shiftYear = (amount: number) => onMonthChange(new Date(year + amount, month, 1));

  return (
    <section className="calendar-panel panel">
      <div className="panel-heading"><h2>CALENDÁRIO</h2><span className="calendar-dots">⠿</span></div>
      <div className="calendar-controls">
        <div className="calendar-nav-group">
          <button onClick={() => shiftYear(-1)} aria-label="Ano anterior" type="button"><ChevronsLeft size={14} /></button>
          <button onClick={() => shiftMonth(-1)} aria-label="Mês anterior" type="button"><ChevronLeft size={15} /></button>
        </div>
        <strong>{monthLabel}</strong>
        <div className="calendar-nav-group">
          <button onClick={() => shiftMonth(1)} aria-label="Próximo mês" type="button"><ChevronRight size={15} /></button>
          <button onClick={() => shiftYear(1)} aria-label="Próximo ano" type="button"><ChevronsRight size={14} /></button>
        </div>
      </div>
      <div className="calendar-grid calendar-weekdays">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span key={day}>{day}</span>)}</div>
      <div className="calendar-grid calendar-days">{cells.map((cell, index) => <span className={`${cell.muted ? "muted" : ""} ${!cell.muted && cell.day === today.getDate() && month === today.getMonth() && year === today.getFullYear() ? "today" : ""}`} key={`${index}-${cell.day}`}>{cell.day}</span>)}</div>
      <div className="upcoming-list"><div className="upcoming-heading"><h3>PRÓXIMAS TAREFAS AGENDADAS</h3><Link href="/tarefas">Ver todas</Link></div>{tasks.length ? tasks.slice(0, 4).map((task, index) => <div className="upcoming-item" key={task.id}><i className={`category-dot category-${index % 4}`} /><span>{task.title}</span><time>{task.dueLabel}</time><b /></div>) : <p className="empty-state">Nenhuma tarefa agendada.</p>}</div>
    </section>
  );
}

function TasksPanel({ tasks, activeFilter, onFilter }: { tasks: TaskDto[]; activeFilter: string; onFilter: (filter: "Todas" | "Em andamento" | "Atrasadas") => void }) {
  const previewTasks = tasks.slice(0, 5);
  return (
    <section className="tasks-panel panel">
      <div className="panel-heading"><h2>VISÃO GERAL DAS TAREFAS</h2><button className="dots-button" aria-label="Mais opções" type="button">⠿</button></div>
      <div className="task-tabs">{(["Todas", "Em andamento", "Atrasadas"] as const).map((filter) => <button className={activeFilter === filter ? "selected" : ""} key={filter} onClick={() => onFilter(filter)} type="button">{filter.toUpperCase()}</button>)}</div>
      <div className="task-list">{previewTasks.length ? previewTasks.map((task) => <TaskRow task={task} key={task.id} />) : <p className="empty-state">Nenhuma tarefa neste filtro.</p>}</div>
      <Link className="panel-footer-link" href="/tarefas">VER TODAS AS TAREFAS <ArrowRight size={13} /></Link>
    </section>
  );
}

function TaskRow({ task }: { task: TaskDto }) {
  const Icon = task.status === "overdue" ? LockKeyhole
    : task.status === "completed" ? CheckCircle2
      : task.category === "Relatórios" ? FileBarChart2
        : task.category === "Manutenção" ? Settings
          : task.category === "Infraestrutura" ? Database
            : task.category === "Estudo" ? BookOpen
              : task.category === "Pessoal" ? User
                : task.category === "Trabalho" ? Briefcase
                  : ShieldCheck;
  return (
    <article className={`task-row task-${task.status}`}>
      <span className="task-icon"><Icon size={16} /></span>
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
      <div className="panel-heading"><h2>DISTRIBUIÇÃO POR CATEGORIA</h2><button className="dots-button" aria-label="Mais opções" type="button">⋮</button></div>
      <div className="donut-chart" style={{ background: `conic-gradient(${gradient})` }}><div><strong>{formatNumber(data.totalTasks)}</strong><span>TOTAL</span></div></div>
      <ul className="category-legend">{data.categories.map((category) => <li key={category.name}><i style={{ backgroundColor: category.color }} /><span>{category.name}</span><strong>{category.count} <small>({formatPercentage(category.count, total)}%)</small></strong></li>)}</ul>
    </section>
  );
}

function NotificationsPanel({ notifications, onMarkAll }: { notifications: NotificationDto[]; onMarkAll: () => Promise<void> }) {
  const icons = { success: CheckCircle2, info: Info, warning: AlertTriangle, error: XCircle };
  return (
    <section className="notifications-panel panel">
      <div className="panel-heading"><h2>NOTIFICAÇÕES</h2><button className="mark-read" onClick={() => void onMarkAll()} type="button">Marcar todas como lidas</button></div>
      <div className="notification-list">{notifications.length === 0 && <p className="empty-state">Nenhuma notificação.</p>}{notifications.slice(0, 5).map((notification) => {
        const Icon = icons[notification.severity];
        return <article className={`notification-item severity-${notification.severity} ${notification.isRead ? "read" : ""}`} key={notification.id}><span className="notification-icon"><Icon size={17} /></span><div><strong>{notification.title}</strong><small>{notification.message}</small>{notification.createdAt && <time>{formatNotificationTimestamp(notification.createdAt)}</time>}</div><i /></article>;
      })}</div>
      <Link className="panel-footer-link" href="/notificacoes">VER TODAS AS NOTIFICAÇÕES <ArrowRight size={13} /></Link>
    </section>
  );
}
