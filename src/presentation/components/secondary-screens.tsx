"use client";

import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import Link from "next/link";
import {
  Bell, CalendarDays, Check, CheckCheck, ChevronLeft, ChevronRight, CircleCheck,
  Clock3, Database, FileBarChart2, Home, ListTodo, Moon, Plus, Sun, Tag, Trash2, X,
} from "lucide-react";
import type { CalendarEventDto, CalendarEventInput, DashboardDto, NotificationDto } from "@/domain/dashboard-dto";
import { GetDashboard } from "@/application/use-cases/get-dashboard";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";
import { AppShell, type ScreenName } from "@/presentation/components/app-shell";

const eventColors: Record<string, string> = { Trabalho: "#0b9cf5", Estudo: "#00d7b7", Saúde: "#9e54ff" };
const eventColor = (category: string) => eventColors[category] ?? "#00c8df";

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
    <AppShell activeView={screen} systemHealth={data.systemHealth} notifications={data.notifications} searchableTasks={data.tasks} searchableEvents={data.events}>
      {error && <div className="load-error" role="alert">{error} <button onClick={() => void load()} type="button">Tentar novamente</button></div>}
      {screen === "Agenda" && <AgendaScreen
        events={data.events}
        onCreate={async (input) => { const event = await gateway.createCalendarEvent(input); await load(); return event; }}
        onUpdate={async (eventId, input) => { const event = await gateway.updateCalendarEvent(eventId, input); await load(); return event; }}
        onDelete={async (eventId) => { await gateway.deleteCalendarEvent(eventId); await load(); }}
      />}
      {screen === "Notificações" && <NotificationsScreen notifications={data.notifications} onDelete={async (id) => {
        await gateway.deleteNotification(id);
        await load();
      }} onMarkOne={async (id) => {
        try {
          await gateway.markNotificationRead(id);
          await load();
        } catch {
          setError("Não foi possível atualizar a notificação. Tente novamente.");
        }
      }} onMarkAll={async () => {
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

function AgendaScreen({ events, onCreate, onUpdate, onDelete }: { events: CalendarEventDto[]; onCreate: (input: CalendarEventInput) => Promise<CalendarEventDto>; onUpdate: (id: string, input: CalendarEventInput) => Promise<CalendarEventDto>; onDelete: (id: string) => Promise<void> }) {
  const [date, setDate] = useState(() => new Date());
  const [clockNow, setClockNow] = useState(() => new Date());
  const [view, setView] = useState<"Semana" | "Dia" | "Mês">("Semana");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [dialogEvent, setDialogEvent] = useState<CalendarEventDto | null | undefined>(undefined);
  const [actionError, setActionError] = useState<string | null>(null);
  const start = new Date(date);
  start.setDate(date.getDate() - ((date.getDay() + 6) % 7));
  const weekDays = Array.from({ length: 7 }, (_, index) => { const day = new Date(start); day.setDate(start.getDate() + index); return day; });
  const days = view === "Dia" ? [new Date(date)] : weekDays;
  const scheduled = events.filter((event) => event.startsAt && !Number.isNaN(new Date(event.startsAt).getTime()));
  const weekEvents = scheduled.filter((event) => weekDays.some((day) => sameDay(day, new Date(event.startsAt))));
  const monthStart = new Date(date.getFullYear(), date.getMonth(), 1);
  const monthDays = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
  const monthOffset = monthStart.getDay();
  const monthCells = Array.from({ length: Math.ceil((monthOffset + monthDays) / 7) * 7 }, (_, index) => index - monthOffset + 1);
  const displayedEvents = view === "Semana" ? weekEvents : view === "Dia"
    ? scheduled.filter((event) => sameDay(new Date(event.startsAt), date))
    : scheduled.filter((event) => { const starts = new Date(event.startsAt); return starts.getFullYear() === date.getFullYear() && starts.getMonth() === date.getMonth(); });
  const selectedEvent = scheduled.find((event) => event.id === selectedId) ?? displayedEvents.find((event) => sameDay(new Date(event.startsAt), date)) ?? displayedEvents[0] ?? null;
  const changePeriod = (direction: number) => {
    const next = new Date(date);
    next.setDate(next.getDate() + direction * (view === "Semana" ? 7 : view === "Dia" ? 1 : monthDays));
    setDate(next);
  };
  const setToday = () => setDate(new Date());
  const monthTitle = date.toLocaleDateString("pt-BR", { month: "long", year: "numeric" });
  const hours = [8, 10, 12, 14, 16, 18, 20];
  useEffect(() => {
    const timer = window.setInterval(() => setClockNow(new Date()), 30_000);
    return () => window.clearInterval(timer);
  }, []);
  const currentMinute = clockNow.getHours() * 60 + clockNow.getMinutes();
  const currentTimePosition = ((currentMinute - 8 * 60) / (12 * 60)) * 100;
  const showCurrentTime = view !== "Mês" && sameDay(date, clockNow) && currentTimePosition >= 0 && currentTimePosition <= 100;
  const removeEvent = async (eventId: string) => {
    if (!window.confirm("Excluir este evento da agenda?")) return;
    try { await onDelete(eventId); setSelectedId(null); setActionError(null); } catch { setActionError("Não foi possível excluir o evento. Tente novamente."); }
  };

  return <div className="screen-content agenda-reference-screen">
    {actionError && <div className="load-error" role="alert">{actionError}</div>}
    <div className="agenda-toolbar panel"><div className="screen-tabs">{(["Semana", "Dia", "Mês"] as const).map((item) => <button className={view === item ? "selected" : ""} key={item} onClick={() => setView(item)} type="button">{item}</button>)}</div><div className="period-control"><button aria-label="Período anterior" onClick={() => changePeriod(-1)} type="button"><ChevronLeft size={17} /></button><strong>{view === "Dia" ? date.toLocaleDateString("pt-BR", { dateStyle: "full" }) : view === "Semana" ? `${days[0].getDate()} – ${days[6].getDate()} de ${monthTitle}` : monthTitle}</strong><button aria-label="Próximo período" onClick={() => changePeriod(1)} type="button"><ChevronRight size={17} /></button></div><button className="primary-action" onClick={() => setDialogEvent(null)} type="button"><Plus size={16} /> NOVO EVENTO</button></div>
    <div className="agenda-reference-main">
      <section className="week-calendar panel" aria-label={view === "Mês" ? "Agenda mensal" : view === "Dia" ? "Agenda diária" : "Agenda semanal"}>
        {view === "Mês" ? <div className="agenda-month-view"><div className="agenda-month-weekdays">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span key={day}>{day}</span>)}</div><div className="agenda-month-grid">{monthCells.map((day, index) => {
          const valid = day > 0 && day <= monthDays;
          const cellDate = new Date(date.getFullYear(), date.getMonth(), day);
          const dayEvents = valid ? scheduled.filter((event) => sameDay(new Date(event.startsAt), cellDate)) : [];
          return <button className={`${valid ? "" : "muted"} ${valid && sameDay(cellDate, date) ? "selected" : ""}`} disabled={!valid} key={index} onClick={() => { setDate(cellDate); setView("Dia"); }} type="button"><strong>{valid ? day : day < 1 ? new Date(date.getFullYear(), date.getMonth(), 0).getDate() + day : day - monthDays}</strong>{dayEvents.slice(0, 2).map((event) => <span key={event.id}>{event.title}</span>)}</button>;
        })}</div></div> : <><div className="week-grid-header" style={{ gridTemplateColumns: `58px repeat(${days.length}, minmax(0, 1fr))` }}><span />{days.map((day) => <button className={sameDay(day, date) ? "selected" : ""} key={day.toISOString()} onClick={() => { setDate(day); setView("Dia"); }} type="button"><span>{day.toLocaleDateString("pt-BR", { weekday: "short" })}</span><strong>{day.getDate()}</strong></button>)}</div>
        <div className="week-grid-body"><div className="week-time-axis">{hours.map((hour) => <span key={hour}>{String(hour).padStart(2, "0")}:00</span>)}</div><div className="week-day-columns" style={{ gridTemplateColumns: `repeat(${days.length}, minmax(0, 1fr))` }}>{days.map((day) => {
          const dayEvents = displayedEvents.filter((event) => sameDay(new Date(event.startsAt), day));
          const positions = eventColumnPositions(dayEvents);
          return <div className={`week-day-column ${sameDay(day, date) ? "current" : ""}`} key={day.toISOString()}>{dayEvents.map((event) => {
            const due = new Date(event.startsAt);
            const minute = due.getHours() * 60 + due.getMinutes();
            const top = Math.max(0, Math.min(96, ((minute - 8 * 60) / (12 * 60)) * 100));
            const position = positions.get(event.id) ?? { column: 0, count: 1 };
            const width = 100 / position.count;
            return <button className={`week-event ${selectedEvent?.id === event.id ? "selected" : ""}`} key={event.id} onClick={() => setSelectedId(event.id)} style={{ top: `${top}%`, left: `calc(${position.column * width}% + 2px)`, width: `calc(${width}% - 4px)`, right: "auto", "--event-color": eventColor(event.category) } as React.CSSProperties} type="button"><strong>{event.title}</strong><small>{due.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}</small></button>;
          })}</div>;
        })}</div>{showCurrentTime && <div className="agenda-current-time" style={{ top: `${currentTimePosition}%` }}><span>{clockNow.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}</span><i /></div>}</div></>}
        {!displayedEvents.length && <div className="agenda-grid-empty">Nenhum evento neste período.</div>}
      </section>
      <aside className="event-detail panel"><div className="panel-heading"><h2>DETALHES DO EVENTO</h2><button aria-label="Limpar seleção" onClick={() => setSelectedId(null)} type="button">×</button></div>{selectedEvent ? <><div className="event-detail-title"><span className="event-category-icon" style={{ color: eventColor(selectedEvent.category) }}><CalendarDays size={22} /></span><h3>{selectedEvent.title}</h3></div><p className="event-detail-date"><CalendarDays size={16} />{new Date(selectedEvent.startsAt).toLocaleDateString("pt-BR", { dateStyle: "full" })}</p><p className="event-detail-date"><Clock3 size={16} />{new Date(selectedEvent.startsAt).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })} – {new Date(selectedEvent.endsAt).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}</p><span className="event-category-tag" style={{ color: eventColor(selectedEvent.category), borderColor: eventColor(selectedEvent.category) }}>{selectedEvent.category}</span><p className="event-description">{selectedEvent.description || "Sem descrição para este evento."}</p><div className="event-reminder-line"><Bell size={15} /> Lembrete <strong>{selectedEvent.reminderMinutes === null ? "Desativado" : `${selectedEvent.reminderMinutes} min antes`}</strong></div><div className="event-detail-actions"><button className="secondary-action" onClick={() => setDialogEvent(selectedEvent)} type="button">Editar evento</button><button className="danger-action" onClick={() => void removeEvent(selectedEvent.id)} type="button">Excluir</button></div></> : <div className="screen-empty"><CalendarDays size={22} /><strong>Selecione um evento</strong><span>Os eventos da agenda aparecem aqui.</span></div>}</aside>
    </div>
    <div className="agenda-reference-bottom"><section className="panel upcoming-events"><div className="panel-heading"><h2>PRÓXIMOS EVENTOS</h2><button onClick={() => setView("Semana")} type="button">Ver todos <ChevronRight size={14} /></button></div>{displayedEvents.length ? [...displayedEvents].sort((a, b) => a.startsAt.localeCompare(b.startsAt)).slice(0, 4).map((event) => <button className="upcoming-event-row" key={event.id} onClick={() => setSelectedId(event.id)} type="button"><i style={{ background: eventColor(event.category) }} /><CalendarDays size={17} /><strong>{event.title}</strong><time>{new Date(event.startsAt).toLocaleDateString("pt-BR", { weekday: "short", hour: "2-digit", minute: "2-digit" })}</time><span>{event.category}</span></button>) : <div className="screen-empty compact"><strong>Nenhum evento neste período</strong><span>Crie um evento para vê-lo na agenda.</span></div>}</section>
      <section className="panel mini-agenda-calendar"><div className="panel-heading"><button aria-label="Mês anterior" onClick={() => setDate(new Date(date.getFullYear(), date.getMonth() - 1, 1))} type="button"><ChevronLeft size={16} /></button><h2>{monthTitle}</h2><button aria-label="Próximo mês" onClick={() => setDate(new Date(date.getFullYear(), date.getMonth() + 1, 1))} type="button"><ChevronRight size={16} /></button></div><div className="mini-calendar-grid">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span className="weekday" key={day}>{day}</span>)}{monthCells.map((day, index) => <button className={`${day < 1 || day > monthDays ? "muted" : ""} ${day === date.getDate() ? "selected" : ""}`} disabled={day < 1 || day > monthDays} key={index} onClick={() => setDate(new Date(date.getFullYear(), date.getMonth(), day))} type="button">{day < 1 ? new Date(date.getFullYear(), date.getMonth(), 0).getDate() + day : day > monthDays ? day - monthDays : day}</button>)}</div><button className="today-link" onClick={setToday} type="button">Ir para hoje</button></section></div>
    {dialogEvent !== undefined && <CalendarEventDialog event={dialogEvent} onClose={() => setDialogEvent(undefined)} onSubmit={async (input) => { const result = dialogEvent ? await onUpdate(dialogEvent.id, input) : await onCreate(input); setSelectedId(result.id); setDialogEvent(undefined); }} />}
  </div>;
}

