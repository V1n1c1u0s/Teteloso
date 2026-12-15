"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import Link from "next/link";
import {
  Bell, CalendarDays, Check, CheckCheck, ChevronLeft, ChevronRight, CircleCheck,
  Clock3, Database, FileBarChart2, Home, ListTodo, Moon, Plus, Search, Sun,
} from "lucide-react";
import type { DashboardDto, NotificationDto, TaskDto, TaskStatus } from "@/domain/dashboard-dto";
import { GetDashboard } from "@/application/use-cases/get-dashboard";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";
import { AppShell, type ScreenName } from "@/presentation/components/app-shell";

const statusColors: Record<TaskStatus, string> = {
  not_started: "#168ff0",
  in_progress: "#00d7c0",
  completed: "#00d7a5",
  overdue: "#ff465a",
};

type SecondaryScreen = Exclude<ScreenName, "Dashboard" | "Tarefas">;

export function SecondaryScreenPage({ screen }: { screen: SecondaryScreen }) {
  const gateway = useMemo(() => createDashboardGateway(), []);
  const [data, setData] = useState<DashboardDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setData(await new GetDashboard(gateway).execute());
      setError(null);
    } catch {
      setError("Não foi possível carregar os dados desta tela.");
    } finally {
      setLoading(false);
    }
  }, [gateway]);

  useEffect(() => { void load(); }, [load]);

  if (loading && !data) return <main className="loading-state">Carregando…</main>;
  if (!data) return <main className="loading-state error-state"><p role="alert">{error}</p><button onClick={() => void load()} type="button">Tentar novamente</button></main>;

  return (
    <AppShell activeView={screen} systemHealth={data.systemHealth} notifications={data.notifications} searchableTasks={data.tasks}>
      {error && <div className="load-error" role="alert">{error} <button onClick={() => void load()} type="button">Tentar novamente</button></div>}
      {screen === "Agenda" && <AgendaScreen tasks={data.tasks} />}
      {screen === "Notificações" && <NotificationsScreen notifications={data.notifications} onMarkAll={async () => {
        try {
          await gateway.markAllNotificationsRead();
          await load();
        } catch {
          setError("Não foi possível atualizar as notificações. Tente novamente.");
        }
      }} />}
      {screen === "Relatórios" && <ReportsScreen data={data} />}
      {screen === "Configurações" && <SettingsScreen health={data.systemHealth} />}
    </AppShell>
  );
}

