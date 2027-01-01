import { describe, expect, it } from "vitest";
import { ALLOWED_APP_ROUTES, isAllowedAppRoute } from "@/infrastructure/notifications-events";

describe("isAllowedAppRoute", () => {
  it("accepts all six known internal app routes", () => {
    for (const route of ALLOWED_APP_ROUTES) {
      expect(isAllowedAppRoute(route)).toBe(true);
    }
  });

  it("rejects protocol-relative URLs, query payloads, unknown routes, and non-strings", () => {
    for (const rejected of [
      "//evil.example/phish",
      "///evil.example",
      "/tarefas?next=https://evil.example",
      "/notificacoes#extra",
      "/unknown",
      "https://github.com/V1n1c1u0s/Teteloso",
      "javascript:alert(1)",
      "",
      null,
      undefined,
      42,
      { route: "/tarefas" },
    ]) {
      expect(isAllowedAppRoute(rejected)).toBe(false);
    }
  });
});
