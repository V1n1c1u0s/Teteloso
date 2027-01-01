"use client";

import { useEffect, useMemo, useState, type FormEvent } from "react";
import Link from "next/link";
import {
  ArrowRight, Bell, BookOpen, CalendarDays, Check, CheckCheck, ChevronLeft, ChevronRight,
  CircleCheck, Clock3, Code2, Database, Dumbbell, FileBarChart2, Globe, HardDrive, Home,
  Info, LayoutGrid, ListTodo, Moon, Palette, Pencil, Plus, Settings, Shield, Star, Sun,
  Tag, Trash2, TrendingUp, Video, X,
} from "lucide-react";
import type { DashboardGateway } from "@/application/ports/dashboard-gateway";
import {
  BACKUP_PASSPHRASE_ERROR_MESSAGE,
  isValidBackupPassphrase,
} from "@/domain/backup-passphrase";
import type { BackupRecordDto, CalendarEventDto, CalendarEventInput, DashboardDto, NotificationDto } from "@/domain/dashboard-dto";
import {
  addHoursToLocalInput, computeAgendaHourBounds, defaultEventSlot,
  formatDayMonth as formatDayMonthDate, formatFullDateTimePtBr,
  formatNotificationDateTime, formatTimeHm, parseAppDateTime,
  sameCalendarDay, toDateTimeLocalValue,
} from "@/domain/date-time";
import { accentColors, defaultPreferences, parseLocalPreferences } from "@/domain/local-preferences";
import { extractTauriErrorMessage, openExternalUrl } from "@/infrastructure/tauri-dashboard-gateway";
import { useAppData } from "@/presentation/components/app-data-provider";
import type { ScreenName } from "@/presentation/components/app-shell";
import { ConfirmDialog } from "@/presentation/components/confirm-dialog";
import { DateTimeFields } from "@/presentation/components/date-time-fields";

const eventColors: Record<string, string> = { Trabalho: "#0b9cf5", Estudo: "#00d7b7", Saúde: "#9e54ff" };
const eventColor = (category: string) => eventColors[category] ?? "#00c8df";

function capitalize(value: string): string {
  return value ? `${value.charAt(0).toLocaleUpperCase("pt-BR")}${value.slice(1)}` : value;
}

function formatMonthYear(date: Date): string {
  return `${capitalize(date.toLocaleDateString("pt-BR", { month: "long" }))} ${date.getFullYear()}`;
}

function formatDayMonth(isoDate: string): string {
  const parts = isoDate.split("-");
  return parts.length >= 3 ? `${parts[2].slice(0, 2)}/${parts[1]}` : isoDate;
}

function formatShortWeekday(date: Date): string {
  return capitalize(date.toLocaleDateString("pt-BR", { weekday: "short" }).replace(/\.$/, ""));
}

function formatDateDayMonth(date: Date): string {
  return formatDayMonthDate(date);
}

function formatRelativeTime(isoValue: string | null | undefined, compact = false): string {
  return formatNotificationDateTime(isoValue, new Date(), compact);
}

function EventCategoryIcon({ category, size = 16 }: { category: string; size?: number }) {
  if (category === "Trabalho") return <Video size={size} />;
  if (category === "Estudo") return <BookOpen size={size} />;
  if (category === "Saúde") return <Dumbbell size={size} />;
  return <CalendarDays size={size} />;
}

function notificationVisual(item: NotificationDto): { label: string; tone: "error" | "event" | "success" | "info" | "tip"; icon: React.ReactNode } {
  if (item.severity === "error") return { label: "Urgente", tone: "error", icon: <span className="bang-glyph">!</span> };
  if (item.category === "Agenda") return { label: "Evento", tone: "event", icon: <CalendarDays size={16} /> };
  if (item.severity === "success") return { label: "Tarefa", tone: "success", icon: <Check size={17} strokeWidth={2.4} /> };
  if (item.title.toLocaleLowerCase("pt-BR").includes("bem-vindo")) return { label: "Dica", tone: "tip", icon: <Star size={16} fill="currentColor" /> };
  return { label: item.category || "Sistema", tone: "info", icon: <Info size={16} /> };
}

type SecondaryScreen = Exclude<ScreenName, "Dashboard" | "Tarefas">;

export function SecondaryScreenPage({ screen }: { screen: SecondaryScreen }) {
  const { gateway, dashboard: data, loading, loadError: error, setLoadError: setError, refreshDashboard, reloadDashboard } = useAppData();

  if (loading && !data) return <div className="workspace-loading-state">Carregando…</div>;
  if (!data) return <div className="workspace-loading-state error-state"><p role="alert">{error}</p><button onClick={() => void reloadDashboard("Não foi possível carregar os dados desta tela.")} type="button">Tentar novamente</button></div>;

  return (
    <>
      {error && <div className="load-error" role="alert">{error} <button onClick={() => void reloadDashboard("Não foi possível carregar os dados desta tela.")} type="button">Tentar novamente</button></div>}
      {screen === "Agenda" && <AgendaScreen
        events={data.events}
        onCreate={async (input) => { const event = await gateway.createCalendarEvent(input); await refreshDashboard(); return event; }}
        onUpdate={async (eventId, input) => { const event = await gateway.updateCalendarEvent(eventId, input); await refreshDashboard(); return event; }}
        onDelete={async (eventId) => { await gateway.deleteCalendarEvent(eventId); await refreshDashboard(); }}
      />}
      {screen === "Notificações" && <NotificationsScreen notifications={data.notifications} onDelete={async (id) => {
        await gateway.deleteNotification(id);
        await refreshDashboard();
      }} onMarkOne={async (id) => {
        try {
          await gateway.markNotificationRead(id);
          await refreshDashboard();
        } catch {
          setError("Não foi possível atualizar a notificação. Tente novamente.");
        }
      }} onMarkAll={async () => {
        try {
          await gateway.markAllNotificationsRead();
          await refreshDashboard();
        } catch {
          setError("Não foi possível atualizar as notificações. Tente novamente.");
        }
      }} />}
      {screen === "Relatórios" && <ReportsScreen data={data} />}
      {screen === "Configurações" && <SettingsScreen health={data.systemHealth} gateway={gateway} onNotificationsChanged={async () => { await refreshDashboard(); }} />}
    </>
  );
}

