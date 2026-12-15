"use client";

import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import { CalendarDays, Check, ChevronRight, CircleCheck, ListTodo, Plus, Search, Tag, X } from "lucide-react";
import type { CreateTaskInput, DashboardDto, TaskDto, TaskStatus } from "@/domain/dashboard-dto";
import { GetDashboard } from "@/application/use-cases/get-dashboard";
import { createDashboardGateway } from "@/infrastructure/dashboard-gateway-factory";
import { AppShell } from "@/presentation/components/app-shell";

type StatusFilter = "all" | TaskStatus;

const filterLabels: Record<StatusFilter, string> = {
  all: "Todas",
  not_started: "Não iniciadas",
  in_progress: "Em andamento",
  completed: "Concluídas",
  overdue: "Atrasadas",
};

const statusLabels: Record<TaskStatus, string> = {
  not_started: "NÃO INICIADA",
  in_progress: "EM ANDAMENTO",
  completed: "CONCLUÍDA",
  overdue: "ATRASADA",
};

export function TasksPage() {
  const gateway = useMemo(() => createDashboardGateway(), []);
  const [dashboard, setDashboard] = useState<DashboardDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [mutationError, setMutationError] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [filter, setFilter] = useState<StatusFilter>("all");
  const [sortOrder, setSortOrder] = useState<"due" | "title">("due");
  const [query, setQuery] = useState("");
  const [dialogOpen, setDialogOpen] = useState(false);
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
  }, [loadDashboard]);

  const tasks = dashboard?.tasks ?? [];
  const taskCounts = useMemo(() => ({
    total: tasks.length,
    inProgress: tasks.filter(({ status }) => status === "in_progress").length,
    completed: tasks.filter(({ status }) => status === "completed").length,
    overdue: tasks.filter(({ status }) => status === "overdue").length,
  }), [tasks]);
  const categories = useMemo(() => [...new Set(tasks.map(({ category }) => category))].sort((a, b) => a.localeCompare(b, "pt-BR")), [tasks]);
  const pendingPercentage = taskCounts.total ? ((taskCounts.total - taskCounts.completed) / taskCounts.total) * 100 : 0;
  const visibleTasks = useMemo(() => {
    const normalizedQuery = query.trim().toLocaleLowerCase("pt-BR");
    return tasks.filter((task) => {
      const matchesStatus = filter === "all" || (filter === "not_started" ? task.status !== "completed" : task.status === filter);
      const matchesQuery = !normalizedQuery || `${task.title} ${task.category} ${task.description ?? ""}`.toLocaleLowerCase("pt-BR").includes(normalizedQuery);
      return matchesStatus && matchesQuery;
    });
  }, [filter, query, tasks]);
  const sortedVisibleTasks = useMemo(() => [...visibleTasks].sort((left, right) => sortOrder === "title"
    ? left.title.localeCompare(right.title, "pt-BR")
    : (left.dueAt ? new Date(left.dueAt).getTime() : Number.POSITIVE_INFINITY) - (right.dueAt ? new Date(right.dueAt).getTime() : Number.POSITIVE_INFINITY)), [sortOrder, visibleTasks]);

  const handleCreateTask = async (input: CreateTaskInput) => {
    setMutationError(null);
    setSuccessMessage(null);
    try {
      await gateway.createTask(input);
      setDialogOpen(false);
      setSuccessMessage("Tarefa criada com sucesso.");
      try {
        await refreshDashboard();
      } catch {
        setLoadError("A tarefa foi salva, mas o painel não pôde ser atualizado. Tente recarregar.");
      }
    } catch {
      setMutationError("Não foi possível salvar a tarefa. Verifique os dados e tente novamente.");
      throw new Error("Task creation failed");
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
    <AppShell activeView="Tarefas" systemHealth={dashboard.systemHealth} notifications={dashboard.notifications} searchableTasks={dashboard.tasks}>
      {loadError && <div className="load-error" role="alert">{loadError} <button onClick={() => void loadDashboard()} type="button">Tentar novamente</button></div>}
      <div className="tasks-page-content task-reference-page">
        {mutationError && <div className="load-error" role="alert">{mutationError}</div>}
        {successMessage && <p className="success-message" role="status">{successMessage}</p>}
        <div className="task-reference-toolbar panel"><div className="task-filter-tabs" role="group" aria-label="Filtrar tarefas por status">{(["all", "not_started", "completed"] as StatusFilter[]).map((status) => <button className={filter === status ? "selected" : ""} key={status} onClick={() => setFilter(status)} type="button"><i className={`filter-dot filter-${status}`} />{status === "all" ? "Todas" : status === "not_started" ? "Pendentes" : "Concluídas"}<small>{status === "all" ? taskCounts.total : status === "not_started" ? tasks.filter((task) => task.status === "not_started" || task.status === "in_progress" || task.status === "overdue").length : taskCounts.completed}</small></button>)}</div><label className="task-search"><Search size={15} /><span className="sr-only">Buscar tarefas</span><input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Buscar tarefas..." /></label><label className="task-order-select">Ordenar<select value={sortOrder} onChange={(event) => setSortOrder(event.target.value as "due" | "title")}><option value="due">Prazo</option><option value="title">Título</option></select></label><button className="primary-action" onClick={() => { setMutationError(null); setDialogOpen(true); }} type="button"><Plus size={16} /> NOVA TAREFA</button></div>
        <div className="task-reference-layout">
          <section className="task-reference-table panel" aria-labelledby="managed-tasks-title"><div className="task-reference-table-heading"><h2 id="managed-tasks-title">TAREFAS</h2><span>{sortedVisibleTasks.length} itens</span></div><div className="task-table-header"><span aria-hidden="true" /><span>Tarefa</span><span>Categoria</span><span>Prazo</span><span>Status</span><span>Progresso</span></div>
            {tasks.length === 0 ? <div className="tasks-empty-state"><span className="empty-task-icon"><Plus size={22} /></span><h3>Você ainda não tem tarefas</h3><p>Crie sua primeira tarefa para começar a organizar seu trabalho.</p><button className="primary-action" onClick={() => setDialogOpen(true)} type="button"><Plus size={16} /> CRIAR PRIMEIRA TAREFA</button></div> : sortedVisibleTasks.length === 0 ? <div className="tasks-empty-state compact"><h3>Nenhuma tarefa encontrada</h3><p>Altere os filtros ou tente buscar por outro termo.</p></div> : <div className="task-table-body">{sortedVisibleTasks.map((task) => <TaskReferenceRow key={task.id} task={task} saving={savingProgressId === task.id} onProgressChange={(progress) => void handleProgressChange(task, progress)} />)}</div>}
          </section>
          <aside className="task-reference-aside"><section className="panel task-create-prompt"><div className="panel-heading"><h2><CalendarDays size={17} /> CRIAR NOVA TAREFA</h2></div><p>Registre uma atividade e acompanhe seu progresso.</p><button className="primary-action" onClick={() => { setMutationError(null); setDialogOpen(true); }} type="button"><Plus size={16} /> CRIAR TAREFA</button></section><section className="panel task-reference-stats"><div className="panel-heading"><h2><ListTodo size={16} /> ESTATÍSTICAS</h2><span>{taskCounts.total} total</span></div><div className="task-status-donut" style={{ background: taskCounts.total ? `conic-gradient(#078ef4 0 ${pendingPercentage}%, #00d7b7 ${pendingPercentage}% 100%)` : "#102a3d" }}><div><strong>{taskCounts.total}</strong><span>Total</span></div></div><div className="task-stat-line"><span><i className="pending-dot" />Pendentes</span><strong>{taskCounts.total - taskCounts.completed}</strong></div><div className="task-stat-line"><span><i className="complete-dot" />Concluídas</span><strong>{taskCounts.completed}</strong></div><div className="task-completion-caption">Taxa de conclusão <strong>{dashboard.completionRate.toFixed(0)}%</strong></div><div className="report-track"><i style={{ width: `${dashboard.completionRate}%` }} /></div></section><section className="panel task-categories-panel"><div className="panel-heading"><h2><Tag size={16} /> CATEGORIAS</h2></div><div className="task-category-pills">{categories.length ? categories.slice(0, 6).map((category) => <button key={category} onClick={() => setQuery(category)} type="button">{category}<span>{tasks.filter((task) => task.category === category).length}</span></button>) : <span className="muted-copy">As categorias aparecem conforme você cria tarefas.</span>}</div></section></aside>
        </div>
        <section className="panel task-upcoming-panel"><div className="panel-heading"><h2>PRÓXIMAS TAREFAS</h2><button onClick={() => setFilter("all")} type="button">Ver todas <ChevronRight size={14} /></button></div>{tasks.filter((task) => task.dueAt && task.status !== "completed").sort((a, b) => new Date(a.dueAt).getTime() - new Date(b.dueAt).getTime()).slice(0, 3).map((task) => <div className="task-upcoming-row" key={task.id}><i className={`status-dot status-dot-${task.status}`} /><strong>{task.title}</strong><span>{task.dueLabel}</span></div>)}{!tasks.some((task) => task.dueAt && task.status !== "completed") && <p className="muted-copy">Nenhuma tarefa com prazo pendente.</p>}</section>
      </div>

      {dialogOpen && <CreateTaskDialog categories={categories} onClose={() => setDialogOpen(false)} onSubmit={handleCreateTask} />}
    </AppShell>
  );
}

