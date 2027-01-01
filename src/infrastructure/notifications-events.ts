import { listen } from "@tauri-apps/api/event";

export const ALLOWED_APP_ROUTES = [
  "/",
  "/tarefas",
  "/agenda",
  "/notificacoes",
  "/relatorios",
  "/configuracoes",
] as const;

export type AppRoute = (typeof ALLOWED_APP_ROUTES)[number];

export function isAllowedAppRoute(value: unknown): value is AppRoute {
  return typeof value === "string" && (ALLOWED_APP_ROUTES as readonly string[]).includes(value);
}

export function subscribeNotificationUpdates(onUpdate: () => void): () => void {
  if (typeof window === "undefined" || !window.__TAURI_INTERNALS__) {
    return () => {};
  }
  let disposed = false;
  let unlisten: (() => void) | null = null;
  void listen("notifications-updated", () => {
    if (!disposed) onUpdate();
  }).then((stop) => {
    if (disposed) stop();
    else unlisten = stop;
  }).catch(() => {
    // Ignore listener errors outside a live Tauri webview.
  });
  return () => {
    disposed = true;
    unlisten?.();
  };
}

export function subscribeRouteNavigation(onNavigate: (route: AppRoute) => void): () => void {
  if (typeof window === "undefined" || !window.__TAURI_INTERNALS__) {
    return () => {};
  }
  let disposed = false;
  let unlisten: (() => void) | null = null;
  void listen<string>("navigate-route", (event) => {
    if (!disposed && isAllowedAppRoute(event.payload)) {
      onNavigate(event.payload);
    }
  }).then((stop) => {
    if (disposed) stop();
    else unlisten = stop;
  }).catch(() => {
    // Ignore listener errors outside a live Tauri webview.
  });
  return () => {
    disposed = true;
    unlisten?.();
  };
}