function AgendaScreen({ tasks }: { tasks: TaskDto[] }) {
  const [date, setDate] = useState(() => new Date());
  const [view, setView] = useState<"Semana" | "Dia" | "Mês">("Semana");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const start = new Date(date);
  start.setDate(date.getDate() - ((date.getDay() + 6) % 7));
  const days = Array.from({ length: 7 }, (_, index) => { const day = new Date(start); day.setDate(start.getDate() + index); return day; });
  const scheduled = tasks.filter((task) => task.dueAt && !Number.isNaN(new Date(task.dueAt).getTime()));
  const weekTasks = scheduled.filter((task) => days.some((day) => sameDay(day, new Date(task.dueAt))));
  const selectedTask = scheduled.find((task) => task.id === selectedId) ?? weekTasks[0] ?? null;
  const monthStart = new Date(date.getFullYear(), date.getMonth(), 1);
  const monthDays = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
  const monthOffset = (monthStart.getDay() + 6) % 7;
  const monthCells = Array.from({ length: Math.ceil((monthOffset + monthDays) / 7) * 7 }, (_, index) => index - monthOffset + 1);
  const changePeriod = (direction: number) => {
    const next = new Date(date);
    next.setDate(next.getDate() + direction * (view === "Semana" ? 7 : view === "Dia" ? 1 : monthDays));
    setDate(next);
  };
  const setToday = () => setDate(new Date());
  const monthTitle = date.toLocaleDateString("pt-BR", { month: "long", year: "numeric" });
  const hours = [8, 10, 12, 14, 16, 18, 20];

  return <div className="screen-content agenda-reference-screen">
    <div className="agenda-toolbar panel"><div className="screen-tabs">{(["Semana", "Dia", "Mês"] as const).map((item) => <button className={view === item ? "selected" : ""} key={item} onClick={() => setView(item)} type="button">{item}</button>)}</div><div className="period-control"><button aria-label="Período anterior" onClick={() => changePeriod(-1)} type="button"><ChevronLeft size={17} /></button><strong>{view === "Dia" ? date.toLocaleDateString("pt-BR", { dateStyle: "full" }) : view === "Semana" ? `${days[0].getDate()} – ${days[6].getDate()} de ${monthTitle}` : monthTitle}</strong><button aria-label="Próximo período" onClick={() => changePeriod(1)} type="button"><ChevronRight size={17} /></button></div><Link className="primary-action" href="/tarefas"><Plus size={16} /> NOVA TAREFA</Link></div>
    <div className="agenda-reference-main">
      <section className="week-calendar panel" aria-label="Agenda semanal">
        <div className="week-grid-header"><span />{days.map((day) => <button className={sameDay(day, date) ? "selected" : ""} key={day.toISOString()} onClick={() => { setDate(day); setView("Dia"); }} type="button"><span>{day.toLocaleDateString("pt-BR", { weekday: "short" })}</span><strong>{day.getDate()}</strong></button>)}</div>
        <div className="week-grid-body"><div className="week-time-axis">{hours.map((hour) => <span key={hour}>{String(hour).padStart(2, "0")}:00</span>)}</div><div className="week-day-columns">{days.map((day) => <div className={`week-day-column ${sameDay(day, date) ? "current" : ""}`} key={day.toISOString()}>{weekTasks.filter((task) => sameDay(new Date(task.dueAt), day)).map((task) => {
          const due = new Date(task.dueAt);
          const minute = due.getHours() * 60 + due.getMinutes();
          const top = Math.max(0, Math.min(96, ((minute - 8 * 60) / (12 * 60)) * 100));
          return <button className={`week-event event-${task.status} ${selectedTask?.id === task.id ? "selected" : ""}`} key={task.id} onClick={() => setSelectedId(task.id)} style={{ top: `${top}%` }} type="button"><strong>{task.title}</strong><small>{due.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}</small></button>;
        })}</div>)}</div></div>
        {!weekTasks.length && <div className="agenda-grid-empty">Nenhuma tarefa com prazo nesta semana.</div>}
      </section>
      <aside className="event-detail panel"><div className="panel-heading"><h2>DETALHES DO EVENTO</h2><button aria-label="Limpar seleção" onClick={() => setSelectedId(null)} type="button">×</button></div>{selectedTask ? <><div className="event-detail-title"><span className="event-category-icon"><CalendarDays size={22} /></span><h3>{selectedTask.title}</h3></div><p className="event-detail-date"><CalendarDays size={16} />{new Date(selectedTask.dueAt).toLocaleDateString("pt-BR", { dateStyle: "full" })}</p><p className="event-detail-date"><Clock3 size={16} />{new Date(selectedTask.dueAt).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}</p><span className="event-category-tag">{selectedTask.category}</span><p className="event-description">{selectedTask.description || "Sem descrição para esta tarefa."}</p><div className="event-detail-actions"><Link className="secondary-action" href="/tarefas">Editar tarefa</Link></div></> : <div className="screen-empty"><CalendarDays size={22} /><strong>Selecione uma tarefa</strong><span>Os prazos cadastrados aparecem na agenda.</span></div>}</aside>
    </div>
    <div className="agenda-reference-bottom"><section className="panel upcoming-events"><div className="panel-heading"><h2>PRÓXIMOS EVENTOS</h2><Link href="/tarefas">Ver todas <ChevronRight size={14} /></Link></div>{weekTasks.length ? [...weekTasks].sort((a, b) => new Date(a.dueAt).getTime() - new Date(b.dueAt).getTime()).slice(0, 4).map((task) => <button className="upcoming-event-row" key={task.id} onClick={() => setSelectedId(task.id)} type="button"><i style={{ background: statusColors[task.status] }} /><CalendarDays size={17} /><strong>{task.title}</strong><time>{new Date(task.dueAt).toLocaleDateString("pt-BR", { weekday: "short", hour: "2-digit", minute: "2-digit" })}</time><span>{task.category}</span></button>) : <div className="screen-empty compact"><strong>Nenhum evento nesta semana</strong><span>Adicione prazos às tarefas para vê-los aqui.</span></div>}</section>
      <section className="panel mini-agenda-calendar"><div className="panel-heading"><button aria-label="Mês anterior" onClick={() => setDate(new Date(date.getFullYear(), date.getMonth() - 1, 1))} type="button"><ChevronLeft size={16} /></button><h2>{monthTitle}</h2><button aria-label="Próximo mês" onClick={() => setDate(new Date(date.getFullYear(), date.getMonth() + 1, 1))} type="button"><ChevronRight size={16} /></button></div><div className="mini-calendar-grid">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span className="weekday" key={day}>{day}</span>)}{monthCells.map((day, index) => <button className={`${day < 1 || day > monthDays ? "muted" : ""} ${day === date.getDate() ? "selected" : ""}`} disabled={day < 1 || day > monthDays} key={index} onClick={() => setDate(new Date(date.getFullYear(), date.getMonth(), day))} type="button">{day < 1 ? new Date(date.getFullYear(), date.getMonth(), 0).getDate() + day : day > monthDays ? day - monthDays : day}</button>)}</div><button className="today-link" onClick={setToday} type="button">Ir para hoje</button></section></div>
  </div>;
}