function TaskReferenceRow({ task, saving, onProgressChange }: { task: TaskDto; saving: boolean; onProgressChange: (progress: number) => void }) {
  const progressOptions = [...new Set([0, 25, 50, 75, 100, task.progress])].sort((a, b) => a - b);
  return <div className={`task-table-row task-${task.status}`}>
    <span className={`task-table-checkbox ${task.status === "completed" ? "checked" : ""}`} aria-label={task.status === "completed" ? "Tarefa concluída" : "Tarefa pendente"}>{task.status === "completed" && <Check size={13} />}</span>
    <span className="task-table-title"><strong>{task.title}</strong>{task.description && <small>{task.description}</small>}</span>
    <span className="task-table-category">{task.category}</span>
    <span className="task-table-due"><CalendarDays size={14} />{task.dueLabel}</span>
    <span className={`managed-task-status status-${task.status}`}>{statusLabels[task.status]}</span>
    <div className="task-table-progress"><span>{task.progress}%</span><select aria-label={`Atualizar progresso de ${task.title}`} disabled={saving} value={task.progress} onChange={(event) => onProgressChange(Number(event.target.value))}>{progressOptions.map((progress) => <option key={progress} value={progress}>{progress}%</option>)}</select></div>
  </div>;
}

function CreateTaskDialog({ categories, onClose, onSubmit }: { categories: string[]; onClose: () => void; onSubmit: (input: CreateTaskInput) => Promise<void> }) {
  const [title, setTitle] = useState("");
  const [category, setCategory] = useState("");
  const [description, setDescription] = useState("");
  const [dueAt, setDueAt] = useState("");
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
    if (!cleanTitle) return setValidationError("Informe o título da tarefa.");
    if (cleanTitle.length > 120) return setValidationError("O título deve ter no máximo 120 caracteres.");
    if (!cleanCategory) return setValidationError("Informe uma categoria.");
    if (cleanCategory.length > 60) return setValidationError("A categoria deve ter no máximo 60 caracteres.");
    if (cleanDescription.length > 1000) return setValidationError("A descrição deve ter no máximo 1000 caracteres.");
    if (dueAt && Number.isNaN(new Date(dueAt).getTime())) return setValidationError("Informe uma data e hora válidas.");

    setValidationError(null);
    setSaving(true);
    try {
      await onSubmit({ title: cleanTitle, category: cleanCategory, description: cleanDescription || undefined, dueAt: dueAt || null });
    } catch {
      setValidationError("Não foi possível salvar a tarefa. Tente novamente.");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="task-dialog-overlay" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget && !saving) onClose(); }}>
      <section className="task-dialog panel" role="dialog" aria-modal="true" aria-labelledby="create-task-title">
        <div className="task-dialog-heading"><div><span className="eyebrow">NOVA ATIVIDADE</span><h2 id="create-task-title">Criar tarefa</h2></div><button onClick={onClose} disabled={saving} aria-label="Fechar formulário" type="button"><X size={18} /></button></div>
        <form onSubmit={(event) => void submit(event)} noValidate>
          <label>Título <span aria-hidden="true">*</span><input autoFocus maxLength={120} value={title} onChange={(event) => setTitle(event.target.value)} placeholder="Ex.: Revisar relatório mensal" required /></label>
          <label>Categoria <span aria-hidden="true">*</span><input list="task-categories" maxLength={60} value={category} onChange={(event) => setCategory(event.target.value)} placeholder="Ex.: Relatórios" required /><datalist id="task-categories">{categories.map((item) => <option key={item} value={item} />)}</datalist></label>
          <label>Descrição <small>(opcional)</small><textarea maxLength={1000} rows={3} value={description} onChange={(event) => setDescription(event.target.value)} placeholder="Adicione detalhes para esta tarefa" /></label>
          <label>Prazo <small>(opcional)</small><input type="datetime-local" value={dueAt} onChange={(event) => setDueAt(event.target.value)} /></label>
          {validationError && <p className="form-error" role="alert">{validationError}</p>}
          <div className="task-dialog-actions"><button className="secondary-action" disabled={saving} onClick={onClose} type="button">CANCELAR</button><button className="primary-action" disabled={saving} type="submit">{saving ? "SALVANDO…" : "CRIAR TAREFA"}</button></div>
        </form>
      </section>
    </div>
  );
}
