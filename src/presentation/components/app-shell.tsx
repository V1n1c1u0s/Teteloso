"use client";

import { useEffect, useMemo, useState, type ReactNode } from "react";
import Link from "next/link";
import {
  Bell, CalendarDays, ChartNoAxesCombined, ChevronRight, Clock3, Command,
  FileBarChart2, Home, ListTodo, Search, Settings, SlidersHorizontal, UsersRound, X,
} from "lucide-react";
import type { NotificationDto, SystemHealthDto, TaskDto } from "@/domain/dashboard-dto";

const navigation = [
  { label: "Dashboard", icon: Home, href: "/" },
  { label: "Tarefas", icon: ListTodo, href: "/tarefas" },
  { label: "Agenda", icon: CalendarDays, href: "/agenda" },
  { label: "Notificações", icon: Bell, href: "/notificacoes" },
  { label: "Relatórios", icon: FileBarChart2, href: "/relatorios" },
  { label: "Configurações", icon: Settings, href: "/configuracoes" },
];

export type ScreenName = "Dashboard" | "Tarefas" | "Agenda" | "Notificações" | "Relatórios" | "Configurações";

const screenDetails: Record<ScreenName, { icon: typeof Home; subtitle: string }> = {
  Dashboard: { icon: Home, subtitle: "VISÃO GERAL DO SISTEMA" },
  Tarefas: { icon: ListTodo, subtitle: "GERENCIE SUAS TAREFAS" },
  Agenda: { icon: CalendarDays, subtitle: "ORGANIZE SEUS PRAZOS" },
  Notificações: { icon: Bell, subtitle: "ACOMPANHE SEUS ALERTAS" },
  Relatórios: { icon: ChartNoAxesCombined, subtitle: "VISUALIZE SEU PROGRESSO" },
  Configurações: { icon: Settings, subtitle: "PERSONALIZE O TETELOSO" },
};

interface AppShellProps {
  activeView: ScreenName;
  systemHealth: SystemHealthDto;
  notifications: NotificationDto[];
  searchableTasks: TaskDto[];
  children: ReactNode;
}

export function AppShell({ activeView, systemHealth, notifications, searchableTasks, children }: AppShellProps) {
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchTerm, setSearchTerm] = useState("");
  const [now, setNow] = useState(new Date());
  const unreadCount = notifications.filter(({ isRead }) => !isRead).length;
  const searchResults = useMemo(() => {
    const uniqueTasks = [...new Map(searchableTasks.map((task) => [task.id, task])).values()];
    const query = searchTerm.trim().toLocaleLowerCase("pt-BR");
    return uniqueTasks.filter((task) => `${task.title} ${task.category}`.toLocaleLowerCase("pt-BR").includes(query));
  }, [searchTerm, searchableTasks]);

  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setSearchOpen(true);
      }
      if (event.key === "Escape") setSearchOpen(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const closeSearch = () => {
    setSearchOpen(false);
    setSearchTerm("");
  };
  const { icon: ViewIcon, subtitle } = screenDetails[activeView];

  return (
    <main className="app-shell">
      <aside className="sidebar">
        <Link className="brand-lockup" href="/" aria-label="teteloso — início">
          <img src="/assets/brand/brand-lockup-teteloso.svg" alt="teteloso" />
        </Link>

        <nav className="primary-nav" aria-label="Navegação principal">
          {navigation.map(({ label, icon: Icon, href }) => {
            const active = label === activeView;
            return (
              <Link className={`nav-link ${active ? "active" : ""}`} href={href} key={label} aria-current={active ? "page" : undefined}>
                <Icon size={19} strokeWidth={1.8} />
                <span>{label}</span>
                {label === "Notificações" && unreadCount > 0 && <span className="nav-count">{unreadCount}</span>}
              </Link>
            );
          })}
        </nav>

        <SystemStatus health={systemHealth} />

        <button className="profile-card" type="button">
          <span className="profile-avatar"><UsersRound size={21} /></span>
          <span className="profile-copy"><strong>admin.sys</strong><small>ADMINISTRADOR</small></span>
          <span className="online-dot" />
          <SlidersHorizontal className="profile-menu" size={17} />
        </button>
      </aside>

      <section className="workspace">
        <header className="topbar">
          <div className="view-heading">
            <span className="view-icon"><ViewIcon size={20} /></span>
            <div><h1>{activeView.toUpperCase()}</h1><span>{subtitle}</span></div>
          </div>
          <button className="search-trigger" onClick={() => setSearchOpen(true)} type="button">
            <Search size={17} /><span>Buscar tarefas e categorias...</span><kbd>CTRL <b>+</b> K</kbd>
          </button>
          <button className="icon-button notification-button" aria-label="Notificações" type="button"><Bell size={19} />{unreadCount > 0 && <i />}</button>
          <button className="icon-button" aria-label="Preferências rápidas" type="button"><SlidersHorizontal size={18} /></button>
          <div className="clock-block"><strong>{now.toLocaleTimeString("pt-BR", { hour12: false })}</strong><span>{now.toLocaleDateString("pt-BR")}</span></div>
        </header>
        {children}
      </section>

      {searchOpen && <SearchDialog term={searchTerm} results={searchResults} onTermChange={setSearchTerm} onClose={closeSearch} />}
    </main>
  );
}

function SystemStatus({ health }: { health: SystemHealthDto }) {
  return (
    <section className="system-status panel" aria-labelledby="system-status-title">
      <h2 id="system-status-title">STATUS DO SISTEMA</h2>
      <StatusRow label="Modo de execução" value="LOCAL" />
      <StatusRow label="Banco de Dados" value={health.databaseStatus === "available" ? "ONLINE" : "OFFLINE"} positive={health.databaseStatus === "available"} />
      <StatusRow label="Conexão" value="N/D" />
      <StatusRow label="Último Backup" value={health.lastBackup ?? "Sem registro"} />
      <StatusRow label="Versão" value={`v${health.appVersion}`} />
    </section>
  );
}

function StatusRow({ label, value, positive = false }: { label: string; value: string; positive?: boolean }) {
  return <div className="status-row"><span>{label}</span><strong className={positive ? "positive" : ""}>{value}</strong></div>;
}

function SearchDialog({ term, results, onTermChange, onClose }: { term: string; results: TaskDto[]; onTermChange: (value: string) => void; onClose: () => void }) {
  return (
    <div className="search-overlay" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) onClose(); }}>
      <section className="search-dialog" role="dialog" aria-modal="true" aria-label="Busca global">
        <div className="search-dialog-input"><Search size={19} /><input autoFocus placeholder="Buscar tarefas e categorias..." value={term} onChange={(event) => onTermChange(event.target.value)} /><kbd>ESC</kbd><button onClick={onClose} aria-label="Fechar busca" type="button"><X size={18} /></button></div>
        <div className="search-results"><span className="search-caption">RESULTADOS</span>{results.length ? results.slice(0, 6).map((task) => <button key={task.id} onClick={onClose} type="button"><ListTodo size={17} /><span>{task.title}<small>{task.category}</small></span><ChevronRight size={15} /></button>) : <p>Nenhum resultado encontrado.</p>}</div>
        <footer><span><Command size={13} /> + K para abrir a busca</span><span><Clock3 size={13} /> Busca local</span></footer>
      </section>
    </div>
  );
}