function NotificationsScreen({ notifications, onMarkAll }: { notifications: NotificationDto[]; onMarkAll: () => Promise<void> }) {
  const [filter, setFilter] = useState<"Todas" | "Não lidas" | "Lidas" | "Urgentes">("Todas");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [sortOrder, setSortOrder] = useState<"recent" | "oldest">("recent");
  const [busy, setBusy] = useState(false);
  const unread = notifications.filter((item) => !item.isRead).length;
  const visible = notifications.filter((item) => {
    const matchesFilter = filter === "Todas" || (filter === "Não lidas" ? !item.isRead : filter === "Lidas" ? item.isRead : item.severity === "error");
    const matchesQuery = !query.trim() || `${item.title} ${item.message}`.toLocaleLowerCase("pt-BR").includes(query.trim().toLocaleLowerCase("pt-BR"));
    return matchesFilter && matchesQuery;
  }).sort((left, right) => {
    const compared = (left.createdAt ?? "").localeCompare(right.createdAt ?? "");
    return sortOrder === "recent" ? -compared : compared;
  });
  const selected = visible.find((item) => item.id === selectedId) ?? visible[0] ?? null;
  const markRead = async () => { setBusy(true); try { await onMarkAll(); } finally { setBusy(false); } };
  return <div className="screen-content">
    <section className="screen-intro panel"><div><span className="eyebrow">CENTRAL DE ALERTAS</span><h2>Notificações</h2><p>Acompanhe avisos e atualizações gerados pela sua atividade.</p></div><button className="secondary-action" disabled={!unread || busy} onClick={() => void markRead()} type="button"><CheckCheck size={15} /> MARCAR TODAS COMO LIDAS</button></section>
    <section className="notification-summary-grid">
      <SummaryTile icon={<Bell />} title="TOTAL DE AVISOS" value={notifications.length} tone="blue" />
      <SummaryTile icon={<Bell />} title="NÃO LIDAS" value={unread} tone="cyan" />
      <SummaryTile icon={<CircleCheck />} title="LIDAS" value={notifications.length - unread} tone="green" />
      <SummaryTile icon={<Clock3 />} title="URGENTES" value={notifications.filter(({ severity }) => severity === "error").length} tone="red" />
    </section>
    <div className="notification-screen-layout"><section className="panel notification-screen-panel"><div className="notification-toolbar"><div className="screen-tabs">{(["Todas", "Não lidas", "Lidas", "Urgentes"] as const).map((item) => <button className={filter === item ? "selected" : ""} key={item} onClick={() => setFilter(item)} type="button">{item}<small>{item === "Todas" ? notifications.length : item === "Lidas" ? notifications.length - unread : item === "Urgentes" ? notifications.filter((notification) => notification.severity === "error").length : unread}</small></button>)}</div><div className="notification-list-controls"><label className="task-search"><Search size={14} /><span className="sr-only">Buscar notificações</span><input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Buscar notificações..." /></label><label className="notification-sort">{notifications.length} notificações<select value={sortOrder} onChange={(event) => setSortOrder(event.target.value as "recent" | "oldest")}><option value="recent">Mais recentes</option><option value="oldest">Mais antigas</option></select></label></div></div>
      {visible.length ? <div className="full-notification-list">{visible.map((item) => <NotificationRow item={item} key={item.id} selected={selected?.id === item.id} onSelect={() => setSelectedId(item.id)} />)}</div> : <div className="screen-empty"><Bell size={22} /><strong>Nenhuma notificação {filter === "Todas" ? "por enquanto" : filter.toLocaleLowerCase("pt-BR")}</strong><span>Novos avisos aparecerão aqui.</span></div>}
    </section>
    <aside className="panel notification-detail-panel"><div className="panel-heading"><h2>DETALHES DA NOTIFICAÇÃO</h2><button aria-label="Limpar seleção" onClick={() => setSelectedId(null)} type="button">×</button></div>{selected ? <NotificationDetails item={selected} busy={busy} onMarkAll={() => void markRead()} /> : <div className="screen-empty"><Bell size={22} /><strong>Selecione uma notificação</strong><span>Os detalhes aparecerão aqui.</span></div>}</aside></div>
  </div>;
}