function CalendarEventDialog({ event, onClose, onSubmit }: { event: CalendarEventDto | null; onClose: () => void; onSubmit: (input: CalendarEventInput) => Promise<void> }) {
  const [title, setTitle] = useState(event?.title ?? "");
  const [category, setCategory] = useState(event?.category ?? "");
  const [description, setDescription] = useState(event?.description ?? "");
  const [startsAt, setStartsAt] = useState(event?.startsAt.slice(0, 16) ?? "");
  const [endsAt, setEndsAt] = useState(event?.endsAt.slice(0, 16) ?? "");
  const [reminder, setReminder] = useState(event?.reminderMinutes?.toString() ?? "30");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const submit = async (formEvent: FormEvent<HTMLFormElement>) => {
    formEvent.preventDefault();
    if (new Date(endsAt) <= new Date(startsAt)) return setError("O horário de término deve ser posterior ao início.");
    setSaving(true);
    setError(null);
    try {
      await onSubmit({ title: title.trim(), category: category.trim(), description: description.trim() || undefined, startsAt, endsAt, reminderMinutes: reminder === "none" ? null : Number(reminder) });
    } catch {
      setError("Não foi possível salvar o evento. Verifique os dados e tente novamente.");
    } finally {
      setSaving(false);
    }
  };
  return <div className="task-dialog-overlay" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget && !saving) onClose(); }}><section className="task-dialog panel" role="dialog" aria-modal="true" aria-labelledby="calendar-event-dialog-title"><div className="task-dialog-heading"><div><span className="eyebrow">AGENDA</span><h2 id="calendar-event-dialog-title">{event ? "Editar evento" : "Novo evento"}</h2></div><button onClick={onClose} disabled={saving} aria-label="Fechar formulário" type="button"><X size={18} /></button></div><form onSubmit={(formEvent) => void submit(formEvent)}><label>Título <span aria-hidden="true">*</span><input autoFocus maxLength={120} required value={title} onChange={(inputEvent) => setTitle(inputEvent.target.value)} placeholder="Ex.: Reunião do projeto" /></label><label>Categoria <span aria-hidden="true">*</span><input maxLength={60} required value={category} onChange={(inputEvent) => setCategory(inputEvent.target.value)} placeholder="Ex.: Trabalho" /></label><label>Descrição <small>(opcional)</small><textarea maxLength={1000} value={description} onChange={(inputEvent) => setDescription(inputEvent.target.value)} placeholder="Detalhes do evento" /></label><label>Início<input type="datetime-local" required value={startsAt} onChange={(inputEvent) => setStartsAt(inputEvent.target.value)} /></label><label>Término<input type="datetime-local" required value={endsAt} onChange={(inputEvent) => setEndsAt(inputEvent.target.value)} /></label><label>Lembrete<select value={reminder} onChange={(inputEvent) => setReminder(inputEvent.target.value)}><option value="none">Sem lembrete</option><option value="0">No horário</option><option value="15">15 min antes</option><option value="30">30 min antes</option><option value="60">1 hora antes</option><option value="1440">1 dia antes</option></select></label>{error && <p className="form-error" role="alert">{error}</p>}<div className="task-dialog-actions"><button className="secondary-action" disabled={saving} onClick={onClose} type="button">CANCELAR</button><button className="primary-action" disabled={saving} type="submit">{saving ? "SALVANDO…" : event ? "SALVAR ALTERAÇÕES" : "CRIAR EVENTO"}</button></div></form></section></div>;
}

