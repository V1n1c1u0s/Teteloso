"use client";

import { useEffect, useMemo, useState, type ReactNode } from "react";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import {
  Activity, Bell, CalendarDays, ChartColumn, ChevronRight, Clock3, Command,
  Home, ListTodo, MoreVertical, Search, Settings, X,
} from "lucide-react";
import type { SystemHealthDto } from "@/domain/dashboard-dto";
import { isBrowserDemoMode } from "@/infrastructure/dashboard-gateway-factory";
import { subscribeRouteNavigation } from "@/infrastructure/notifications-events";
import { useAppData } from "@/presentation/components/app-data-provider";

const navigation = [
  { label: "Dashboard", icon: Home, href: "/" },
  { label: "Agenda", icon: CalendarDays, href: "/agenda" },
  { label: "Tarefas", icon: ListTodo, href: "/tarefas" },
  { label: "Notificações", icon: Bell, href: "/notificacoes" },
  { label: "Relatórios", icon: ChartColumn, href: "/relatorios" },
  { label: "Configurações", icon: Settings, href: "/configuracoes" },
] as const;

export type ScreenName = "Dashboard" | "Tarefas" | "Agenda" | "Notificações" | "Relatórios" | "Configurações";

const routeToScreen: Record<string, ScreenName> = {
  "/": "Dashboard",
  "/tarefas": "Tarefas",
  "/agenda": "Agenda",
  "/notificacoes": "Notificações",
  "/relatorios": "Relatórios",
  "/configuracoes": "Configurações",
};

const screenDetails: Record<ScreenName, { icon: typeof Home; subtitle: string; slug: string }> = {
  Dashboard: { icon: Home, subtitle: "VISÃO GERAL DO SISTEMA", slug: "dashboard" },
  Tarefas: { icon: ListTodo, subtitle: "Gerencie suas tarefas e mantenha o foco no que importa", slug: "tasks" },
  Agenda: { icon: CalendarDays, subtitle: "Organize seus compromissos e mantenha suas tarefas em dia", slug: "agenda" },
  Notificações: { icon: Bell, subtitle: "Acompanhe seus alertas e lembretes", slug: "notifications" },
  Relatórios: { icon: ChartColumn, subtitle: "Visualize seu progresso e estatísticas", slug: "reports" },
  Configurações: { icon: Settings, subtitle: "Personalize o Teteloso do seu jeito", slug: "settings" },
};

const searchPlaceholders: Record<ScreenName, string> = {
  Dashboard: "Buscar tarefas, relatórios...",
  Tarefas: "Buscar tarefas...",
  Agenda: "Buscar eventos...",
  Notificações: "Buscar notificações...",
  Relatórios: "Buscar relatórios...",
  Configurações: "Buscar configurações...",
};

type SearchResult = { id: string; title: string; subtitle: string; href: string; kind: "task" | "event" | "notification" };

function resolveScreenName(pathname: string | null): ScreenName {
  if (!pathname || pathname === "/") return "Dashboard";
  const normalized = pathname.endsWith("/") && pathname.length > 1 ? pathname.slice(0, -1) : pathname;
  return routeToScreen[normalized] ?? "Dashboard";
}