function AgendaScreen({ events, onCreate, onUpdate, onDelete }: { events: CalendarEventDto[]; onCreate: (input: CalendarEventInput) => Promise<CalendarEventDto>; onUpdate: (id: string, input: CalendarEventInput) => Promise<CalendarEventDto>; onDelete: (id: string) => Promise<void> }) {
  const [date, setDate] = useState(() => new Date());
  const [clockNow, setClockNow] = useState(() => new Date());
  const [view, setView] = useState<"Semana" | "Dia" | "Mês">("Semana");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [dialogEvent, setDialogEvent] = useState<CalendarEventDto | null | undefined>(undefined);
  const [deleteTarget, setDeleteTarget] = useState<CalendarEventDto | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const start = new Date(date);
  start.setDate(date.getDate() - ((date.getDay() + 6) % 7));
  const weekDays = Array.from({ length: 7 }, (_, index) => { const day = new Date(start); day.setDate(start.getDate() + index); return day; });
  const days = view === "Dia" ? [new Date(date)] : weekDays;
  const scheduled = events.filter((event) => parseAppDateTime(event.startsAt) !== null);
  const weekEvents = scheduled.filter((event) => {
    const starts = parseAppDateTime(event.startsAt);
    return starts !== null && weekDays.some((day) => sameDay(day, starts));
  });
  const monthStart = new Date(date.getFullYear(), date.getMonth(), 1);
  const monthDays = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
  const monthOffset = monthStart.getDay();
  const monthCells = Array.from({ length: Math.ceil((monthOffset + monthDays) / 7) * 7 }, (_, index) => index - monthOffset + 1);
  const displayedEvents = view === "Semana" ? weekEvents : view === "Dia"
    ? scheduled.filter((event) => { const starts = parseAppDateTime(event.startsAt); return starts !== null && sameDay(starts, date); })
    : scheduled.filter((event) => { const starts = parseAppDateTime(event.startsAt); return starts !== null && starts.getFullYear() === date.getFullYear() && starts.getMonth() === date.getMonth(); });
  const selectedEvent = scheduled.find((event) => event.id === selectedId) ?? displayedEvents.find((event) => { const starts = parseAppDateTime(event.startsAt); return starts !== null && sameDay(starts, date); }) ?? displayedEvents[0] ?? null;
  const changePeriod = (direction: number) => {
    const next = new Date(date);
    next.setDate(next.getDate() + direction * (view === "Semana" ? 7 : view === "Dia" ? 1 : monthDays));
    setDate(next);
  };
  const monthTitle = formatMonthYear(date);
  const weekRangeLabel = `${weekDays[0].getDate()} – ${weekDays[6].getDate()} de ${capitalize(date.toLocaleDateString("pt-BR", { month: "long" }))}, ${date.getFullYear()}`;
  const { startHour, endHour, hours } = computeAgendaHourBounds(displayedEvents);
  const totalGridMinutes = (endHour - startHour) * 60;
  const gridSegments = Math.max(1, hours.length - 1);
  useEffect(() => {
    const timer = window.setInterval(() => setClockNow(new Date()), 30_000);
    return () => window.clearInterval(timer);
  }, []);
  const currentMinute = clockNow.getHours() * 60 + clockNow.getMinutes();
  const currentTimePosition = ((currentMinute - startHour * 60) / totalGridMinutes) * 100;
  const showCurrentTime = view !== "Mês" && days.some((day) => sameDay(day, clockNow)) && currentTimePosition >= 0 && currentTimePosition <= 100;
  const confirmRemoveEvent = async () => {
    if (!deleteTarget) return;
    setDeleting(true);
    try {
      await onDelete(deleteTarget.id);
      setDeleteTarget(null);
      setSelectedId(null);
      setActionError(null);
    } catch {
      setActionError("Não foi possível excluir o evento. Tente novamente.");
    } finally {
      setDeleting(false);
    }
  };

  return <div className="screen-content agenda-reference-screen">
    {actionError && <div className="load-error" role="alert">{actionError}</div>}
    <div className="agenda-toolbar panel">
      <div className="screen-tabs">
        {(["Semana", "Dia", "Mês"] as const).map((item) => (
          <button className={view === item ? "selected" : ""} key={item} onClick={() => setView(item)} type="button">
            {item === "Mês" ? <LayoutGrid size={14} /> : <CalendarDays size={14} />}
            {item}
          </button>
        ))}
      </div>
      <div className="period-control">
        <button aria-label="Período anterior" onClick={() => changePeriod(-1)} type="button"><ChevronLeft size={16} /></button>
        <strong>{view === "Dia" ? capitalize(date.toLocaleDateString("pt-BR", { dateStyle: "full" })) : view === "Semana" ? weekRangeLabel : monthTitle}</strong>
        <button aria-label="Próximo período" onClick={() => changePeriod(1)} type="button"><ChevronRight size={16} /></button>
      </div>
      <button className="primary-action" onClick={() => setDialogEvent(null)} type="button"><Plus size={16} /> Novo Evento</button>
    </div>
    <div className="agenda-reference-main">
      <section className="week-calendar panel" aria-label={view === "Mês" ? "Agenda mensal" : view === "Dia" ? "Agenda diária" : "Agenda semanal"}>
        {view === "Mês" ? <div className="agenda-month-view"><div className="agenda-month-weekdays">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span key={day}>{day}</span>)}</div><div className="agenda-month-grid">{monthCells.map((day, index) => {
          const valid = day > 0 && day <= monthDays;
          const cellDate = new Date(date.getFullYear(), date.getMonth(), day);
          const dayEvents = valid ? scheduled.filter((event) => { const starts = parseAppDateTime(event.startsAt); return starts !== null && sameDay(starts, cellDate); }) : [];
          return <button className={`${valid ? "" : "muted"} ${valid && sameDay(cellDate, date) ? "selected" : ""}`} disabled={!valid} key={index} onClick={() => { setDate(cellDate); setView("Dia"); }} type="button"><strong>{valid ? day : day < 1 ? new Date(date.getFullYear(), date.getMonth(), 0).getDate() + day : day - monthDays}</strong>{dayEvents.slice(0, 2).map((event) => <span key={event.id}>{event.title}</span>)}</button>;
        })}</div></div> : <><div className="week-grid-header" style={{ gridTemplateColumns: `64px repeat(${days.length}, minmax(0, 1fr))` }}><span />{days.map((day) => <button className={sameDay(day, date) ? "selected" : ""} key={day.toISOString()} onClick={() => { setDate(day); setView("Dia"); }} type="button"><span>{formatShortWeekday(day)}</span><strong>{formatDateDayMonth(day)}</strong></button>)}</div>
        <div className="week-grid-body" style={{ "--grid-segments": gridSegments } as React.CSSProperties}><div className="week-time-axis">{hours.map((hour, index) => {
          const collides = showCurrentTime && Math.abs(currentMinute - hour * 60) < 42;
          const topPct = (index / gridSegments) * 100;
          return <span className={collides ? "axis-masked" : ""} key={hour} style={{ top: `${topPct}%` }}>{String(hour).padStart(2, "0")}:00</span>;
        })}</div><div className="week-day-columns" style={{ gridTemplateColumns: `repeat(${days.length}, minmax(0, 1fr))` }}>{days.map((day) => {
          const dayEvents = displayedEvents.filter((event) => { const starts = parseAppDateTime(event.startsAt); return starts !== null && sameDay(starts, day); });
          const positions = eventColumnPositions(dayEvents);
          return <div className={`week-day-column ${sameDay(day, date) ? "current" : ""}`} key={day.toISOString()}>{dayEvents.map((event) => {
            const due = parseAppDateTime(event.startsAt);
            const end = parseAppDateTime(event.endsAt);
            if (!due || !end) return null;
            const minute = due.getHours() * 60 + due.getMinutes();
            const durationMinutes = Math.max(30, (end.getTime() - due.getTime()) / 60_000);
            const rawTop = ((minute - startHour * 60) / totalGridMinutes) * 100;
            const rawHeight = (durationMinutes / totalGridMinutes) * 100;
            const top = Math.max(0, Math.min(94, rawTop));
            const height = Math.max(8, Math.min(100 - top, rawHeight));
            const position = positions.get(event.id) ?? { column: 0, count: 1 };
            const width = 100 / position.count;
            const timeLabel = `${formatTimeHm(due)}–${formatTimeHm(end)}`;
            return <button className={`week-event ${selectedEvent?.id === event.id ? "selected" : ""}`} key={event.id} title={`${event.title} (${timeLabel})`} onClick={() => setSelectedId(event.id)} style={{ top: `${top}%`, height: `${height}%`, left: `calc(${position.column * width}% + 4px)`, width: `calc(${width}% - 8px)`, right: "auto", "--event-color": eventColor(event.category) } as React.CSSProperties} type="button">
              <span className="week-event-icon"><EventCategoryIcon category={event.category} size={14} /></span>
              <span className="week-event-copy"><strong>{event.title}</strong><small>{formatTimeHm(due)}</small></span>
            </button>;
          })}</div>;
        })}</div>{showCurrentTime && <div className="agenda-current-time" style={{ top: `${currentTimePosition}%` }}><span>{formatTimeHm(clockNow)}</span><i /></div>}</div></>}
        {!displayedEvents.length && <div className="agenda-grid-empty">Nenhum evento neste período.</div>}
      </section>
      <aside className="event-detail panel">
        <div className="panel-heading"><h2>Detalhes do Evento</h2><button aria-label="Limpar seleção" onClick={() => setSelectedId(null)} type="button"><X size={16} /></button></div>
        {selectedEvent ? (() => {
          const selectedStart = parseAppDateTime(selectedEvent.startsAt);
          const selectedEnd = parseAppDateTime(selectedEvent.endsAt);
          return <>
          <div className="event-detail-title">
            <span className="event-category-icon" style={{ color: eventColor(selectedEvent.category) }}><EventCategoryIcon category={selectedEvent.category} size={22} /></span>
            <h3>{selectedEvent.title}</h3>
          </div>
          <p className="event-detail-date"><CalendarDays size={15} />{selectedStart ? `${capitalize(selectedStart.toLocaleDateString("pt-BR", { weekday: "long" }))}, ${selectedStart.toLocaleDateString("pt-BR")}` : selectedEvent.startsAt}</p>
          <p className="event-detail-date"><Clock3 size={15} />{selectedStart && selectedEnd ? `${formatTimeHm(selectedStart)} – ${formatTimeHm(selectedEnd)}` : `${selectedEvent.startsAt} – ${selectedEvent.endsAt}`}</p>
          <span className="event-category-tag" style={{ color: eventColor(selectedEvent.category), borderColor: eventColor(selectedEvent.category) }}>{selectedEvent.category}</span>
          <p className="event-description">{selectedEvent.description || "Sem descrição para este evento."}</p>
          <div className="event-reminder-line"><Bell size={15} /> Lembrete <strong>{selectedEvent.reminderMinutes === null ? "Desativado" : `${selectedEvent.reminderMinutes} min antes`}</strong></div>
          <div className="event-detail-actions">
            <button className="secondary-action" onClick={() => setDialogEvent(selectedEvent)} type="button"><Pencil size={14} /> Editar Evento</button>
            <button className="danger-action" onClick={() => setDeleteTarget(selectedEvent)} type="button"><Trash2 size={14} /> Excluir</button>
          </div>
        </>;
        })() : <div className="screen-empty"><CalendarDays size={22} /><strong>Selecione um evento</strong><span>Os eventos da agenda aparecem aqui.</span></div>}
      </aside>
    </div>
    <div className="agenda-reference-bottom">
      <section className="panel upcoming-events">
        <div className="panel-heading"><h2>Próximos Eventos</h2><button className="panel-link" onClick={() => setView("Semana")} type="button">Ver todos <ArrowRight size={13} /></button></div>
        {displayedEvents.length ? [...displayedEvents].sort((a, b) => a.startsAt.localeCompare(b.startsAt)).slice(0, 3).map((event) => {
          const starts = parseAppDateTime(event.startsAt);
          const ends = parseAppDateTime(event.endsAt);
          const timeText = starts && ends
            ? sameDay(starts, clockNow)
              ? `Hoje, ${formatTimeHm(starts)} – ${formatTimeHm(ends)}`
              : `${formatShortWeekday(starts)}, ${formatDateDayMonth(starts)} – ${formatTimeHm(starts)}`
            : event.startsAt;
          return (
            <button className="upcoming-event-row" key={event.id} onClick={() => setSelectedId(event.id)} type="button">
              <i style={{ background: eventColor(event.category) }} />
              <span className="upcoming-event-icon" style={{ color: eventColor(event.category) }}><EventCategoryIcon category={event.category} size={16} /></span>
              <strong>{event.title}</strong>
              <time>{timeText}</time>
              <span className="upcoming-event-badge" style={{ color: eventColor(event.category), borderColor: eventColor(event.category) }}>{event.category}</span>
            </button>
          );
        }) : <div className="screen-empty compact"><strong>Nenhum evento neste período</strong><span>Crie um evento para vê-lo na agenda.</span></div>}
      </section>
      <section className="panel mini-agenda-calendar">
        <div className="panel-heading">
          <button aria-label="Mês anterior" onClick={() => setDate(new Date(date.getFullYear(), date.getMonth() - 1, 1))} type="button"><ChevronLeft size={16} /></button>
          <h2>{monthTitle}</h2>
          <button aria-label="Próximo mês" onClick={() => setDate(new Date(date.getFullYear(), date.getMonth() + 1, 1))} type="button"><ChevronRight size={16} /></button>
        </div>
        <div className="mini-calendar-grid">{["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"].map((day) => <span className="weekday" key={day}>{day}</span>)}{monthCells.map((day, index) => <button className={`${day < 1 || day > monthDays ? "muted" : ""} ${day === date.getDate() ? "selected" : ""}`} disabled={day < 1 || day > monthDays} key={index} onClick={() => setDate(new Date(date.getFullYear(), date.getMonth(), day))} type="button">{day < 1 ? new Date(date.getFullYear(), date.getMonth(), 0).getDate() + day : day > monthDays ? day - monthDays : day}</button>)}</div>
      </section>
    </div>
    {dialogEvent !== undefined && <CalendarEventDialog defaultDate={date} event={dialogEvent} onClose={() => setDialogEvent(undefined)} onSubmit={async (input) => {
      const result = dialogEvent ? await onUpdate(dialogEvent.id, input) : await onCreate(input);
      const savedStart = parseAppDateTime(result.startsAt);
      if (savedStart) setDate(savedStart);
      setSelectedId(result.id);
      setDialogEvent(undefined);
    }} />}
    {deleteTarget && (
      <ConfirmDialog
        title="Excluir evento?"
        description={`O evento “${deleteTarget.title}” será removido permanentemente da agenda.`}
        confirmLabel="Excluir evento"
        busy={deleting}
        onCancel={() => setDeleteTarget(null)}
        onConfirm={() => void confirmRemoveEvent()}
      />
    )}
  </div>;
}

