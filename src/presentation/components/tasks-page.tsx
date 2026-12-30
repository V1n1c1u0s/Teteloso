"use client";

import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import Link from "next/link";
import {
  ArrowRight, CalendarDays, ChartColumn, Check, Clock3, Eye, Pencil, Play, Plus, Tag, Trash2, X,
} from "lucide-react";
import type { CreateTaskInput, DashboardDto, TaskDto, TaskPriority, TaskStatus } from "@/domain/dashboard-dto";
import { formatCompactTaskDue, parseAppDateTime, toDateTimeLocalValue } from "@/domain/date-time";
import { GetDashboard } from "@/application/use-cases/get-dashboard";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";
import { subscribeNotificationUpdates } from "@/infrastructure/notifications-events";
import { AppShell } from "@/presentation/components/app-shell";
import { ConfirmDialog } from "@/presentation/components/confirm-dialog";
import { DateTimeFields } from "@/presentation/components/date-time-fields";

type StatusFilter = "all" | TaskStatus;

const statusLabels: Record<TaskStatus, string> = {
  not_started: "Pendente",
  in_progress: "Em Andamento",
  completed: "Concluída",
  overdue: "Atrasada",
};

function formatCompactDue(task: TaskDto): string {
  if (task.status === "completed") return task.dueLabel;
  return formatCompactTaskDue(task.dueAt, task.dueLabel);
}