function NotificationsScreen({ notifications, onMarkAll, onMarkOne, onDelete }: { notifications: NotificationDto[]; onMarkAll: () => Promise<void>; onMarkOne: (id: string) => Promise<void>; onDelete: (id: string) => Promise<void> }) {
  const [filter, setFilter] = useState<"Todas" | "Não lidas" | "Lidas" | "Urgentes">("Todas");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [sortOrder, setSortOrder] = useState<"recent" | "oldest">("recent");
  const [busy, setBusy] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const unread = notifications.filter((item) => !item.isRead).length;
  const visible = notifications.filter((item) => {
    const matchesFilter = filter === "Todas" || (filter === "Não lidas" ? !item.isRead : filter === "Lidas" ? item.isRead : item.severity === "error");
    return matchesFilter;
  }).sort((left, right) => {
    const compared = (left.createdAt ?? "").localeCompare(right.createdAt ?? "");
    return sortOrder === "recent" ? -compared : compared;
  });
  const selected = visible.find((item) => item.id === selectedId) ?? visible[0] ?? null;
  const markRead = async (notificationId?: string) => { setBusy(true); try { if (notificationId) await onMarkOne(notificationId); else await onMarkAll(); } finally { setBusy(false); } };
  const deleteOne = async (id: string) => {
    setBusy(true);
    setActionError(null);
    try { await onDelete(id); setSelectedId(null); } catch { setActionError("Não foi possível excluir a notificação. Tente novamente."); } finally { setBusy(false); }
  };
  return <div className="screen-content">
    {actionError && <div className="load-error" role="alert">{actionError}</div>}
    <section className="notification-summary-grid">
      <SummaryTile icon={<Bell />} title="TOTAL DE NOTIFICAÇÕES" value={notifications.length} tone="blue" sparkline={notificationTrend(notifications)} />
      <SummaryTile icon={<Bell />} title="NÃO LIDAS" value={unread} tone="cyan" sparkline={notificationTrend(notifications.filter(({ isRead }) => !isRead))} />
      <SummaryTile icon={<CircleCheck />} title="LIDAS" value={notifications.length - unread} tone="green" sparkline={notificationTrend(notifications.filter(({ isRead }) => isRead))} />
      <SummaryTile icon={<Clock3 />} title="URGENTES" value={notifications.filter(({ severity }) => severity === "error").length} tone="red" sparkline={notificationTrend(notifications.filter(({ severity }) => severity === "error"))} />
    </section>
    <div className="notification-screen-layout"><section className="panel notification-screen-panel"><div className="notification-toolbar"><div className="screen-tabs">{(["Todas", "Não lidas", "Lidas", "Urgentes"] as const).map((item) => <button className={filter === item ? "selected" : ""} key={item} onClick={() => setFilter(item)} type="button">{item}<small>{item === "Todas" ? notifications.length : item === "Lidas" ? notifications.length - unread : item === "Urgentes" ? notifications.filter((notification) => notification.severity === "error").length : unread}</small></button>)}</div><div className="notification-list-controls"><label className="notification-sort">{notifications.length} notificações<select value={sortOrder} onChange={(event) => setSortOrder(event.target.value as "recent" | "oldest")}><option value="recent">Mais recentes</option><option value="oldest">Mais antigas</option></select></label><button className="mark-read" disabled={!unread || busy} onClick={() => void markRead()} type="button"><CheckCheck size={14} /> Marcar todas como lidas</button></div></div>
      {visible.length ? <div className="full-notification-list">{visible.map((item) => <NotificationRow item={item} key={item.id} selected={selected?.id === item.id} onSelect={() => setSelectedId(item.id)} />)}</div> : <div className="screen-empty"><Bell size={22} /><strong>Nenhuma notificação {filter === "Todas" ? "por enquanto" : filter.toLocaleLowerCase("pt-BR")}</strong><span>Novos avisos aparecerão aqui.</span></div>}
    </section>
    <aside className="panel notification-detail-panel"><div className="panel-heading"><h2>DETALHES DA NOTIFICAÇÃO</h2><button aria-label="Limpar seleção" onClick={() => setSelectedId(null)} type="button">×</button></div>{selected ? <NotificationDetails item={selected} busy={busy} onMarkRead={() => void markRead(selected.id)} onDelete={() => { if (window.confirm("Excluir esta notificação?")) void deleteOne(selected.id); }} /> : <div className="screen-empty"><Bell size={22} /><strong>Selecione uma notificação</strong><span>Os detalhes aparecerão aqui.</span></div>}</aside></div>
  </div>;
}