function CalendarEventDialog({ defaultDate, event, onClose, onSubmit }: { defaultDate: Date; event: CalendarEventDto | null; onClose: () => void; onSubmit: (input: CalendarEventInput) => Promise<void> }) {
  const initialSlot = useMemo(() => defaultEventSlot(defaultDate), [defaultDate]);
  const [title, setTitle] = useState(event?.title ?? "");
  const [category, setCategory] = useState(event?.category ?? "");
  const [description, setDescription] = useState(event?.description ?? "");
  const [startsAt, setStartsAt] = useState(event ? toDateTimeLocalValue(event.startsAt) : initialSlot.startsAt);
  const [endsAt, setEndsAt] = useState(event ? toDateTimeLocalValue(event.endsAt) : initialSlot.endsAt);
  const [reminder, setReminder] = useState(event?.reminderMinutes?.toString() ?? "30");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const handleStartChange = (nextStart: string) => {
    setStartsAt(nextStart);
    const parsedStart = parseAppDateTime(nextStart);
    const parsedEnd = parseAppDateTime(endsAt);
    if (parsedStart && (!parsedEnd || parsedEnd.getTime() <= parsedStart.getTime())) {
      setEndsAt(addHoursToLocalInput(nextStart, 1));
    }
  };

  const submit = async (formEvent: FormEvent<HTMLFormElement>) => {
    formEvent.preventDefault();
    const parsedStart = parseAppDateTime(startsAt);
    const parsedEnd = parseAppDateTime(endsAt);
    if (!parsedStart || !parsedEnd) return setError("Informe datas e horários de início e término válidos.");
    if (parsedEnd.getTime() <= parsedStart.getTime()) return setError("O horário de término deve ser posterior ao início.");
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
  return <div className="task-dialog-overlay" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget && !saving) onClose(); }}><section className="task-dialog panel" role="dialog" aria-modal="true" aria-labelledby="calendar-event-dialog-title"><div className="task-dialog-heading"><div><span className="eyebrow">AGENDA</span><h2 id="calendar-event-dialog-title">{event ? "Editar evento" : "Novo evento"}</h2></div><button onClick={onClose} disabled={saving} aria-label="Fechar formulário" type="button"><X size={18} /></button></div><form onSubmit={(formEvent) => void submit(formEvent)} noValidate><label>Título <span aria-hidden="true">*</span><input autoFocus maxLength={120} required value={title} onChange={(inputEvent) => setTitle(inputEvent.target.value)} placeholder="Ex.: Reunião do projeto" /></label><label>Categoria <span aria-hidden="true">*</span><input maxLength={60} required value={category} onChange={(inputEvent) => setCategory(inputEvent.target.value)} placeholder="Ex.: Trabalho" /></label><label>Descrição <small>(opcional)</small><textarea maxLength={1000} value={description} onChange={(inputEvent) => setDescription(inputEvent.target.value)} placeholder="Detalhes do evento" /></label><DateTimeFields idPrefix="event-starts" label="Início" value={startsAt} required onChange={handleStartChange} /><DateTimeFields idPrefix="event-ends" label="Término" value={endsAt} required onChange={setEndsAt} /><label>Lembrete<select value={reminder} onChange={(inputEvent) => setReminder(inputEvent.target.value)}><option value="none">Sem lembrete</option><option value="0">No horário</option><option value="15">15 min antes</option><option value="30">30 min antes</option><option value="60">1 hora antes</option><option value="1440">1 dia antes</option></select></label>{error && <p className="form-error" role="alert">{error}</p>}<div className="task-dialog-actions"><button className="secondary-action" disabled={saving} onClick={onClose} type="button">Cancelar</button><button className="primary-action" disabled={saving} type="submit">{saving ? "Salvando…" : event ? "SALVAR ALTERAÇÕES" : "CRIAR EVENTO"}</button></div></form></section></div>;
}

