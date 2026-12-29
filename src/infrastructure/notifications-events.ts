import { listen } from "@tauri-apps/api/event";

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

export function subscribeRouteNavigation(onNavigate: (route: string) => void): () => void {
  if (typeof window === "undefined" || !window.__TAURI_INTERNALS__) {
    return () => {};
  }
  let disposed = false;
  let unlisten: (() => void) | null = null;
  void listen<string>("navigate-route", (event) => {
    if (!disposed && typeof event.payload === "string" && event.payload.startsWith("/")) {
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