function NotificationRow({ item, selected, onSelect }: { item: NotificationDto; selected: boolean; onSelect: () => void }) {
  const label = item.severity === "error" ? "Urgente" : item.severity === "warning" ? "Atenção" : item.severity === "success" ? "Concluído" : "Atualização";
  const time = item.createdAt ? new Date(item.createdAt.includes("T") ? item.createdAt : `${item.createdAt.replace(" ", "T")}Z`).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) : "Data indisponível";
  return <button aria-pressed={selected} className={`full-notification ${item.isRead ? "read" : "unread"} ${selected ? "selected" : ""}`} onClick={onSelect} type="button"><span className={`notification-symbol severity-${item.severity}`}>{item.severity === "success" ? <Check size={19} /> : item.severity === "error" ? <span>!</span> : item.severity === "warning" ? <Clock3 size={18} /> : <Bell size={18} />}</span><span className="full-notification-copy"><span><strong>{item.title}</strong><span className={`notification-tag severity-${item.severity}`}>{label}</span></span><span className="notification-message">{item.message}</span><small>{time}</small></span>{!item.isRead && <i className="unread-indicator" aria-label="Não lida" />}</button>;
}

function NotificationDetails({ item, busy, onMarkAll }: { item: NotificationDto; busy: boolean; onMarkAll: () => void }) {
  const createdAt = item.createdAt ? new Date(item.createdAt.includes("T") ? item.createdAt : `${item.createdAt.replace(" ", "T")}Z`) : null;
  const label = item.severity === "error" ? "Urgente" : item.severity === "warning" ? "Atenção" : item.severity === "success" ? "Concluída" : "Informação";
  return <><div className={`notification-detail-icon severity-${item.severity}`}>{item.severity === "error" ? "!" : item.severity === "success" ? <Check size={22} /> : item.severity === "warning" ? <Clock3 size={22} /> : <Bell size={22} />}</div><h3>{item.title}</h3><span className={`notification-tag severity-${item.severity}`}>{label}</span><p className="notification-detail-message">{item.message}</p><div className="notification-detail-meta"><span><CalendarDays size={15} />{createdAt && !Number.isNaN(createdAt.getTime()) ? createdAt.toLocaleString("pt-BR", { dateStyle: "long", timeStyle: "short" }) : "Data indisponível"}</span><span><Bell size={15} />Status: {item.isRead ? "Lida" : "Não lida"}</span></div><div className="notification-detail-actions"><button className="secondary-action" disabled={busy || item.isRead} onClick={onMarkAll} type="button"><Check size={15} /> {item.isRead ? "Já lida" : "Marcar todas como lidas"}</button></div></>;
}