export function AppShell({ children }: { children: ReactNode }) {
  const router = useRouter();
  const pathname = usePathname();
  const { dashboard } = useAppData();
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchTerm, setSearchTerm] = useState("");
  const [now, setNow] = useState<Date | null>(null);
  const [demoMode, setDemoMode] = useState(false);

  const activeView = resolveScreenName(pathname);
  const notifications = dashboard?.notifications ?? [];
  const searchableTasks = useMemo(
    () => (dashboard ? [...dashboard.tasks, ...dashboard.upcomingTasks] : []),
    [dashboard],
  );
  const searchableEvents = dashboard?.events ?? [];
  const unreadCount = notifications.filter(({ isRead }) => !isRead).length;

  const searchResults = useMemo<SearchResult[]>(() => {
    const uniqueTasks = [...new Map(searchableTasks.map((task) => [task.id, task])).values()]
      .map((task) => ({ id: task.id, title: task.title, subtitle: task.category, href: "/tarefas", kind: "task" as const }));
    const events = searchableEvents.map((event) => ({ id: event.id, title: event.title, subtitle: event.category, href: "/agenda", kind: "event" as const }));
    const notices = notifications.map((notification) => ({ id: notification.id, title: notification.title, subtitle: notification.message, href: "/notificacoes", kind: "notification" as const }));
    const query = searchTerm.trim().toLocaleLowerCase("pt-BR");
    return [...uniqueTasks, ...events, ...notices].filter((item) => `${item.title} ${item.subtitle}`.toLocaleLowerCase("pt-BR").includes(query));
  }, [notifications, searchTerm, searchableEvents, searchableTasks]);

  useEffect(() => {
    setDemoMode(isBrowserDemoMode());
    setNow(new Date());
    const timer = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => subscribeRouteNavigation((route) => {
    router.push(route);
  }), [router]);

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
  const { icon: ViewIcon, subtitle, slug } = screenDetails[activeView];
  const isDashboard = activeView === "Dashboard";

  return (
    <main className={`app-shell view-${slug}`}>
      <aside className="sidebar">
        <Link className="brand-lockup" href="/" aria-label="teteloso — início">
          <img src="/assets/brand/brand-lockup-teteloso.webp" alt="teteloso" width={204} height={64} decoding="sync" fetchPriority="high" />
        </Link>

        <nav className="primary-nav" aria-label="Navegação principal">
          {navigation.map(({ label, icon: Icon, href }) => {
            const active = label === activeView;
            return (
              <Link className={`nav-link ${active ? "active" : ""}`} href={href} key={label} aria-current={active ? "page" : undefined}>
                <Icon size={19} strokeWidth={1.8} />
                <span>{label}</span>
              </Link>
            );
          })}
        </nav>

        {demoMode && (
          <div className="demo-mode-banner" data-testid="demo-mode-banner" role="status">
            <strong>Modo demonstração</strong>
            <span>Alterações em memória não são salvas localmente.</span>
          </div>
        )}

        <SystemStatus health={dashboard?.systemHealth ?? null} />

        <button className="profile-card" type="button">
          <span className="profile-avatar"><img src="/assets/brand/brand-mascot-genie.webp" alt="" width={44} height={44} decoding="sync" /></span>
          <span className="profile-copy"><strong>admin.sys</strong><small>ADMINISTRADOR</small></span>
          <span className="online-dot" />
          <MoreVertical className="profile-menu" size={16} />
        </button>
      </aside>

      <section className="workspace">
        <header className="topbar">
          <div className="view-heading">
            <span className="view-icon"><ViewIcon size={20} /></span>
            <div className={isDashboard ? "heading-inline" : "heading-stacked"}>
              <h1>{isDashboard ? "DASHBOARD" : activeView}</h1>
              <span>{subtitle}</span>
            </div>
          </div>
          <button className="search-trigger" onClick={() => setSearchOpen(true)} type="button">
            <Search size={16} /><span>{searchPlaceholders[activeView]}</span><kbd>CTRL <b>+</b> K</kbd>
          </button>
          <Link className="icon-button notification-button" aria-label="Notificações" href="/notificacoes"><Bell size={18} />{unreadCount > 0 && <i />}</Link>
          <Link className="icon-button" aria-label="Relatórios e atividade" href="/relatorios"><Activity size={18} /></Link>
          <div className="clock-block"><strong>{now ? now.toLocaleTimeString("pt-BR", { hour12: false }) : "--:--:--"}</strong><span>{now ? now.toLocaleDateString("pt-BR") : "--/--/----"}</span></div>
        </header>
        {children}
      </section>

      {searchOpen && <SearchDialog term={searchTerm} results={searchResults} onTermChange={setSearchTerm} onClose={closeSearch} />}
    </main>
  );
}

function SystemStatus({ health }: { health: SystemHealthDto | null }) {
  const dbLabel = !health ? "CARREGANDO" : health.databaseStatus === "available" ? "ONLINE" : "OFFLINE";
  const dbPositive = health?.databaseStatus === "available";
  return (
    <section className="system-status panel" aria-labelledby="system-status-title">
      <h2 id="system-status-title">STATUS DO SISTEMA</h2>
      <StatusRow label="Servidor" value="LOCAL" positive />
      <StatusRow label="Banco de Dados" value={dbLabel} positive={dbPositive} />
      <StatusRow label="Conexão" value="LOCAL" positive />
      <StatusRow label="Último Backup" value={health ? health.lastBackup ?? "Sem registro" : "—"} />
      <StatusRow label="Versão" value={health ? `v${health.appVersion}` : "—"} />
    </section>
  );
}

function StatusRow({ label, value, positive = false }: { label: string; value: string; positive?: boolean }) {
  return <div className="status-row"><span>{label}</span><strong className={positive ? "positive" : ""}>{value}</strong></div>;
}

function SearchDialog({ term, results, onTermChange, onClose }: { term: string; results: SearchResult[]; onTermChange: (value: string) => void; onClose: () => void }) {
  return (
    <div className="search-overlay" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) onClose(); }}>
      <section className="search-dialog" role="dialog" aria-modal="true" aria-label="Busca global">
        <div className="search-dialog-input"><Search size={19} /><input autoFocus placeholder="Buscar tarefas, relatórios..." value={term} onChange={(event) => onTermChange(event.target.value)} /><kbd>ESC</kbd><button onClick={onClose} aria-label="Fechar busca" type="button"><X size={18} /></button></div>
        <div className="search-results"><span className="search-caption">RESULTADOS</span>{results.length ? results.slice(0, 8).map((result) => {
          const Icon = result.kind === "event" ? CalendarDays : result.kind === "notification" ? Bell : ListTodo;
          return <Link href={result.href} key={`${result.kind}-${result.id}`} onClick={onClose}><Icon size={17} /><span>{result.title}<small>{result.subtitle}</small></span><ChevronRight size={15} /></Link>;
        }) : <p>Nenhum resultado encontrado.</p>}</div>
        <footer><span><Command size={13} /> + K para abrir a busca</span><span><Clock3 size={13} /> Busca local</span></footer>
      </section>
    </div>
  );
}