function NotificationRow({ item, selected, onSelect }: { item: NotificationDto; selected: boolean; onSelect: () => void }) {
  const label = item.severity === "error" ? "Urgente" : item.severity === "warning" ? "Atenção" : item.severity === "success" ? "Concluído" : "Atualização";
  const time = item.createdAt ? new Date(item.createdAt.includes("T") ? item.createdAt : `${item.createdAt.replace(" ", "T")}Z`).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) : "Data indisponível";
  return <button aria-pressed={selected} className={`full-notification ${item.isRead ? "read" : "unread"} ${selected ? "selected" : ""}`} onClick={onSelect} type="button"><span className={`notification-symbol severity-${item.severity}`}>{item.severity === "success" ? <Check size={19} /> : item.severity === "error" ? <span>!</span> : item.severity === "warning" ? <Clock3 size={18} /> : <Bell size={18} />}</span><span className="full-notification-copy"><span><strong>{item.title}</strong><span className={`notification-tag severity-${item.severity}`}>{label}</span></span><span className="notification-message">{item.message}</span><small>{time}</small></span>{!item.isRead && <i className="unread-indicator" aria-label="Não lida" />}</button>;
}

function NotificationDetails({ item, busy, onMarkRead, onDelete }: { item: NotificationDto; busy: boolean; onMarkRead: () => void; onDelete: () => void }) {
  const createdAt = item.createdAt ? new Date(item.createdAt.includes("T") ? item.createdAt : `${item.createdAt.replace(" ", "T")}Z`) : null;
  const label = item.severity === "error" ? "Urgente" : item.severity === "warning" ? "Atenção" : item.severity === "success" ? "Concluída" : "Informação";
  return <><div className={`notification-detail-icon severity-${item.severity}`}>{item.severity === "error" ? "!" : item.severity === "success" ? <Check size={22} /> : item.severity === "warning" ? <Clock3 size={22} /> : <Bell size={22} />}</div><h3>{item.title}</h3><span className={`notification-tag severity-${item.severity}`}>{label}</span><p className="notification-detail-message">{item.message}</p><div className="notification-detail-meta"><span><CalendarDays size={15} />{createdAt && !Number.isNaN(createdAt.getTime()) ? createdAt.toLocaleString("pt-BR", { dateStyle: "long", timeStyle: "short" }) : "Data indisponível"}</span><span><Tag size={15} />Categoria: {item.category}</span></div><div className="notification-detail-actions"><button className="secondary-action" disabled={busy || item.isRead} onClick={onMarkRead} type="button"><Check size={15} /> {item.isRead ? "Já lida" : "Marcar como lida"}</button><button className="danger-action" disabled={busy} onClick={() => void onDelete()} type="button"><Trash2 size={15} /> Excluir</button></div></>;
}