function NotificationsScreen({ notifications, onMarkAll, onMarkOne, onDelete }: { notifications: NotificationDto[]; onMarkAll: () => Promise<void>; onMarkOne: (id: string) => Promise<void>; onDelete: (id: string) => Promise<void> }) {
  const [filter, setFilter] = useState<"Todas" | "Não Lidas" | "Lidas" | "Urgentes">("Todas");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [sortOrder, setSortOrder] = useState<"recent" | "oldest">("recent");
  const [deleteTarget, setDeleteTarget] = useState<NotificationDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const unread = notifications.filter((item) => !item.isRead).length;
  const urgentCount = notifications.filter((item) => item.severity === "error").length;
  const visible = notifications.filter((item) => {
    const matchesFilter = filter === "Todas" || (filter === "Não Lidas" ? !item.isRead : filter === "Lidas" ? item.isRead : item.severity === "error");
    return matchesFilter;
  }).sort((left, right) => {
    const leftTs = parseAppDateTime(left.createdAt)?.getTime() ?? 0;
    const rightTs = parseAppDateTime(right.createdAt)?.getTime() ?? 0;
    const compared = leftTs - rightTs;
    return sortOrder === "recent" ? -compared : compared;
  });
  const selected = visible.find((item) => item.id === selectedId) ?? visible[0] ?? null;
  const markRead = async (notificationId?: string) => { setBusy(true); try { if (notificationId) await onMarkOne(notificationId); else await onMarkAll(); } finally { setBusy(false); } };
  const deleteOne = async (id: string) => {
    setBusy(true);
    setActionError(null);
    try { await onDelete(id); setSelectedId(null); } catch { setActionError("Não foi possível excluir a notificação. Tente novamente."); } finally { setBusy(false); }
  };
  return <div className="screen-content notifications-page-screen">
    {actionError && <div className="load-error" role="alert">{actionError}</div>}
    <section className="notification-summary-grid">
      <SummaryTile icon={<Bell />} title="Total de Notificações" value={notifications.length} tone="blue" sparkline={notificationTrend(notifications)} />
      <SummaryTile icon={<span className="unread-tile-dot" />} title="Não Lidas" value={unread} tone="cyan" sparkline={notificationTrend(notifications.filter(({ isRead }) => !isRead))} />
      <SummaryTile icon={<CircleCheck />} title="Lidas" value={notifications.length - unread} tone="green" sparkline={notificationTrend(notifications.filter(({ isRead }) => isRead))} />
      <SummaryTile icon={<Clock3 />} title="Urgente" value={urgentCount} tone="purple" sparkline={notificationTrend(notifications.filter(({ severity }) => severity === "error"))} />
    </section>
    <div className="notification-screen-layout">
      <section className="panel notification-screen-panel">
        <div className="notification-toolbar">
          <div className="notification-filter-pills">
            {(["Todas", "Não Lidas", "Lidas", "Urgentes"] as const).map((item) => {
              const count = item === "Todas" ? notifications.length : item === "Lidas" ? notifications.length - unread : item === "Urgentes" ? urgentCount : unread;
              return <button className={filter === item ? "selected" : ""} key={item} onClick={() => setFilter(item)} type="button">{item} ({count})</button>;
            })}
          </div>
          <div className="notification-list-controls">
            <select aria-label="Ordenar notificações" className="notification-sort-select" value={sortOrder} onChange={(event) => setSortOrder(event.target.value as "recent" | "oldest")}>
              <option value="recent">Mais recentes</option>
              <option value="oldest">Mais antigas</option>
            </select>
            <button className="mark-read" disabled={!unread || busy} onClick={() => void markRead()} type="button"><CheckCheck size={14} /> Marcar todas</button>
          </div>
        </div>
        {visible.length ? <div className="full-notification-list">{visible.map((item) => <NotificationRow item={item} key={item.id} selected={selected?.id === item.id} onSelect={() => setSelectedId(item.id)} />)}</div> : <div className="screen-empty"><Bell size={22} /><strong>Nenhuma notificação {filter === "Todas" ? "por enquanto" : filter.toLocaleLowerCase("pt-BR")}</strong><span>Novos avisos aparecerão aqui.</span></div>}
      </section>
      <aside className="panel notification-detail-panel">
        <div className="panel-heading"><h2>Detalhes da Notificação</h2><button aria-label="Limpar seleção" onClick={() => setSelectedId(null)} type="button"><X size={16} /></button></div>
        {selected ? <NotificationDetails item={selected} busy={busy} onMarkRead={() => void markRead(selected.id)} onDelete={() => setDeleteTarget(selected)} /> : <div className="screen-empty"><Bell size={22} /><strong>Selecione uma notificação</strong><span>Os detalhes aparecerão aqui.</span></div>}
      </aside>
    </div>
    {deleteTarget && (
      <ConfirmDialog
        title="Excluir notificação?"
        description={`A notificação “${deleteTarget.title}” será removida permanentemente.`}
        confirmLabel="Excluir notificação"
        busy={busy}
        onCancel={() => setDeleteTarget(null)}
        onConfirm={() => {
          const id = deleteTarget.id;
          setDeleteTarget(null);
          void deleteOne(id);
        }}
      />
    )}
  </div>;
}