export function TasksPage() {
  const gateway = useMemo(() => createDashboardGateway(), []);
  const [dashboard, setDashboard] = useState<DashboardDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [mutationError, setMutationError] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [filter, setFilter] = useState<StatusFilter>("all");
  const [priorityFilter, setPriorityFilter] = useState<"all" | TaskPriority>("all");
  const [sortOrder, setSortOrder] = useState<"due" | "title">("due");
  const [activeTag, setActiveTag] = useState("");
  const [dialogOpen, setDialogOpen] = useState(false);
  const [dialogTask, setDialogTask] = useState<TaskDto | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<TaskDto | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [savingProgressId, setSavingProgressId] = useState<string | null>(null);

  const refreshDashboard = useCallback(async () => {
    const snapshot = await new GetDashboard(gateway).execute();
    setDashboard(snapshot);
    setLoadError(null);
    return snapshot;
  }, [gateway]);

  const loadDashboard = useCallback(async () => {
    setLoading(true);
    try {
      await refreshDashboard();
    } catch {
      setLoadError("Não foi possível carregar as tarefas. Tente novamente.");
    } finally {
      setLoading(false);
    }
  }, [refreshDashboard]);

  useEffect(() => {
    void loadDashboard();
    return subscribeNotificationUpdates(() => { void refreshDashboard(); });
  }, [loadDashboard, refreshDashboard]);

  const tasks = dashboard?.tasks ?? [];
  const taskCounts = useMemo(() => ({
    total: tasks.length,
    pending: tasks.filter(({ status }) => status !== "completed").length,
    completed: tasks.filter(({ status }) => status === "completed").length,
  }), [tasks]);
  const categories = useMemo(() => [...new Set(tasks.map(({ category }) => category))].sort((a, b) => a.localeCompare(b, "pt-BR")), [tasks]);
  const tagBadges = useMemo(() => {
    const items = categories.map((name, index) => ({
      name,
      count: tasks.filter((task) => task.category === name).length,
      tone: (["blue", "green", "purple", "amber"] as const)[index % 4],
    }));
    const extraTags = [...new Set(tasks.flatMap(({ tags: taskTags }) => taskTags))]
      .filter((name) => !categories.includes(name))
      .sort((a, b) => a.localeCompare(b, "pt-BR"))
      .slice(0, 6)
      .map((name, index) => ({
        name,
        count: tasks.filter((task) => task.tags.includes(name)).length,
        tone: (["cyan", "blue", "green", "purple"] as const)[index % 4],
      }));
    return [...items, ...extraTags];
  }, [categories, tasks]);

  const pendingPercentage = taskCounts.total ? (taskCounts.pending / taskCounts.total) * 100 : 0;
  const visibleTasks = useMemo(() => {
    const normalizedTag = activeTag.trim().toLocaleLowerCase("pt-BR");
    return tasks.filter((task) => {
      const matchesStatus = filter === "all" || (filter === "not_started" ? task.status !== "completed" : task.status === filter);
      const matchesPriority = priorityFilter === "all" || task.priority === priorityFilter;
      const matchesTag = !normalizedTag || `${task.title} ${task.category} ${task.description ?? ""} ${task.tags.join(" ")}`.toLocaleLowerCase("pt-BR").includes(normalizedTag);
      return matchesStatus && matchesPriority && matchesTag;
    });
  }, [activeTag, filter, priorityFilter, tasks]);

  const sortedVisibleTasks = useMemo(() => [...visibleTasks].sort((left, right) => {
    if (sortOrder === "title") return left.title.localeCompare(right.title, "pt-BR");
    const leftTime = parseAppDateTime(left.dueAt)?.getTime() ?? Number.POSITIVE_INFINITY;
    const rightTime = parseAppDateTime(right.dueAt)?.getTime() ?? Number.POSITIVE_INFINITY;
    return leftTime - rightTime;
  }), [sortOrder, visibleTasks]);

  const upcomingTasks = useMemo(() => tasks
    .filter((task) => parseAppDateTime(task.dueAt) !== null && task.status !== "completed")
    .sort((a, b) => (parseAppDateTime(a.dueAt)?.getTime() ?? Number.POSITIVE_INFINITY) - (parseAppDateTime(b.dueAt)?.getTime() ?? Number.POSITIVE_INFINITY))
    .slice(0, 3), [tasks]);

  const handleSaveTask = async (input: CreateTaskInput) => {
    setMutationError(null);
    setSuccessMessage(null);
    try {
      if (dialogTask) await gateway.updateTask(dialogTask.id, input);
      else await gateway.createTask(input);
      setDialogOpen(false);
      setDialogTask(null);
      setSuccessMessage(dialogTask ? "Tarefa atualizada com sucesso." : "Tarefa criada com sucesso.");
      try {
        await refreshDashboard();
      } catch {
        setLoadError("A tarefa foi salva, mas o painel não pôde ser atualizado. Tente recarregar.");
      }
    } catch {
      setMutationError("Não foi possível salvar a tarefa. Verifique os dados e tente novamente.");
      throw new Error("Task save failed");
    }
  };

  const handleConfirmDeleteTask = async () => {
    if (!deleteTarget) return;
    setDeleting(true);
    setMutationError(null);
    setSuccessMessage(null);
    try {
      await gateway.deleteTask(deleteTarget.id);
      setDeleteTarget(null);
      setSuccessMessage("Tarefa excluída.");
      await refreshDashboard();
    } catch {
      setMutationError(`Não foi possível excluir “${deleteTarget.title}”. Tente novamente.`);
    } finally {
      setDeleting(false);
    }
  };

  const handleProgressChange = async (task: TaskDto, nextProgress: number) => {
    if (task.progress === nextProgress) return;
    setMutationError(null);
    setSuccessMessage(null);
    setSavingProgressId(task.id);
    try {
      await gateway.updateTaskProgress(task.id, nextProgress);
      setSuccessMessage("Progresso atualizado.");
      try {
        await refreshDashboard();
      } catch {
        setLoadError("O progresso foi salvo, mas o painel não pôde ser atualizado. Tente recarregar.");
      }
    } catch {
      setMutationError(`Não foi possível atualizar “${task.title}”. Tente novamente.`);
    } finally {
      setSavingProgressId(null);
    }
  };

  if (loading && !dashboard) return <main className="loading-state">Carregando tarefas…</main>;
  if (loadError && !dashboard) {
    return <main className="loading-state error-state"><p role="alert">{loadError}</p><button onClick={() => void loadDashboard()} type="button">Tentar novamente</button></main>;
  }
  if (!dashboard) return null;

  return (
    <AppShell activeView="Tarefas" systemHealth={dashboard.systemHealth} notifications={dashboard.notifications} searchableTasks={dashboard.tasks} searchableEvents={dashboard.events}>
      {loadError && <div className="load-error" role="alert">{loadError} <button onClick={() => void loadDashboard()} type="button">Tentar novamente</button></div>}
      <div className="tasks-page-content task-reference-page">
        {mutationError && <div className="load-error" role="alert">{mutationError}</div>}
        {successMessage && <p className="success-message" role="status">{successMessage}</p>}

        <div className="task-reference-toolbar panel">
          <div className="task-filter-tabs" role="group" aria-label="Filtrar tarefas por status">
            {(["all", "not_started", "completed"] as StatusFilter[]).map((status) => {
              const count = status === "all" ? taskCounts.total : status === "not_started" ? taskCounts.pending : taskCounts.completed;
              const label = status === "all" ? "Todas" : status === "not_started" ? "Pendentes" : "Concluídas";
              return (
                <button className={filter === status ? "selected" : ""} key={status} onClick={() => setFilter(status)} type="button">
                  {status !== "all" && <i className={`filter-dot filter-${status}`} />}
                  {label} ({count})
                </button>
              );
            })}
            {activeTag && (
              <button className="active-tag-chip" onClick={() => setActiveTag("")} type="button">
                <Tag size={12} /> {activeTag} <X size={12} />
              </button>
            )}
          </div>
          <label className="task-order-select">
            <span>Prioridade:</span>
            <select aria-label="Filtrar por prioridade" value={priorityFilter} onChange={(event) => setPriorityFilter(event.target.value as "all" | TaskPriority)}>
              <option value="all">Todas</option>
              <option value="high">Alta</option>
              <option value="medium">Média</option>
              <option value="low">Baixa</option>
            </select>
          </label>
          <label className="task-order-select">
            <span>Ordenar:</span>
            <select aria-label="Ordenar tarefas" value={sortOrder} onChange={(event) => setSortOrder(event.target.value as "due" | "title")}>
              <option value="due">Prazo</option>
              <option value="title">Título</option>
            </select>
          </label>
          <button className="primary-action" onClick={() => { setMutationError(null); document.getElementById("task-create-title")?.focus(); }} type="button">
            <Plus size={16} /> Nova Tarefa
          </button>
        </div>

        <div className="task-reference-layout">
          <div className="task-reference-main">
            <section className="task-reference-table panel" aria-label="Lista de tarefas">
              {tasks.length === 0 ? (
                <>
                  <div className="task-table-header">
                    <span className="task-table-header-box" aria-hidden="true" />
                    <span>Tarefa</span>
                    <span>Prioridade</span>
                    <span>Prazo</span>
                    <span>Status</span>
                    <span>Ações</span>
                  </div>
                  <div className="tasks-empty-state">
                    <span className="empty-task-icon"><Plus size={22} /></span>
                    <h3>Você ainda não tem tarefas</h3>
                    <p>Crie sua primeira tarefa para começar a organizar seu trabalho.</p>
                    <button className="primary-action" onClick={() => document.getElementById("task-create-title")?.focus()} type="button">
                      <Plus size={16} /> Criar Primeira Tarefa
                    </button>
                  </div>
                </>
              ) : sortedVisibleTasks.length === 0 ? (
                <>
                  <div className="task-table-header">
                    <span className="task-table-header-box" aria-hidden="true" />
                    <span>Tarefa</span>
                    <span>Prioridade</span>
                    <span>Prazo</span>
                    <span>Status</span>
                    <span>Ações</span>
                  </div>
                  <div className="tasks-empty-state compact">
                    <h3>Nenhuma tarefa encontrada</h3>
                    <p>Altere os filtros ou limpe a seleção de tag para ver todas as tarefas.</p>
                  </div>
                </>
              ) : (
                <div className="task-table-scroll">
                  <div className="task-table-header">
                    <span className="task-table-header-box" aria-hidden="true" />
                    <span>Tarefa</span>
                    <span>Prioridade</span>
                    <span>Prazo</span>
                    <span>Status</span>
                    <span>Ações</span>
                  </div>
                  <div className="task-table-body">
                    {sortedVisibleTasks.map((task) => (
                      <TaskReferenceRow
                        key={task.id}
                        task={task}
                        saving={savingProgressId === task.id}
                        onProgressChange={(progress) => void handleProgressChange(task, progress)}
                        onEdit={() => { setDialogTask(task); setDialogOpen(true); }}
                        onDelete={() => setDeleteTarget(task)}
                      />
                    ))}
                  </div>
                </div>
              )}
            </section>

            <div className="task-reference-bottom">
              <section className="panel task-upcoming-panel">
                <div className="panel-heading">
                  <h2><Clock3 size={17} /> Próximas Tarefas</h2>
                  <button onClick={() => { setFilter("all"); setActiveTag(""); }} type="button">Ver todas <ArrowRight size={13} /></button>
                </div>
                {upcomingTasks.length ? upcomingTasks.map((task) => (
                  <div className="task-upcoming-row" key={task.id}>
                    <i className={`priority-dot priority-dot-${task.priority}`} />
                    <strong>{task.title}</strong>
                    <span><CalendarDays size={13} />{formatCompactDue(task)}</span>
                  </div>
                )) : <p className="muted-copy">Nenhuma tarefa com prazo pendente.</p>}
              </section>

              <section className="panel task-categories-panel">
                <div className="panel-heading">
                  <h2><Tag size={17} /> Tags</h2>
                </div>
                <div className="task-category-pills">
                  {tagBadges.length ? tagBadges.map((item) => (
                    <button
                      className={`tag-pill tag-tone-${item.tone} ${activeTag === item.name ? "selected" : ""}`}
                      key={item.name}
                      onClick={() => setActiveTag((current) => current === item.name ? "" : item.name)}
                      type="button"
                    >
                      {item.name} <span>{item.count}</span>
                    </button>
                  )) : <span className="muted-copy">As tags aparecem conforme você cria tarefas.</span>}
                </div>
              </section>
            </div>
          </div>

          <aside className="task-reference-aside">
            <section className="panel task-create-prompt">
              <div className="panel-heading"><h2><CalendarDays size={17} /> Criar Nova Tarefa</h2></div>
              <TaskCreatePanel categories={categories} onSubmit={handleSaveTask} />
            </section>

            <section className="panel task-reference-stats">
              <div className="panel-heading">
                <h2><ChartColumn size={17} /> Estatísticas</h2>
                <Link className="panel-link" href="/relatorios">Ver detalhes <ArrowRight size={13} /></Link>
              </div>
              <div className="task-stats-body">
                <div className="task-status-donut" style={{ background: taskCounts.total ? `conic-gradient(#0ea5e9 0 ${pendingPercentage}%, #00dfba ${pendingPercentage}% 100%)` : "#102a3d" }}>
                  <div><strong>{taskCounts.total}</strong><span>Total</span></div>
                </div>
                <div className="task-stats-legend">
                  <div className="task-stat-line"><span><i className="pending-dot" />Pendentes</span><strong>{taskCounts.pending}</strong></div>
                  <div className="task-stat-line"><span><i className="complete-dot" />Concluídas</span><strong>{taskCounts.completed}</strong></div>
                  <div className="task-completion-block">
                    <span>Taxa de Conclusão</span>
                    <div className="task-completion-bar">
                      <div className="report-track"><i style={{ width: `${dashboard.completionRate}%` }} /></div>
                      <strong>{dashboard.completionRate.toFixed(0)}%</strong>
                    </div>
                  </div>
                </div>
              </div>
            </section>
          </aside>
        </div>
      </div>

      {dialogOpen && dialogTask && <CreateTaskDialog categories={categories} task={dialogTask} onClose={() => { setDialogOpen(false); setDialogTask(null); }} onSubmit={handleSaveTask} />}
      {deleteTarget && (
        <ConfirmDialog
          title="Excluir tarefa?"
          description={`A tarefa “${deleteTarget.title}” e o histórico associado a ela serão removidos permanentemente.`}
          confirmLabel="Excluir tarefa"
          busy={deleting}
          onCancel={() => setDeleteTarget(null)}
          onConfirm={() => void handleConfirmDeleteTask()}
        />
      )}
    </AppShell>
  );
}