function ReportsScreen({ data }: { data: DashboardDto }) {
  const [tab, setTab] = useState<"Produtividade" | "Tarefas" | "Agenda" | "Tempo">("Produtividade");
  const [period, setPeriod] = useState<"7" | "30" | "all">("30");
  const total = data.tasks.length;
  const categories = [...data.categories].sort((a, b) => b.count - a.count);
  let accumulated = 0;
  const categoryGradient = categories.length ? `conic-gradient(${categories.map((category, index) => {
    const start = accumulated;
    accumulated += total ? category.count / total * 100 : 0;
    return `${category.color || ["#078ef4", "#00d3b7", "#8c64ff", "#f6bd49"][index % 4]} ${start}% ${accumulated}%`;
  }).join(", ")})` : "#102a3d";
  const periodDays = period === "all" ? Number.POSITIVE_INFINITY : Number(period);
  const cutoff = Date.now() - periodDays * 86_400_000;
  const history = period === "7" ? data.history.slice(-7) : data.history;
  const activity = [...data.notifications]
    .filter((item) => !item.createdAt || new Date(item.createdAt).getTime() >= cutoff)
    .sort((left, right) => (right.createdAt ?? "").localeCompare(left.createdAt ?? "")).slice(0, 4);
  return <div className="screen-content">
    <div className="report-toolbar"><div className="report-tabs screen-tabs">{(["Produtividade", "Tarefas", "Agenda", "Tempo"] as const).map((item) => <button className={tab === item ? "selected" : ""} key={item} onClick={() => setTab(item)} type="button">{item}</button>)}</div><select aria-label="Período do relatório" value={period} onChange={(event) => setPeriod(event.target.value as "7" | "30" | "all")}><option value="30">Últimos 30 dias</option><option value="7">Últimos 7 dias</option><option value="all">Todo o período</option></select></div>
    {tab !== "Tempo" && <section className="report-summary-grid"><SummaryTile icon={<CircleCheck />} title="TAXA DE CONCLUSÃO" value={`${data.completionRate.toFixed(0)}%`} tone="green" /><SummaryTile icon={<ListTodo />} title="TAREFAS CONCLUÍDAS" value={data.completedTasks} tone="blue" /><SummaryTile icon={tab === "Agenda" ? <CalendarDays /> : <Clock3 />} title={tab === "Agenda" ? "EVENTOS AGENDADOS" : "TEMPO FOCADO"} value={tab === "Agenda" ? data.events.length : "—"} tone="cyan" /></section>}
    {tab === "Produtividade" && <div className="report-grid reference-report-grid">
      <section className="panel report-panel report-trend-panel"><div className="panel-heading"><h2>PRODUTIVIDADE AO LONGO DO TEMPO</h2>{!history.length && <span className="muted-copy">Sem histórico</span>}</div><HistoryTrendChart points={history} /><div className="report-history-note"><Database size={14} /> {history.length ? "Distribuição real das atualizações registradas por dia." : "Tendências serão exibidas quando o histórico de tarefas estiver disponível."}</div></section>
      <section className="panel report-panel category-donut-panel"><div className="panel-heading"><h2>DISTRIBUIÇÃO POR CATEGORIA</h2></div>{categories.length ? <><div className="report-donut" style={{ background: categoryGradient }}><div><strong>{total}</strong><span>Total</span></div></div><ul className="category-legend">{categories.map((category, index) => <li key={category.name}><i style={{ background: category.color || ["#078ef4", "#00d3b7", "#8c64ff", "#f6bd49"][index % 4] }} /><span>{category.name}</span><strong>{total ? Math.round(category.count / total * 100) : 0}%</strong></li>)}</ul></> : <div className="screen-empty compact"><FileBarChart2 size={21} /><strong>Ainda não há categorias</strong><span>As categorias das tarefas aparecerão aqui.</span></div>}</section>
    </div>}
    {tab === "Tarefas" && <TaskReportPanel data={data} />}
    {tab === "Agenda" && <EventReportPanel events={data.events} />}
    {tab === "Tempo" && <section className="panel report-no-time"><Clock3 size={24} /><h2>SEM REGISTROS DE TEMPO</h2><p>O acompanhamento de tempo focado ainda não está disponível. Não há horas estimadas ou inventadas neste relatório.</p></section>}
    {tab === "Produtividade" && <section className="panel report-activity-panel"><div className="panel-heading"><h2>ATIVIDADES RECENTES</h2><Link href="/notificacoes">Ver notificações <ChevronRight size={14} /></Link></div>{activity.length ? <div className="report-activity-list">{activity.map((item) => <div className="report-activity-row" key={item.id}><i className={`severity-${item.severity}`} />{item.severity === "success" ? <CircleCheck size={16} /> : item.severity === "warning" || item.severity === "error" ? <Clock3 size={16} /> : <Bell size={16} />}<span><strong>{item.title}</strong><small>{item.message}</small></span><time>{item.createdAt ? new Date(item.createdAt).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) : ""}</time></div>)}</div> : <div className="screen-empty compact"><strong>Sem atividade recente</strong><span>As notificações reais aparecerão aqui.</span></div>}</section>}
  </div>;
}