function NotificationRow({ item, selected, onSelect }: { item: NotificationDto; selected: boolean; onSelect: () => void }) {
  const visual = notificationVisual(item);
  const time = formatRelativeTime(item.createdAt, true) || "—";
  return (
    <button aria-pressed={selected} className={`full-notification ${item.isRead ? "read" : "unread"} ${selected ? "selected" : ""}`} onClick={onSelect} type="button">
      <span className={`notification-symbol tone-${visual.tone}`}>{visual.icon}</span>
      <span className="full-notification-copy">
        <strong>{item.title}</strong>
        <span className="notification-message">{item.message}</span>
      </span>
      <span className={`notification-tag tone-${visual.tone}`}>{visual.label}</span>
      <time className="notification-time">{time}</time>
      <i className={`unread-indicator ${item.isRead ? "is-read" : ""}`} aria-hidden="true" title={item.isRead ? "Lida" : "Não lida"} />
    </button>
  );
}

function NotificationDetails({ item, busy, onMarkRead, onDelete }: { item: NotificationDto; busy: boolean; onMarkRead: () => void; onDelete: () => void }) {
  const visual = notificationVisual(item);
  return <>
    <div className="notification-detail-header">
      <div className={`notification-detail-icon tone-${visual.tone}`}>{visual.icon}</div>
      <div className="notification-detail-heading">
        <h3>{item.title}</h3>
        <span className={`notification-tag tone-${visual.tone}`}>{visual.label}</span>
      </div>
    </div>
    <p className="notification-detail-message">{item.message}</p>
    <div className="notification-detail-meta">
      <span><CalendarDays size={15} />Data: {formatFullDateTimePtBr(item.createdAt)}</span>
      <span><Tag size={15} />Categoria: {item.category}</span>
    </div>
    <div className="notification-detail-actions">
      <button className="secondary-action" disabled={busy || item.isRead} onClick={onMarkRead} type="button"><Check size={15} /> {item.isRead ? "Já lida" : "Marcar como lida"}</button>
      <button className="danger-action" disabled={busy} onClick={() => void onDelete()} type="button"><Trash2 size={15} /> Excluir</button>
    </div>
  </>;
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
    .filter((item) => {
      const parsed = parseAppDateTime(item.createdAt);
      return !parsed || parsed.getTime() >= cutoff;
    })
    .sort((left, right) => (right.createdAt ?? "").localeCompare(left.createdAt ?? "")).slice(0, 4);
  const tabIcons = { Produtividade: TrendingUp, Tarefas: ListTodo, Agenda: CalendarDays, Tempo: Clock3 };

  return <div className="screen-content reports-page-screen">
    <div className="report-toolbar">
      <div className="report-tabs screen-tabs">
        {(["Produtividade", "Tarefas", "Agenda", "Tempo"] as const).map((item) => {
          const Icon = tabIcons[item];
          return <button className={tab === item ? "selected" : ""} key={item} onClick={() => setTab(item)} type="button"><Icon size={14} />{item}</button>;
        })}
      </div>
      <select aria-label="Período do relatório" value={period} onChange={(event) => setPeriod(event.target.value as "7" | "30" | "all")}>
        <option value="30">Últimos 30 dias</option>
        <option value="7">Últimos 7 dias</option>
        <option value="all">Todo o período</option>
      </select>
    </div>
    {tab !== "Tempo" && (
      <section className="report-summary-grid">
        <SummaryTile icon={<CircleCheck />} title="Taxa de Conclusão" value={`${data.completionRate.toFixed(0)}%`} tone="green" />
        <SummaryTile icon={<ListTodo />} title="Tarefas Realizadas" value={data.completedTasks} tone="blue" />
        <SummaryTile icon={tab === "Agenda" ? <CalendarDays /> : <Clock3 />} title={tab === "Agenda" ? "Eventos Agendados" : "Tempo Focado"} value={tab === "Agenda" ? data.events.length : "—"} tone="cyan" />
      </section>
    )}
    {tab === "Produtividade" && <div className="report-grid reference-report-grid">
      <section className="panel report-panel report-trend-panel">
        <div className="panel-heading"><h2>Produtividade ao Longo do Tempo</h2>{!history.length && <span className="muted-copy">Sem histórico</span>}</div>
        <HistoryTrendChart points={history} />
        <div className="report-history-note"><Database size={14} /> {history.length ? "Distribuição real das atualizações registradas por dia." : "Tendências serão exibidas quando o histórico de tarefas estiver disponível."}</div>
      </section>
      <section className="panel report-panel category-donut-panel">
        <div className="panel-heading"><h2>Distribuição por Categoria</h2></div>
        {categories.length ? (
          <div className="report-category-body">
            <div className="report-donut" style={{ background: categoryGradient }}><div><strong>{total}</strong><span>Total</span></div></div>
            <ul className="category-legend">{categories.map((category, index) => <li key={category.name}><i style={{ background: category.color || ["#078ef4", "#00d3b7", "#8c64ff", "#f6bd49"][index % 4] }} /><span>{category.name}</span><strong>{total ? Math.round(category.count / total * 100) : 0}%</strong></li>)}</ul>
          </div>
        ) : <div className="screen-empty compact"><FileBarChart2 size={21} /><strong>Ainda não há categorias</strong><span>As categorias das tarefas aparecerão aqui.</span></div>}
      </section>
    </div>}
    {tab === "Tarefas" && <TaskReportPanel data={data} />}
    {tab === "Agenda" && <EventReportPanel events={data.events} />}
    {tab === "Tempo" && <section className="panel report-no-time"><Clock3 size={24} /><h2>SEM REGISTROS DE TEMPO</h2><p>O acompanhamento de tempo focado ainda não está disponível. Não há horas estimadas ou inventadas neste relatório.</p></section>}
    {tab === "Produtividade" && (
      <section className="panel report-activity-panel">
        <div className="panel-heading"><h2>Atividades Recentes</h2><Link className="panel-link" href="/notificacoes">Ver notificações <ArrowRight size={13} /></Link></div>
        {activity.length ? (
          <div className="report-activity-list">
            {activity.map((item) => (
              <div className="report-activity-row" key={item.id}>
                <span className={`activity-icon severity-${item.severity}`}>
                  {item.severity === "success" ? <CircleCheck size={16} /> : item.category === "Agenda" ? <CalendarDays size={16} /> : item.severity === "warning" || item.severity === "error" ? <Clock3 size={16} /> : <Bell size={16} />}
                </span>
                <span><strong>{item.title}</strong><small>{item.message}</small></span>
                <time>{formatRelativeTime(item.createdAt)}</time>
              </div>
            ))}
          </div>
        ) : <div className="screen-empty compact"><strong>Sem atividade recente</strong><span>As notificações reais aparecerão aqui.</span></div>}
      </section>
    )}
  </div>;
}

function TaskReportPanel({ data }: { data: DashboardDto }) {
  const totals = [
    ["Pendentes", data.tasks.filter((task) => task.status === "not_started").length, "#168ff0"],
    ["Em andamento", data.inProgressTasks, "#00d7c0"],
    ["Concluídas", data.completedTasks, "#00d7a5"],
    ["Atrasadas", data.overdueTasks, "#ff465a"],
  ] as const;
  return <section className="panel report-status-panel"><div className="panel-heading"><h2>STATUS DAS TAREFAS</h2><span>{data.totalTasks} tarefas</span></div>{totals.map(([label, count, color]) => <div className="report-status-row" key={label}><span><i style={{ background: color }} />{label}</span><div className="report-track"><i style={{ width: `${data.totalTasks ? count / data.totalTasks * 100 : 0}%`, background: color }} /></div><strong>{count}</strong></div>)}<Link className="panel-footer-link" href="/tarefas">Abrir Tarefas <ArrowRight size={13} /></Link></section>;
}