function ReportsScreen({ data }: { data: DashboardDto }) {
  const total = data.tasks.length;
  const categories = [...data.categories].sort((a, b) => b.count - a.count);
  let accumulated = 0;
  const categoryGradient = categories.length ? `conic-gradient(${categories.map((category, index) => {
    const start = accumulated;
    accumulated += total ? category.count / total * 100 : 0;
    return `${category.color || ["#078ef4", "#00d3b7", "#8c64ff", "#f6bd49"][index % 4]} ${start}% ${accumulated}%`;
  }).join(", ")})` : "#102a3d";
  const activity = [...data.notifications].sort((left, right) => (right.createdAt ?? "").localeCompare(left.createdAt ?? "")).slice(0, 4);
  return <div className="screen-content">
    <div className="report-page-heading"><div><span className="eyebrow">PROGRESSO E ESTATÍSTICAS</span><h2>Relatórios</h2></div><select aria-label="Período do relatório" defaultValue="current"><option value="current">Resumo atual</option></select></div>
    <section className="report-summary-grid"><SummaryTile icon={<CircleCheck />} title="TAXA DE CONCLUSÃO" value={`${data.completionRate.toFixed(0)}%`} tone="green" /><SummaryTile icon={<ListTodo />} title="TAREFAS CONCLUÍDAS" value={data.completedTasks} tone="blue" /><SummaryTile icon={<Clock3 />} title="EM ANDAMENTO" value={data.inProgressTasks} tone="cyan" /></section>
    <div className="report-grid reference-report-grid">
      <section className="panel report-panel report-trend-panel"><div className="panel-heading"><h2>PRODUTIVIDADE AO LONGO DO TEMPO</h2><span className="muted-copy">Sem histórico</span></div><div className="trend-chart" role="img" aria-label="Sem histórico de produtividade"><div className="trend-y-axis"><span>100%</span><span>75%</span><span>50%</span><span>25%</span><span>0%</span></div><div className="trend-plot">{["100%", "75%", "50%", "25%", "0%"].map((tick) => <i key={tick} />)}<div><FileBarChart2 size={20} /><span>O histórico de produtividade ainda não está disponível.</span></div></div></div><div className="report-history-note"><Database size={14} /> Tendências serão exibidas quando o histórico de tarefas estiver disponível.</div></section>
      <section className="panel report-panel category-donut-panel"><div className="panel-heading"><h2>DISTRIBUIÇÃO POR CATEGORIA</h2></div>{categories.length ? <><div className="report-donut" style={{ background: categoryGradient }}><div><strong>{total}</strong><span>Total</span></div></div><ul className="category-legend">{categories.map((category, index) => <li key={category.name}><i style={{ background: category.color || ["#078ef4", "#00d3b7", "#8c64ff", "#f6bd49"][index % 4] }} /><span>{category.name}</span><strong>{total ? Math.round(category.count / total * 100) : 0}%</strong></li>)}</ul></> : <div className="screen-empty compact"><FileBarChart2 size={21} /><strong>Ainda não há categorias</strong><span>As categorias das tarefas aparecerão aqui.</span></div>}</section>
    </div>
    <section className="panel report-activity-panel"><div className="panel-heading"><h2>ATIVIDADES RECENTES</h2><Link href="/notificacoes">Ver notificações <ChevronRight size={14} /></Link></div>{activity.length ? <div className="report-activity-list">{activity.map((item) => <div className="report-activity-row" key={item.id}><i className={`severity-${item.severity}`} />{item.severity === "success" ? <CircleCheck size={16} /> : item.severity === "warning" || item.severity === "error" ? <Clock3 size={16} /> : <Bell size={16} />}<span><strong>{item.title}</strong><small>{item.message}</small></span><time>{item.createdAt ? new Date(item.createdAt).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) : ""}</time></div>)}</div> : <div className="screen-empty compact"><strong>Sem atividade recente</strong><span>As notificações reais aparecerão aqui.</span></div>}</section>
  </div>;
}

type SettingsTab = "Geral" | "Notificações" | "Aparência" | "Privacidade" | "Backup";
interface LocalPreferences { launchAtLogin: boolean; minimizeToTray: boolean; reminders: boolean; theme: "Claro" | "Escuro" | "Automático"; accent: string; iconStyle: "Modernos" | "Clássicos" }
const defaultPreferences: LocalPreferences = { launchAtLogin: false, minimizeToTray: true, reminders: true, theme: "Escuro", accent: "#078ef4", iconStyle: "Modernos" };
const accentColors = ["#078ef4", "#00d3b7", "#8c64ff", "#ff435d", "#f6bd49", "#11c99b"];