function TaskReportPanel({ data }: { data: DashboardDto }) {
  const totals = [
    ["Pendentes", data.tasks.filter((task) => task.status === "not_started").length, "#168ff0"],
    ["Em andamento", data.inProgressTasks, "#00d7c0"],
    ["Concluídas", data.completedTasks, "#00d7a5"],
    ["Atrasadas", data.overdueTasks, "#ff465a"],
  ] as const;
  return <section className="panel report-status-panel"><div className="panel-heading"><h2>STATUS DAS TAREFAS</h2><span>{data.totalTasks} tarefas</span></div>{totals.map(([label, count, color]) => <div className="report-status-row" key={label}><span><i style={{ background: color }} />{label}</span><div className="report-track"><i style={{ width: `${data.totalTasks ? count / data.totalTasks * 100 : 0}%`, background: color }} /></div><strong>{count}</strong></div>)}<Link className="panel-footer-link" href="/tarefas">ABRIR TAREFAS <ChevronRight size={14} /></Link></section>;
}

function EventReportPanel({ events }: { events: CalendarEventDto[] }) {
  const sorted = [...events].sort((left, right) => left.startsAt.localeCompare(right.startsAt));
  return <section className="panel report-status-panel"><div className="panel-heading"><h2>EVENTOS NA AGENDA</h2><span>{events.length} eventos</span></div>{sorted.slice(0, 8).map((event) => <div className="report-event-row" key={event.id}><CalendarDays size={16} /><span><strong>{event.title}</strong><small>{event.category}</small></span><time>{new Date(event.startsAt).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" })}</time></div>)}{!events.length && <div className="screen-empty compact"><strong>Nenhum evento registrado</strong><span>Crie eventos pela Agenda para gerar este relatório.</span></div>}<Link className="panel-footer-link" href="/agenda">ABRIR AGENDA <ChevronRight size={14} /></Link></section>;
}

function HistoryTrendChart({ points }: { points: DashboardDto["history"] }) {
  if (!points.length) return <div className="screen-empty compact"><FileBarChart2 size={20} /><strong>Sem histórico de produtividade</strong><span>As alterações reais aparecerão aqui.</span></div>;
  const visible = points.slice(-7);
  const xAt = (index: number) => visible.length < 2 ? 45 : 45 + index * 365 / (visible.length - 1);
  const ratioAt = (value: number, point: DashboardDto["history"][number]) => {
    const dailyTotal = point.completed + point.inProgress + point.overdue;
    return dailyTotal ? value / dailyTotal : 0;
  };
  const yAt = (value: number, point: DashboardDto["history"][number]) => 186 - ratioAt(value, point) * 165;
  const series = (key: "completed" | "inProgress" | "overdue") => visible.map((point, index) => `${xAt(index)},${yAt(point[key], point)}`).join(" ");
  return <svg className="report-history-chart" viewBox="0 0 430 220" role="img" aria-label="Proporção de tarefas concluídas nas atualizações registradas por dia"><g>{[21, 62, 103, 144, 186].map((y) => <line key={y} x1="45" x2="410" y1={y} y2={y} />)}</g>{["100%", "75%", "50%", "25%", "0%"].map((label, index) => <text className="axis-label" key={label} x="39" y={24 + index * 41}>{label}</text>)}<polyline className="history-completed" points={series("completed")} />{visible.map((point, index) => <text key={point.date} x={xAt(index)} y="208">{point.date.slice(5).replace("-", "/")}</text>)}</svg>;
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
  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: light)");
    const updateTheme = () => {
      document.documentElement.dataset.theme = preferences.theme === "Automático"
        ? media.matches ? "claro" : "escuro"
        : preferences.theme.toLowerCase();
    };
    updateTheme();
    if (preferences.theme === "Automático") media.addEventListener("change", updateTheme);
    document.documentElement.dataset.iconStyle = preferences.iconStyle.toLowerCase();
    document.documentElement.style.setProperty("--cyan", preferences.accent);
    return () => media.removeEventListener("change", updateTheme);
  }, [preferences.accent, preferences.iconStyle, preferences.theme]);
  const toggle = (key: "launchAtLogin" | "minimizeToTray" | "reminders") => setPreferences((current) => ({ ...current, [key]: !current[key] }));
  return <div className="screen-content settings-screen">
    <nav className="settings-tabs panel" aria-label="Seções das configurações">{(["Geral", "Notificações", "Aparência", "Privacidade", "Backup"] as const).map((item) => <button aria-current={tab === item ? "page" : undefined} className={tab === item ? "selected" : ""} key={item} onClick={() => setTab(item)} type="button">{item}</button>)}</nav>
    {tab === "Geral" && <div className="settings-grid">
      <div className="settings-column">
        <section className="panel settings-panel"><div className="panel-heading"><h2>PREFERÊNCIAS GERAIS</h2></div><SettingToggle icon={<Sun size={17} />} title="Iniciar com o sistema" description="Integração de inicialização automática ainda não está disponível." checked={preferences.launchAtLogin} disabled onChange={() => toggle("launchAtLogin")} /><SettingToggle icon={<Moon size={17} />} title="Minimizar para a bandeja" description="Integração com a bandeja ainda não está disponível." checked={preferences.minimizeToTray} disabled onChange={() => toggle("minimizeToTray")} /><label className="setting-select">Idioma da interface<select value="Português (Brasil)" onChange={() => undefined} disabled><option>Português (Brasil)</option></select></label><label className="setting-select">Fuso horário<select value="(UTC-03:00) Brasília" onChange={() => undefined} disabled><option>(UTC-03:00) Brasília</option></select></label><label className="setting-select">Formato de data<select value="DD/MM/AAAA" onChange={() => undefined} disabled><option>DD/MM/AAAA</option></select></label></section>
        <section className="panel settings-panel shortcuts-panel"><div className="panel-heading"><h2>ATALHOS</h2></div><Shortcut icon={<HomeIcon />} title="Abrir Dashboard" keys="Ctrl + 1" href="/" /><Shortcut icon={<CalendarDays size={16} />} title="Abrir Agenda" keys="Ctrl + 2" href="/agenda" /><Shortcut icon={<ListTodo size={16} />} title="Abrir Tarefas" keys="Ctrl + 3" href="/tarefas" /></section>
      </div>
      <div className="settings-column">
        <section className="panel settings-panel appearance-panel"><div className="panel-heading"><h2>TEMA E APARÊNCIA</h2></div><div className="appearance-row"><span>Tema</span><div className="choice-group">{(["Claro", "Escuro", "Automático"] as const).map((theme) => <button className={preferences.theme === theme ? "chosen" : ""} key={theme} onClick={() => setPreferences((current) => ({ ...current, theme }))} type="button">{theme}</button>)}</div></div><div className="appearance-row"><span>Cor principal</span><div className="color-choices">{accentColors.map((color) => <button aria-label={`Selecionar cor ${color}`} aria-pressed={preferences.accent === color} className={preferences.accent === color ? "chosen" : ""} key={color} onClick={() => setPreferences((current) => ({ ...current, accent: color }))} style={{ "--swatch": color } as React.CSSProperties} type="button" />)}</div></div><div className="appearance-row"><span>Ícones</span><div className="choice-group">{(["Modernos", "Clássicos"] as const).map((iconStyle) => <button className={preferences.iconStyle === iconStyle ? "chosen" : ""} key={iconStyle} onClick={() => setPreferences((current) => ({ ...current, iconStyle }))} type="button">{iconStyle}</button>)}</div></div></section>
        <section className="panel about-panel"><div className="panel-heading"><h2>SOBRE O TETELOSO</h2></div><div className="about-content"><img className="about-mascot" src="/assets/brand/brand-mascot-genie.svg" alt="Mascote teteloso" /><div><strong>Teteloso v{health.appVersion}</strong><small>Organize sua vida, seja mais produtivo!</small></div></div><div className="about-links"><a href="https://github.com/V1n1c1u0s/Teteloso#readme" target="_blank" rel="noreferrer">Documentação</a><a href="https://github.com/V1n1c1u0s/Teteloso" target="_blank" rel="noreferrer">GitHub</a></div><button className="secondary-action about-update-button" disabled title="Verificação de atualizações ainda não está disponível nesta versão.">VERIFICAR ATUALIZAÇÕES</button></section>
      </div>
    </div>}
    {tab === "Notificações" && <section className="panel settings-panel"><div className="panel-heading"><h2>PREFERÊNCIAS DE NOTIFICAÇÃO</h2></div><SettingToggle icon={<Bell size={17} />} title="Lembretes de tarefas" description="Lembretes nativos ainda não estão conectados." checked={preferences.reminders} disabled onChange={() => toggle("reminders")} /></section>}
    {tab === "Aparência" && <section className="panel settings-panel"><div className="panel-heading"><h2>TEMA E APARÊNCIA</h2></div><p className="settings-footnote">As opções selecionadas ficam salvas neste dispositivo.</p><div className="appearance-row"><span>Tema</span><div className="choice-group">{(["Claro", "Escuro", "Automático"] as const).map((theme) => <button className={preferences.theme === theme ? "chosen" : ""} key={theme} onClick={() => setPreferences((current) => ({ ...current, theme }))} type="button">{theme}</button>)}</div></div><div className="appearance-row"><span>Cor principal</span><div className="color-choices">{accentColors.map((color) => <button aria-label={`Selecionar cor ${color}`} aria-pressed={preferences.accent === color} className={preferences.accent === color ? "chosen" : ""} key={color} onClick={() => setPreferences((current) => ({ ...current, accent: color }))} style={{ "--swatch": color } as React.CSSProperties} type="button" />)}</div></div></section>}
    {tab === "Privacidade" && <section className="panel settings-panel"><div className="panel-heading"><h2>PRIVACIDADE</h2></div><p className="settings-footnote">Seus dados de tarefas permanecem no dispositivo e são armazenados no banco de dados local criptografado.</p><div className="about-health"><span>Banco de dados</span><strong className={health.databaseStatus === "available" ? "positive" : "negative"}>{health.databaseStatus === "available" ? "DISPONÍVEL" : "INDISPONÍVEL"}</strong></div></section>}
    {tab === "Backup" && <section className="panel settings-panel"><div className="panel-heading"><h2>BACKUP LOCAL</h2></div><div className="about-health"><span>Último backup</span><strong>{health.lastBackup ?? "Sem registro"}</strong></div><p className="settings-footnote">Os backups são gerenciados pelo aplicativo desktop.</p></section>}
  </div>;
}