function EventReportPanel({ events }: { events: CalendarEventDto[] }) {
  const sorted = [...events].sort((left, right) => left.startsAt.localeCompare(right.startsAt));
  return <section className="panel report-status-panel"><div className="panel-heading"><h2>EVENTOS NA AGENDA</h2><span>{events.length} eventos</span></div>{events.length > 0 ? <div className="report-event-list">{sorted.slice(0, 8).map((event) => <div className="report-event-row" key={event.id}><CalendarDays size={16} /><span><strong>{event.title}</strong><small>{event.category}</small></span><time>{formatFullDateTimePtBr(event.startsAt)}</time></div>)}</div> : <div className="screen-empty compact"><strong>Nenhum evento registrado</strong><span>Crie eventos pela Agenda para gerar este relatório.</span></div>}<Link className="panel-footer-link" href="/agenda">Abrir Agenda <ArrowRight size={13} /></Link></section>;
}

function HistoryTrendChart({ points }: { points: DashboardDto["history"] }) {
  if (!points.length) return <div className="screen-empty compact"><FileBarChart2 size={20} /><strong>Sem histórico de produtividade</strong><span>As alterações reais aparecerão aqui.</span></div>;
  const visible = points.slice(-7);
  const xAt = (index: number) => visible.length < 2 ? 52 : 52 + index * (574 / (visible.length - 1));
  const ratioAt = (value: number, point: DashboardDto["history"][number]) => {
    const dailyTotal = point.completed + point.inProgress + point.overdue;
    return dailyTotal ? value / dailyTotal : 0;
  };
  const yAt = (value: number, point: DashboardDto["history"][number]) => 188 - ratioAt(value, point) * 162;
  const line = visible.map((point, index) => `${xAt(index)},${yAt(point.completed, point)}`).join(" ");
  const area = `${xAt(0)},188 ${line} ${xAt(visible.length - 1)},188`;
  const lastIndex = visible.length - 1;
  const lastPoint = visible[lastIndex];
  const lastPercent = Math.round(ratioAt(lastPoint.completed, lastPoint) * 100);
  const lastX = xAt(lastIndex);
  const lastY = yAt(lastPoint.completed, lastPoint);

  return (
    <svg className="report-history-chart" viewBox="0 0 650 222" role="img" aria-label="Proporção de tarefas concluídas nas atualizações registradas por dia">
      <defs>
        <linearGradient id="report-area-fill" x1="0" x2="0" y1="0" y2="1">
          <stop offset="0%" stopColor="#00e5d1" stopOpacity="0.28" />
          <stop offset="100%" stopColor="#00e5d1" stopOpacity="0" />
        </linearGradient>
      </defs>
      <g>{[26, 66, 107, 147, 188].map((y) => <line key={y} x1="52" x2="626" y1={y} y2={y} />)}</g>
      {["100%", "75%", "50%", "25%", "0%"].map((label, index) => <text className="axis-label" key={label} x="44" y={30 + index * 40.5}>{label}</text>)}
      <polygon points={area} fill="url(#report-area-fill)" />
      <polyline className="history-completed" points={line} />
      {visible.map((point, index) => (
        <g key={point.date}>
          <circle cx={xAt(index)} cy={yAt(point.completed, point)} r="3.8" className="report-chart-dot" />
          <text x={xAt(index)} y="212">{formatDayMonth(point.date)}</text>
        </g>
      ))}
      <g className="report-callout" transform={`translate(${Math.min(586, lastX - 20)}, ${Math.max(4, lastY - 26)})`}>
        <rect x="0" y="0" width="42" height="20" rx="5" />
        <text x="21" y="14">{lastPercent}%</text>
      </g>
    </svg>
  );
}

type SettingsTab = "Geral" | "Notificações" | "Aparência" | "Privacidade" | "Backup";

