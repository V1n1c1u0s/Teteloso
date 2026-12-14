"use client";

import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import { Plus, Search, X } from "lucide-react";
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
  const visibleTasks = useMemo(() => {
    const normalizedQuery = query.trim().toLocaleLowerCase("pt-BR");
    return tasks.filter((task) => {
      const matchesStatus = filter === "all" || task.status === filter;
      const matchesQuery = !normalizedQuery || `${task.title} ${task.category} ${task.description ?? ""}`.toLocaleLowerCase("pt-BR").includes(normalizedQuery);
      return matchesStatus && matchesQuery;
    });
  }, [filter, query, tasks]);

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
      <div className="tasks-page-content">
        <section className="tasks-page-heading panel">
          <div>
            <span className="eyebrow">GERENCIAMENTO DE TAREFAS</span>
            <h2>Suas tarefas, em um só lugar</h2>
            <p>Organize atividades, acompanhe o progresso e mantenha os prazos sob controle.</p>
          </div>
          <button className="primary-action" onClick={() => { setMutationError(null); setDialogOpen(true); }} type="button"><Plus size={17} /> NOVA TAREFA</button>
        </section>

        {mutationError && <div className="load-error" role="alert">{mutationError}</div>}
        {successMessage && <p className="success-message" role="status">{successMessage}</p>}

        <section className="task-summary-grid" aria-label="Resumo das tarefas">
          <SummaryCard label="TOTAL DE TAREFAS" value={taskCounts.total} tone="blue" />
          <SummaryCard label="EM ANDAMENTO" value={taskCounts.inProgress} tone="cyan" />
          <SummaryCard label="CONCLUÍDAS" value={taskCounts.completed} tone="green" />
          <SummaryCard label="ATRASADAS" value={taskCounts.overdue} tone="red" />
        </section>

        <section className="managed-tasks-panel panel" aria-labelledby="managed-tasks-title">
          <div className="managed-tasks-heading">
            <div><h2 id="managed-tasks-title">LISTA DE TAREFAS</h2><span>{visibleTasks.length} {visibleTasks.length === 1 ? "tarefa" : "tarefas"}</span></div>
            <label className="task-search"><Search size={16} /><span className="sr-only">Buscar tarefas</span><input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Buscar por título, categoria..." /></label>
          </div>

          <div className="task-filter-tabs" role="group" aria-label="Filtrar tarefas por status">
            {(Object.keys(filterLabels) as StatusFilter[]).map((status) => <button className={filter === status ? "selected" : ""} key={status} onClick={() => setFilter(status)} type="button">{filterLabels[status]}</button>)}
          </div>

          {tasks.length === 0 ? (
            <div className="tasks-empty-state"><span className="empty-task-icon"><Plus size={22} /></span><h3>Você ainda não tem tarefas</h3><p>Crie sua primeira tarefa para começar a organizar seu trabalho.</p><button className="primary-action" onClick={() => setDialogOpen(true)} type="button"><Plus size={16} /> CRIAR PRIMEIRA TAREFA</button></div>
          ) : visibleTasks.length === 0 ? (
            <div className="tasks-empty-state compact"><h3>Nenhuma tarefa encontrada</h3><p>Altere os filtros ou tente buscar por outro termo.</p></div>
          ) : (
            <div className="managed-task-list">
              {visibleTasks.map((task) => <ManagedTaskRow key={task.id} task={task} saving={savingProgressId === task.id} onProgressChange={(progress) => void handleProgressChange(task, progress)} />)}
            </div>
          )}
        </section>
      </div>

      {dialogOpen && <CreateTaskDialog categories={categories} onClose={() => setDialogOpen(false)} onSubmit={handleCreateTask} />}
    </AppShell>
  );
}

function SummaryCard({ label, value, tone }: { label: string; value: number; tone: string }) {
  return <article className={`task-summary-card panel summary-${tone}`}><span>{label}</span><strong>{new Intl.NumberFormat("pt-BR").format(value)}</strong></article>;
}

function ManagedTaskRow({ task, saving, onProgressChange }: { task: TaskDto; saving: boolean; onProgressChange: (progress: number) => void }) {
  const progressOptions = [...new Set([0, 25, 50, 75, 100, task.progress])].sort((a, b) => a - b);
  return (
    <article className={`managed-task-row task-${task.status}`}>
      <div className="managed-task-copy">
        <div className="managed-task-title"><h3>{task.title}</h3><span className={`managed-task-status status-${task.status}`}>{statusLabels[task.status]}</span></div>
        {task.description && <p>{task.description}</p>}
        <div className="managed-task-meta"><span>{task.category}</span><span>{task.dueLabel}</span></div>
      </div>
      <div className="managed-task-progress">
        <div className="task-progress"><div><span style={{ width: `${task.progress}%` }} /></div><small>{task.progress}%</small></div>
        <label>Atualizar progresso
          <select aria-label={`Progresso de ${task.title}`} disabled={saving} value={task.progress} onChange={(event) => onProgressChange(Number(event.target.value))}>
            {progressOptions.map((progress) => <option key={progress} value={progress}>{progress}%</option>)}
          </select>
        </label>
      </div>
    </article>
  );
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