function HomeIcon() { return <Home size={16} />; }

function SettingToggle({ icon, title, description, checked, onChange, disabled = false }: { icon: React.ReactNode; title: string; description: string; checked: boolean; onChange: () => void; disabled?: boolean }) {
  return <div className="setting-toggle-row"><span className="setting-icon">{icon}</span><span className="setting-toggle-copy"><strong>{title}</strong><small>{description}</small></span><button aria-label={`${title}: ${checked ? "ativado" : "desativado"}`} aria-pressed={checked} className={`toggle-switch ${checked ? "on" : ""}`} disabled={disabled} onClick={onChange} type="button"><i /></button></div>;
}

function Shortcut({ icon, title, keys, href }: { icon: React.ReactNode; title: string; keys: string; href: string }) {
  return <Link className="shortcut-row" href={href}><span>{icon}{title}</span><kbd>{keys}</kbd></Link>;
}

function SummaryTile({ icon, title, value, tone, sparkline }: { icon: React.ReactNode; title: string; value: string | number; tone: string; sparkline?: number[] }) {
  const maximum = Math.max(1, ...(sparkline ?? []));
  const line = sparkline?.map((point, index) => `${index * (100 / Math.max(1, sparkline.length - 1))},${30 - point / maximum * 25}`).join(" ") ?? "";
  return <article className={`summary-tile panel tone-${tone}`}><span className="summary-tile-icon">{icon}</span><div><small>{title}</small><strong>{value}</strong></div>{sparkline?.some((point) => point > 0) && <svg className="summary-sparkline" viewBox="0 0 100 32" aria-hidden="true"><polyline points={line} /></svg>}</article>;
}