function TaskReferenceRow({ task, saving, onProgressChange, onEdit, onDelete }: { task: TaskDto; saving: boolean; onProgressChange: (progress: number) => void; onEdit: () => void; onDelete: () => void }) {
  const progressOptions = [...new Set([0, 25, 50, 75, 100, task.progress])].sort((a, b) => a - b);
  const completed = task.status === "completed";
  return (
    <div className={`task-table-row task-${task.status}`}>
      <button
        className={`task-table-checkbox ${completed ? "checked" : ""}`}
        aria-label={completed ? `Reabrir ${task.title}` : `Concluir ${task.title}`}
        onClick={() => onProgressChange(completed ? 0 : 100)}
        type="button"
      >
        {completed && <Check size={13} strokeWidth={2.6} />}
      </button>
      <span className="task-table-title">
        <strong>{task.title}</strong>
        <small>{task.description || task.category}</small>
      </span>
      <span className={`priority-badge priority-${task.priority}`}>
        <i />
        {task.priority === "high" ? "Alta" : task.priority === "low" ? "Baixa" : "Média"}
      </span>
      <span className="task-table-due"><CalendarDays size={14} />{formatCompactDue(task)}</span>
      <span className={`managed-task-status status-${task.status}`}>
        <i />
        {statusLabels[task.status]}
      </span>
      <div className="task-table-actions">
        <span className="progress-action-control" title={`Progresso atual: ${task.progress}%`}>
          {completed ? <Eye size={15} /> : <Play size={14} />}
          <select
            aria-label={`Atualizar progresso de ${task.title}`}
            disabled={saving}
            value={task.progress}
            onChange={(event) => onProgressChange(Number(event.target.value))}
          >
            {progressOptions.map((progress) => <option key={progress} value={progress}>{progress}%</option>)}
          </select>
        </span>
        <button aria-label={`Editar ${task.title}`} onClick={onEdit} type="button"><Pencil size={14} /></button>
        <button aria-label={`Excluir ${task.title}`} onClick={onDelete} type="button"><Trash2 size={14} /></button>
      </div>
    </div>
  );
}