function SettingsScreen({ health }: { health: DashboardDto["systemHealth"] }) {
  const [preferences, setPreferences] = useState(defaultPreferences);
  const [tab, setTab] = useState<SettingsTab>("Geral");
  const [loaded, setLoaded] = useState(false);
  useEffect(() => {
    try {
      const saved = localStorage.getItem("teteloso.preferences");
      if (saved) setPreferences({ ...defaultPreferences, ...JSON.parse(saved) as Partial<LocalPreferences> });
    } catch { /* Keep safe defaults when local preferences cannot be read. */ }
    setLoaded(true);
  }, []);
  useEffect(() => {
    if (!loaded) return;
    try { localStorage.setItem("teteloso.preferences", JSON.stringify(preferences)); } catch { /* Preferences remain available for this session. */ }
  }, [loaded, preferences]);
  const toggle = (key: "launchAtLogin" | "minimizeToTray" | "reminders") => setPreferences((current) => ({ ...current, [key]: !current[key] }));
  return <div className="screen-content settings-screen">
    <nav className="settings-tabs panel" aria-label="Seções das configurações">{(["Geral", "Notificações", "Aparência", "Privacidade", "Backup"] as const).map((item) => <button aria-current={tab === item ? "page" : undefined} className={tab === item ? "selected" : ""} key={item} onClick={() => setTab(item)} type="button">{item}</button>)}</nav>
    {tab === "Geral" && <div className="settings-grid">
      <div className="settings-column">
        <section className="panel settings-panel"><div className="panel-heading"><h2>PREFERÊNCIAS GERAIS</h2></div><SettingToggle icon={<Sun size={17} />} title="Iniciar com o sistema" description="Esta opção depende da integração nativa do desktop." checked={preferences.launchAtLogin} onChange={() => toggle("launchAtLogin")} /><SettingToggle icon={<Moon size={17} />} title="Minimizar para a bandeja" description="Esta opção depende da integração nativa do desktop." checked={preferences.minimizeToTray} onChange={() => toggle("minimizeToTray")} /><label className="setting-select">Idioma da interface<select value="Português (Brasil)" onChange={() => undefined} disabled><option>Português (Brasil)</option></select></label><label className="setting-select">Fuso horário<select value="(UTC-03:00) Brasília" onChange={() => undefined} disabled><option>(UTC-03:00) Brasília</option></select></label><label className="setting-select">Formato de data<select value="DD/MM/AAAA" onChange={() => undefined} disabled><option>DD/MM/AAAA</option></select></label></section>
        <section className="panel settings-panel shortcuts-panel"><div className="panel-heading"><h2>ATALHOS</h2></div><Shortcut icon={<HomeIcon />} title="Abrir Dashboard" keys="Ctrl + 1" href="/" /><Shortcut icon={<CalendarDays size={16} />} title="Abrir Agenda" keys="Ctrl + 2" href="/agenda" /><Shortcut icon={<ListTodo size={16} />} title="Abrir Tarefas" keys="Ctrl + 3" href="/tarefas" /></section>
      </div>
      <div className="settings-column">
        <section className="panel settings-panel appearance-panel"><div className="panel-heading"><h2>TEMA E APARÊNCIA</h2></div><div className="appearance-row"><span>Tema</span><div className="choice-group">{(["Claro", "Escuro", "Automático"] as const).map((theme) => <button className={preferences.theme === theme ? "chosen" : ""} key={theme} onClick={() => setPreferences((current) => ({ ...current, theme }))} type="button">{theme}</button>)}</div></div><div className="appearance-row"><span>Cor principal</span><div className="color-choices">{accentColors.map((color) => <button aria-label={`Selecionar cor ${color}`} aria-pressed={preferences.accent === color} className={preferences.accent === color ? "chosen" : ""} key={color} onClick={() => setPreferences((current) => ({ ...current, accent: color }))} style={{ "--swatch": color } as React.CSSProperties} type="button" />)}</div></div><div className="appearance-row"><span>Ícones</span><div className="choice-group">{(["Modernos", "Clássicos"] as const).map((iconStyle) => <button className={preferences.iconStyle === iconStyle ? "chosen" : ""} key={iconStyle} onClick={() => setPreferences((current) => ({ ...current, iconStyle }))} type="button">{iconStyle}</button>)}</div></div></section>
        <section className="panel about-panel"><div className="panel-heading"><h2>SOBRE O TETELOSO</h2></div><div className="about-content"><img className="about-mascot" src="/assets/brand/brand-mascot-genie.svg" alt="Mascote teteloso" /><div><strong>Teteloso v{health.appVersion}</strong><small>Organize sua vida, seja mais produtivo!</small></div></div><div className="about-links"><a href="#documentacao">Documentação</a><a href="#github">GitHub</a></div><div className="about-health"><span>Banco de dados</span><strong className={health.databaseStatus === "available" ? "positive" : "negative"}>{health.databaseStatus === "available" ? "DISPONÍVEL" : "INDISPONÍVEL"}</strong></div></section>
      </div>
    </div>}
    {tab === "Notificações" && <section className="panel settings-panel"><div className="panel-heading"><h2>PREFERÊNCIAS DE NOTIFICAÇÃO</h2></div><SettingToggle icon={<Bell size={17} />} title="Lembretes de tarefas" description="Preferência local; lembretes nativos ainda não estão conectados." checked={preferences.reminders} onChange={() => toggle("reminders")} /></section>}
    {tab === "Aparência" && <section className="panel settings-panel"><div className="panel-heading"><h2>TEMA E APARÊNCIA</h2></div><p className="settings-footnote">As opções selecionadas ficam salvas neste dispositivo.</p><div className="appearance-row"><span>Tema</span><div className="choice-group">{(["Claro", "Escuro", "Automático"] as const).map((theme) => <button className={preferences.theme === theme ? "chosen" : ""} key={theme} onClick={() => setPreferences((current) => ({ ...current, theme }))} type="button">{theme}</button>)}</div></div><div className="appearance-row"><span>Cor principal</span><div className="color-choices">{accentColors.map((color) => <button aria-label={`Selecionar cor ${color}`} aria-pressed={preferences.accent === color} className={preferences.accent === color ? "chosen" : ""} key={color} onClick={() => setPreferences((current) => ({ ...current, accent: color }))} style={{ "--swatch": color } as React.CSSProperties} type="button" />)}</div></div></section>}
    {tab === "Privacidade" && <section className="panel settings-panel"><div className="panel-heading"><h2>PRIVACIDADE</h2></div><p className="settings-footnote">Seus dados de tarefas permanecem no dispositivo e são armazenados no banco de dados local criptografado.</p><div className="about-health"><span>Banco de dados</span><strong className={health.databaseStatus === "available" ? "positive" : "negative"}>{health.databaseStatus === "available" ? "DISPONÍVEL" : "INDISPONÍVEL"}</strong></div></section>}
    {tab === "Backup" && <section className="panel settings-panel"><div className="panel-heading"><h2>BACKUP LOCAL</h2></div><div className="about-health"><span>Último backup</span><strong>{health.lastBackup ?? "Sem registro"}</strong></div><p className="settings-footnote">Os backups são gerenciados pelo aplicativo desktop.</p></section>}
  </div>;
}