function SettingsScreen({ health, gateway, onNotificationsChanged }: { health: DashboardDto["systemHealth"]; gateway: DashboardGateway; onNotificationsChanged: () => Promise<void> }) {
  const [preferences, setPreferences] = useState(defaultPreferences);
  const [tab, setTab] = useState<SettingsTab>("Geral");
  const [loaded, setLoaded] = useState(false);
  const [testingNotification, setTestingNotification] = useState(false);
  const [notificationFeedback, setNotificationFeedback] = useState<string | null>(null);
  const [backups, setBackups] = useState<BackupRecordDto[]>([]);
  const [backupPassphrase, setBackupPassphrase] = useState("");
  const [backupConfirm, setBackupConfirm] = useState("");
  const [creatingBackup, setCreatingBackup] = useState(false);
  const [backupFeedback, setBackupFeedback] = useState<{ kind: "success" | "error"; text: string } | null>(null);
  useEffect(() => {
    try {
      const saved = localStorage.getItem("teteloso.preferences");
      if (saved) setPreferences(parseLocalPreferences(saved));
    } catch { /* Keep safe defaults when local preferences cannot be read. */ }
    void gateway.getRemindersEnabled()
      .then((enabled) => setPreferences((current) => ({ ...current, reminders: enabled })))
      .catch(() => { /* Keep local fallback when backend preference is unavailable. */ });
    void gateway.getMinimizeToTray()
      .then((enabled) => setPreferences((current) => ({ ...current, minimizeToTray: enabled })))
      .catch(() => { /* Keep local fallback when backend preference is unavailable. */ });
    void gateway.listBackups()
      .then((records) => setBackups(records))
      .catch(() => { /* Keep empty history when backend backup telemetry is unavailable. */ });
    setLoaded(true);
  }, [gateway]);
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
  const toggle = (key: "launchAtLogin" | "minimizeToTray" | "reminders") => {
    const nextValue = !preferences[key];
    setPreferences((current) => ({ ...current, [key]: nextValue }));
    if (key === "reminders") {
      setNotificationFeedback(null);
      void gateway.setRemindersEnabled(nextValue)
        .then(() => setNotificationFeedback(nextValue ? "Lembretes e alertas nativos ativados." : "Lembretes nativos pausados."))
        .catch(() => setNotificationFeedback("Não foi possível salvar a preferência de lembretes."));
    }
    if (key === "minimizeToTray") {
      void gateway.setMinimizeToTray(nextValue).catch(() => {
        /* Preference remains stored locally if backend sync fails. */
      });
    }
  };
  const triggerTestNotification = async () => {
    setTestingNotification(true);
    setNotificationFeedback(null);
    try {
      await gateway.sendTestNotification();
      await onNotificationsChanged();
      setNotificationFeedback("Notificação de teste enviada. Se não aparecer no sistema, verifique as permissões do Teteloso nas configurações de notificações do SO.");
    } catch (error) {
      await onNotificationsChanged().catch(() => undefined);
      const detail = extractTauriErrorMessage(error, "");
      setNotificationFeedback(
        detail.trim()
          ? `A notificação foi registrada no app, mas o alerta nativo não pôde ser exibido: ${detail}`
          : "A notificação foi registrada no app, mas o alerta nativo do sistema não pôde ser exibido.",
      );
    } finally {
      setTestingNotification(false);
    }
  };
  const handleCreateBackup = async (event: FormEvent) => {
    event.preventDefault();
    setBackupFeedback(null);
    if (!isValidBackupPassphrase(backupPassphrase)) {
      setBackupFeedback({ kind: "error", text: BACKUP_PASSPHRASE_ERROR_MESSAGE });
      return;
    }
    if (backupPassphrase !== backupConfirm) {
      setBackupFeedback({ kind: "error", text: "As frases-chave informadas não conferem." });
      return;
    }
    const secret = backupPassphrase;
    setBackupPassphrase("");
    setBackupConfirm("");
    setCreatingBackup(true);
    try {
      const created = await gateway.createEncryptedBackup(secret);
      setBackups((current) => [created, ...current.filter((item) => item.id !== created.id)].slice(0, 10));
      await onNotificationsChanged();
      setBackupFeedback({
        kind: "success",
        text: `Backup criptografado criado: ${created.fileName}. Guarde sua frase-chave em local seguro.`,
      });
    } catch (error) {
      setBackupFeedback({
        kind: "error",
        text: extractTauriErrorMessage(error, "Não foi possível criar o backup criptografado."),
      });
    } finally {
      setCreatingBackup(false);
    }
  };
  const tabIcons = { Geral: Settings, Notificações: Bell, Aparência: Palette, Privacidade: Shield, Backup: HardDrive };

  return <div className="screen-content settings-screen">
    <nav className="settings-tabs panel" aria-label="Seções das configurações">
      {(["Geral", "Notificações", "Aparência", "Privacidade", "Backup"] as const).map((item) => {
        const Icon = tabIcons[item];
        return <button aria-current={tab === item ? "page" : undefined} className={tab === item ? "selected" : ""} key={item} onClick={() => setTab(item)} type="button"><Icon size={14} />{item}</button>;
      })}
    </nav>
    {tab === "Geral" && <div className="settings-grid">
      <div className="settings-column">
        <section className="panel settings-panel">
          <div className="panel-heading"><h2>Preferências Gerais</h2></div>
          <SettingToggle icon={<Sun size={16} />} title="Iniciar com o sistema" description="Integração de inicialização automática ainda não está disponível." checked={preferences.launchAtLogin} disabled onChange={() => toggle("launchAtLogin")} />
          <SettingToggle icon={<Moon size={16} />} title="Minimizar para a bandeja" description="Mantém o teteloso na barra de menus ao fechar a janela para continuar enviando notificações." checked={preferences.minimizeToTray} onChange={() => toggle("minimizeToTray")} />
          <label className="setting-select"><span><Globe size={15} />Idioma da interface</span><select value="Português (Brasil)" onChange={() => undefined} disabled><option>Português (Brasil)</option></select></label>
          <label className="setting-select"><span><Clock3 size={15} />Fuso horário</span><select value="(UTC-03:00) Brasília" onChange={() => undefined} disabled><option>(UTC-03:00) Brasília</option></select></label>
          <label className="setting-select"><span><CalendarDays size={15} />Formato de data</span><select value="DD/MM/AAAA" onChange={() => undefined} disabled><option>DD/MM/AAAA</option></select></label>
        </section>
        <section className="panel settings-panel shortcuts-panel">
          <div className="panel-heading"><h2>Atalhos</h2></div>
          <Shortcut icon={<HomeIcon />} title="Abrir Dashboard" keys="Ctrl + 1" href="/" />
          <Shortcut icon={<CalendarDays size={16} />} title="Abrir Agenda" keys="Ctrl + 2" href="/agenda" />
          <Shortcut icon={<ListTodo size={16} />} title="Abrir Tarefas" keys="Ctrl + 3" href="/tarefas" />
        </section>
      </div>
      <div className="settings-column">
        <section className="panel settings-panel appearance-panel">
          <div className="panel-heading"><h2>Tema e Aparência</h2></div>
          <div className="appearance-row"><span>Tema</span><div className="choice-group">{(["Claro", "Escuro", "Automático"] as const).map((theme) => <button className={preferences.theme === theme ? "chosen" : ""} key={theme} onClick={() => setPreferences((current) => ({ ...current, theme }))} type="button">{theme}</button>)}</div></div>
          <div className="appearance-row"><span>Cor Principal</span><div className="color-choices">{accentColors.map((color) => <button aria-label={`Selecionar cor ${color}`} aria-pressed={preferences.accent === color} className={preferences.accent === color ? "chosen" : ""} key={color} onClick={() => setPreferences((current) => ({ ...current, accent: color }))} style={{ "--swatch": color } as React.CSSProperties} type="button" />)}</div></div>
          <div className="appearance-row"><span>Ícones</span><div className="choice-group">{(["Modernos", "Clássicos"] as const).map((iconStyle) => <button className={preferences.iconStyle === iconStyle ? "chosen" : ""} key={iconStyle} onClick={() => setPreferences((current) => ({ ...current, iconStyle }))} type="button">{iconStyle}</button>)}</div></div>
        </section>
        <section className="panel settings-panel about-panel">
          <div className="panel-heading"><h2>Sobre o Teteloso</h2></div>
          <div className="about-content">
            <img className="about-mascot" src="/assets/brand/brand-mascot-genie.webp" alt="Mascote teteloso" width={78} height={78} decoding="sync" />
            <div><strong>Teteloso v{health.appVersion}</strong><small>Organize sua vida, seja mais produtivo!</small></div>
          </div>
          <div className="about-links">
            <a
              href="https://github.com/V1n1c1u0s/Teteloso#readme"
              target="_blank"
              rel="noopener noreferrer"
              onClick={(event) => {
                if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
                  event.preventDefault();
                  void openExternalUrl("https://github.com/V1n1c1u0s/Teteloso#readme");
                }
              }}
            ><BookOpen size={14} /> Documentação</a>
            <a
              href="https://github.com/V1n1c1u0s/Teteloso"
              target="_blank"
              rel="noopener noreferrer"
              onClick={(event) => {
                if (typeof window !== "undefined" && window.__TAURI_INTERNALS__) {
                  event.preventDefault();
                  void openExternalUrl("https://github.com/V1n1c1u0s/Teteloso");
                }
              }}
            ><Code2 size={14} /> GitHub</a>
          </div>
          <button className="secondary-action about-update-button" disabled title="Verificação de atualizações ainda não está disponível nesta versão." type="button">Verificar Atualizações</button>
        </section>
      </div>
    </div>}
    {tab === "Notificações" && (
      <section className="panel settings-panel">
        <div className="panel-heading"><h2>Preferências de Notificação</h2></div>
        <SettingToggle
          icon={<Bell size={17} />}
          title="Lembretes de tarefas e eventos"
          description="Dispara alertas nativos do sistema para prazos próximos, tarefas atrasadas, conclusões e lembretes da agenda."
          checked={preferences.reminders}
          onChange={() => toggle("reminders")}
        />
        <div className="setting-action-row">
          <p className="settings-footnote">Envie um alerta imediato para conferir se as notificações nativas estão liberadas no sistema operacional.</p>
          <button className="secondary-action" disabled={testingNotification} onClick={() => void triggerTestNotification()} type="button">
            <Bell size={15} /> {testingNotification ? "Enviando…" : "Testar notificação"}
          </button>
        </div>
        {notificationFeedback && <p className="success-message" role="status">{notificationFeedback}</p>}
      </section>
    )}
    {tab === "Aparência" && <section className="panel settings-panel"><div className="panel-heading"><h2>Tema e Aparência</h2></div><p className="settings-footnote">As opções selecionadas ficam salvas neste dispositivo.</p><div className="appearance-row"><span>Tema</span><div className="choice-group">{(["Claro", "Escuro", "Automático"] as const).map((theme) => <button className={preferences.theme === theme ? "chosen" : ""} key={theme} onClick={() => setPreferences((current) => ({ ...current, theme }))} type="button">{theme}</button>)}</div></div><div className="appearance-row"><span>Cor Principal</span><div className="color-choices">{accentColors.map((color) => <button aria-label={`Selecionar cor ${color}`} aria-pressed={preferences.accent === color} className={preferences.accent === color ? "chosen" : ""} key={color} onClick={() => setPreferences((current) => ({ ...current, accent: color }))} style={{ "--swatch": color } as React.CSSProperties} type="button" />)}</div></div></section>}
    {tab === "Privacidade" && (
      <section className="panel settings-panel">
        <div className="panel-heading"><h2>Privacidade</h2></div>
        <p className="settings-footnote">
          Seus dados de tarefas, agenda e notificações permanecem exclusivamente neste dispositivo em um banco SQLite criptografado (SQLCipher) protegido pelo chaveiro do sistema operacional.
        </p>
        <p className="settings-footnote">
          Retenção local: o aplicativo mantém automaticamente apenas os 10 backups criptografados mais recentes e remove snapshots pré-migração antigos após uma reinicialização íntegra verificada.
        </p>
        <div className="about-health"><span>Banco de dados</span><strong className={health.databaseStatus === "available" ? "positive" : "negative"}>{health.databaseStatus === "available" ? "DISPONÍVEL" : "INDISPONÍVEL"}</strong></div>
      </section>
    )}
    {tab === "Backup" && (
      <section className="panel settings-panel">
        <div className="panel-heading"><h2>Backup Local Criptografado</h2></div>
        <div className="about-health"><span>Último backup</span><strong>{health.lastBackup ?? "Sem registro"}</strong></div>
        <p className="settings-footnote">
          Exporte uma cópia criptografada com SQLCipher protegida por uma frase-chave de recuperação (12 a 128 caracteres, sem espaços nas pontas, com ao menos 6 caracteres diferentes e 2 tipos — letras, números ou símbolos — ou 4 palavras). A frase-chave nunca é salva ou exibida pelo aplicativo.
        </p>
        <form className="backup-form" onSubmit={(event) => void handleCreateBackup(event)}>
          <label className="backup-field">
            <span>Frase-chave de recuperação</span>
            <input
              type="password"
              autoComplete="new-password"
              minLength={12}
              maxLength={128}
              placeholder="Ex.: cafe livro nuvem pedra ou frase com letras e números"
              value={backupPassphrase}
              onChange={(event) => setBackupPassphrase(event.target.value)}
              disabled={creatingBackup}
              required
            />
          </label>
          <label className="backup-field">
            <span>Confirmar frase-chave</span>
            <input
              type="password"
              autoComplete="new-password"
              minLength={12}
              maxLength={128}
              placeholder="Repita a frase-chave"
              value={backupConfirm}
              onChange={(event) => setBackupConfirm(event.target.value)}
              disabled={creatingBackup}
              required
            />
          </label>
          <div className="setting-action-row">
            <span className="settings-footnote">Salvo no diretório isolado de backups (0600 em Unix). Intervalo mínimo de 60s; apenas os 10 mais recentes são mantidos.</span>
            <button className="primary-cta" disabled={creatingBackup} type="submit">
              <HardDrive size={15} /> {creatingBackup ? "Exportando…" : "Criar backup criptografado"}
            </button>
          </div>
        </form>
        {backupFeedback && (
          <p className={backupFeedback.kind === "error" ? "error-message" : "success-message"} role={backupFeedback.kind === "error" ? "alert" : "status"}>
            {backupFeedback.text}
          </p>
        )}
        {backups.length > 0 && (
          <div className="backup-history">
            <h3>Backups recentes</h3>
            <ul>
              {backups.map((item) => (
                <li key={item.id}>
                  <span>{item.fileName}</span>
                  <small>{item.completedAt} • {item.status === "completed" ? "Concluído" : "Falhou"}</small>
                </li>
              ))}
            </ul>
          </div>
        )}
        <p className="settings-footnote">
          Recuperação: caso troque de máquina ou perca o chaveiro do SO, abra o arquivo `.sqlite3` exportado com SQLCipher usando sua frase-chave de recuperação ou substitua o banco local após re-criptografá-lo com a chave do novo dispositivo (detalhes em `ADR 0009`).
        </p>
      </section>
    )}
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
  const hasSparkline = Boolean(sparkline && sparkline.length >= 2);
  const series = sparkline ?? [];
  const maximum = Math.max(1, ...series);
  const coords = series.map((point, index) => `${(index * (120 / Math.max(1, series.length - 1))).toFixed(1)},${(30 - (point / maximum) * 23).toFixed(1)}`);
  const line = coords.join(" ");
  const area = hasSparkline ? `0,34 ${line} 120,34` : "";
  const gradId = `tile-grad-${tone}-${title.replace(/\s+/g, "-")}`;
  return (
    <article className={`summary-tile panel tone-${tone}`}>
      <span className="summary-tile-icon">{icon}</span>
      <div className="summary-tile-copy">
        <strong>{value}</strong>
        <small>{title}</small>
      </div>
      {hasSparkline && (
        <svg className="summary-sparkline" viewBox="0 0 120 34" aria-hidden="true">
          <defs>
            <linearGradient id={gradId} x1="0" x2="0" y1="0" y2="1">
              <stop offset="0%" stopColor="currentColor" stopOpacity="0.28" />
              <stop offset="100%" stopColor="currentColor" stopOpacity="0" />
            </linearGradient>
          </defs>
          <polygon points={area} fill={`url(#${gradId})`} />
          <polyline points={line} />
        </svg>
      )}
    </article>
  );
}