function TaskCreatePanel({ categories, onSubmit }: { categories: string[]; onSubmit: (input: CreateTaskInput) => Promise<void> }) {
  const [title, setTitle] = useState("");
  const [category, setCategory] = useState("");
  const [description, setDescription] = useState("");
  const [priority, setPriority] = useState<TaskPriority>("medium");
  const [dueAt, setDueAt] = useState("");
  const [tagInput, setTagInput] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const cleanTitle = title.trim();
    const cleanCategory = category.trim();
    const cleanDescription = description.trim();
    const tags = [...new Set(tagInput.split(",").map((tag) => tag.trim()).filter(Boolean))];
    if (!cleanTitle) return setError("Informe o título da tarefa.");
    if (!cleanCategory) return setError("Informe uma categoria.");
    if (tags.length > 10 || tags.some((tag) => tag.length > 40)) return setError("Use até 10 tags, com no máximo 40 caracteres cada.");
    if (dueAt && !parseAppDateTime(dueAt)) return setError("Informe uma data e hora válidas.");
    setSaving(true);
    setError(null);
    try {
      await onSubmit({ title: cleanTitle, category: cleanCategory, description: cleanDescription || undefined, priority, dueAt: dueAt || null, tags });
      setTitle(""); setCategory(""); setDescription(""); setPriority("medium"); setDueAt(""); setTagInput("");
    } catch {
      setError("Não foi possível salvar a tarefa. Verifique os dados e tente novamente.");
    } finally {
      setSaving(false);
    }
  };

  return (
    <form className="task-create-form" onSubmit={(event) => void submit(event)} noValidate>
      <div className="field-block">
        <label className="sr-only" htmlFor="task-create-title">Título</label>
        <input id="task-create-title" required maxLength={120} value={title} onChange={(event) => setTitle(event.target.value)} placeholder="Descrição da tarefa..." />
      </div>
      <div className="field-inline-pair">
        <label className="field-block">
          <span>Categoria</span>
          <input list="task-categories-inline" required maxLength={60} value={category} onChange={(event) => setCategory(event.target.value)} placeholder="Categoria" />
          <datalist id="task-categories-inline">{categories.map((value) => <option key={value} value={value} />)}</datalist>
        </label>
        <label className="field-block">
          <span>Detalhes <small>(opcional)</small></span>
          <input maxLength={1000} value={description} onChange={(event) => setDescription(event.target.value)} placeholder="Detalhes..." />
        </label>
      </div>
      <fieldset className="priority-field">
        <legend>Prioridade</legend>
        <div className="priority-choices">
          {(["high", "medium", "low"] as const).map((value) => (
            <button aria-pressed={priority === value} className={`priority-choice priority-${value} ${priority === value ? "selected" : ""}`} key={value} onClick={() => setPriority(value)} type="button">
              <i />
              {value === "high" ? "Alta" : value === "low" ? "Baixa" : "Média"}
            </button>
          ))}
        </div>
      </fieldset>
      <DateTimeFields
        idPrefix="task-create-due"
        label="Prazo"
        value={dueAt}
        optionalHint
        allowClear
        onChange={setDueAt}
      />
      <div className="field-block">
        <div className="field-label-row">
          <label htmlFor="task-create-tags">Tags</label>
          <small aria-hidden="true">(opcional)</small>
        </div>
        <div className="input-with-icon">
          <Tag size={15} />
          <input id="task-create-tags" value={tagInput} onChange={(event) => setTagInput(event.target.value)} placeholder="Adicionar tag..." />
        </div>
      </div>
      {error && <p className="form-error" role="alert">{error}</p>}
      <button className="primary-action" disabled={saving} type="submit"><Plus size={16} /> {saving ? "Salvando…" : "Criar Tarefa"}</button>
    </form>
  );
}