function HomeIcon() { return <Home size={16} />; }

function SettingToggle({ icon, title, description, checked, onChange }: { icon: React.ReactNode; title: string; description: string; checked: boolean; onChange: () => void }) {
  return <div className="setting-toggle-row"><span className="setting-icon">{icon}</span><span className="setting-toggle-copy"><strong>{title}</strong><small>{description}</small></span><button aria-label={`${title}: ${checked ? "ativado" : "desativado"}`} aria-pressed={checked} className={`toggle-switch ${checked ? "on" : ""}`} onClick={onChange} type="button"><i /></button></div>;
}

function Shortcut({ icon, title, keys, href }: { icon: React.ReactNode; title: string; keys: string; href: string }) {
  return <Link className="shortcut-row" href={href}><span>{icon}{title}</span><kbd>{keys}</kbd></Link>;
}

function SummaryTile({ icon, title, value, tone }: { icon: React.ReactNode; title: string; value: string | number; tone: string }) {
  return <article className={`summary-tile panel tone-${tone}`}><span className="summary-tile-icon">{icon}</span><div><small>{title}</small><strong>{value}</strong></div></article>;
}

function sameDay(left: Date, right: Date) {
  return left.getFullYear() === right.getFullYear() && left.getMonth() === right.getMonth() && left.getDate() === right.getDate();
}