function notificationTrend(notifications: NotificationDto[]): number[] {
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  const values = Array.from({ length: 7 }, () => 0);
  notifications.forEach(({ createdAt }) => {
    if (!createdAt) return;
    const created = new Date(createdAt);
    if (Number.isNaN(created.getTime())) return;
    created.setHours(0, 0, 0, 0);
    const offset = Math.round((today.getTime() - created.getTime()) / 86_400_000);
    if (offset >= 0 && offset < values.length) values[values.length - 1 - offset] += 1;
  });
  return values;
}

function sameDay(left: Date, right: Date) {
  return left.getFullYear() === right.getFullYear() && left.getMonth() === right.getMonth() && left.getDate() === right.getDate();
}

function eventColumnPositions(events: CalendarEventDto[]) {
  const positions = new Map<string, { column: number; count: number }>();
  const ordered = [...events].sort((left, right) => left.startsAt.localeCompare(right.startsAt));
  const groups: CalendarEventDto[][] = [];
  let group: CalendarEventDto[] = [];
  let groupEnd = Number.NEGATIVE_INFINITY;
  for (const event of ordered) {
    const start = new Date(event.startsAt).getTime();
    const end = new Date(event.endsAt).getTime();
    if (group.length && start >= groupEnd) {
      groups.push(group);
      group = [];
      groupEnd = Number.NEGATIVE_INFINITY;
    }
    group.push(event);
    groupEnd = Math.max(groupEnd, end);
  }
  if (group.length) groups.push(group);
  for (const overlaps of groups) {
    const columnEnds: number[] = [];
    const assigned: Array<{ event: CalendarEventDto; column: number }> = [];
    for (const event of overlaps) {
      const start = new Date(event.startsAt).getTime();
      let column = columnEnds.findIndex((end) => end <= start);
      if (column < 0) column = columnEnds.length;
      columnEnds[column] = new Date(event.endsAt).getTime();
      assigned.push({ event, column });
    }
    for (const item of assigned) positions.set(item.event.id, { column: item.column, count: columnEnds.length });
  }
  return positions;
}