function CreateTaskDialog({ categories, task, onClose, onSubmit }: { categories: string[]; task: TaskDto | null; onClose: () => void; onSubmit: (input: CreateTaskInput) => Promise<void> }) {
  const [title, setTitle] = useState(task?.title ?? "");
  const [category, setCategory] = useState(task?.category ?? "");
  const [description, setDescription] = useState(task?.description ?? "");
  const [dueAt, setDueAt] = useState(toDateTimeLocalValue(task?.dueAt));
  const [priority, setPriority] = useState<TaskPriority>(task?.priority ?? "medium");
  const [tagInput, setTagInput] = useState(task?.tags.join(", ") ?? "");
  const [validationError, setValidationError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => { if (event.key === "Escape" && !saving) onClose(); };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose, saving]);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const cleanTitle = title.trim();
    const cleanCategory = category.trim();
    const cleanDescription = description.trim();
    const tags = [...new Set(tagInput.split(",").map((tag) => tag.trim()).filter(Boolean))];
    if (!cleanTitle) return setValidationError("Informe o título da tarefa.");
    if (cleanTitle.length > 120) return setValidationError("O título deve ter no máximo 120 caracteres.");
    if (!cleanCategory) return setValidationError("Informe uma categoria.");
    if (cleanCategory.length > 60) return setValidationError("A categoria deve ter no máximo 60 caracteres.");
    if (cleanDescription.length > 1000) return setValidationError("A descrição deve ter no máximo 1000 caracteres.");
    if (tags.length > 10 || tags.some((tag) => tag.length > 40)) return setValidationError("Use até 10 tags, com no máximo 40 caracteres cada.");
    if (dueAt && !parseAppDateTime(dueAt)) return setValidationError("Informe uma data e hora válidas.");

    setValidationError(null);
    setSaving(true);
    try {
      await onSubmit({ title: cleanTitle, category: cleanCategory, description: cleanDescription || undefined, dueAt: dueAt || null, priority, tags });
    } catch {
      setValidationError("Não foi possível salvar a tarefa. Tente novamente.");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="task-dialog-overlay" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget && !saving) onClose(); }}>
      <section className="task-dialog panel" role="dialog" aria-modal="true" aria-labelledby="create-task-title">
        <div className="task-dialog-heading"><div><span className="eyebrow">{task ? "EDITAR ATIVIDADE" : "NOVA ATIVIDADE"}</span><h2 id="create-task-title">{task ? "Editar tarefa" : "Criar tarefa"}</h2></div><button onClick={onClose} disabled={saving} aria-label="Fechar formulário" type="button"><X size={18} /></button></div>
        <form onSubmit={(event) => void submit(event)} noValidate>
          <label>Título <span aria-hidden="true">*</span><input autoFocus maxLength={120} value={title} onChange={(event) => setTitle(event.target.value)} placeholder="Ex.: Revisar relatório mensal" required /></label>
          <label>Categoria <span aria-hidden="true">*</span><input list="task-categories" maxLength={60} value={category} onChange={(event) => setCategory(event.target.value)} placeholder="Ex.: Relatórios" required /><datalist id="task-categories">{categories.map((item) => <option key={item} value={item} />)}</datalist></label>
          <label>Prioridade<select value={priority} onChange={(event) => setPriority(event.target.value as TaskPriority)}><option value="high">Alta</option><option value="medium">Média</option><option value="low">Baixa</option></select></label>
          <label>Descrição <small>(opcional)</small><textarea maxLength={1000} rows={3} value={description} onChange={(event) => setDescription(event.target.value)} placeholder="Adicione detalhes para esta tarefa" /></label>
          <DateTimeFields
            idPrefix="task-dialog-due"
            label="Prazo"
            value={dueAt}
            optionalHint
            allowClear
            onChange={setDueAt}
          />
          <label>Tags <small>(opcional, separadas por vírgula)</small><input value={tagInput} onChange={(event) => setTagInput(event.target.value)} placeholder="Ex.: Trabalho, Urgente" /></label>
          {validationError && <p className="form-error" role="alert">{validationError}</p>}
          <div className="task-dialog-actions"><button className="secondary-action" disabled={saving} onClick={onClose} type="button">Cancelar</button><button className="primary-action" disabled={saving} type="submit">{saving ? "Salvando…" : task ? "SALVAR ALTERAÇÕES" : "Criar Tarefa"}</button></div>
        </form>
      </section>
    </div>
  );
}