function notificationTrend(notifications: NotificationDto[]): number[] {
  const timestamps = notifications
    .map(({ createdAt }) => parseAppDateTime(createdAt)?.getTime() ?? Number.NaN)
    .filter((value) => !Number.isNaN(value))
    .sort((a, b) => a - b);
  if (!timestamps.length) return [0, 0, 0, 0, 0, 0];
  const buckets = Array.from({ length: 8 }, () => 0);
  const now = Math.max(Date.now(), timestamps[timestamps.length - 1]);
  const span = Math.max(3_600_000, now - timestamps[0]);
  timestamps.forEach((ts) => {
    const ratio = (ts - timestamps[0]) / span;
    const index = Math.min(buckets.length - 1, Math.max(0, Math.floor(ratio * (buckets.length - 1))));
    buckets[index] += 1;
  });
  let cumulative = 0;
  return buckets.map((value) => {
    cumulative += value;
    return cumulative;
  });
}

function sameDay(left: Date, right: Date) {
  return sameCalendarDay(left, right);
}

function eventColumnPositions(events: CalendarEventDto[]) {
  const positions = new Map<string, { column: number; count: number }>();
  const ordered = [...events].sort((left, right) => left.startsAt.localeCompare(right.startsAt));
  const groups: CalendarEventDto[][] = [];
  let group: CalendarEventDto[] = [];
  let groupEnd = Number.NEGATIVE_INFINITY;
  for (const event of ordered) {
    const start = parseAppDateTime(event.startsAt)?.getTime() ?? 0;
    const end = parseAppDateTime(event.endsAt)?.getTime() ?? start;
    if (group.length && start >= groupEnd) {
      groups.push(group);
      group = [];
      groupEnd = Number.NEGATIVE_INFINITY;
    }
    group.push(event);
    groupEnd = Math.max(groupEnd, end);
  }
  if (group.length) groups.push(group);
  for (const cluster of groups) {
    const laneEnds: number[] = [];
    const assigned: { id: string; lane: number }[] = [];
    for (const event of cluster) {
      const start = parseAppDateTime(event.startsAt)?.getTime() ?? 0;
      const end = parseAppDateTime(event.endsAt)?.getTime() ?? start;
      let lane = laneEnds.findIndex((laneEnd) => laneEnd <= start);
      if (lane === -1) {
        lane = laneEnds.length;
        laneEnds.push(end);
      } else {
        laneEnds[lane] = end;
      }
      assigned.push({ id: event.id, lane });
    }
    const count = Math.max(1, laneEnds.length);
    for (const entry of assigned) positions.set(entry.id, { column: entry.lane, count });
  }
  return positions;
}
