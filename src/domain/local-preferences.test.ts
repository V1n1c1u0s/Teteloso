import { describe, expect, it } from "vitest";
import {
  accentColors,
  defaultPreferences,
  parseLocalPreferences,
} from "@/domain/local-preferences";

describe("parseLocalPreferences", () => {
  it("returns defaults for null, empty, or corrupted JSON", () => {
    expect(parseLocalPreferences(null)).toEqual(defaultPreferences);
    expect(parseLocalPreferences("")).toEqual(defaultPreferences);
    expect(parseLocalPreferences("{not-json")).toEqual(defaultPreferences);
  });

  it("returns defaults for non-object JSON payloads", () => {
    for (const payload of ["null", "42", '"Escuro"', "true", "[]", '["#078ef4"]']) {
      expect(parseLocalPreferences(payload)).toEqual(defaultPreferences);
    }
  });

  it("accepts a complete valid preference payload", () => {
    const valid = {
      launchAtLogin: true,
      minimizeToTray: false,
      reminders: false,
      theme: "Claro",
      accent: accentColors[2],
      iconStyle: "Clássicos",
    };
    expect(parseLocalPreferences(JSON.stringify(valid))).toEqual(valid);
  });

  it("rejects CSS injection strings in accent and invalid enum or primitive types per field", () => {
    const malicious = {
      launchAtLogin: "yes",
      minimizeToTray: 0,
      reminders: false,
      theme: 12345,
      accent: "red; background: url(https://evil.example/x.png)",
      iconStyle: { toLowerCase: "nope" },
    };
    expect(parseLocalPreferences(JSON.stringify(malicious))).toEqual({
      ...defaultPreferences,
      reminders: false,
    });
  });

  it("preserves valid partial overrides while defaulting missing fields", () => {
    expect(
      parseLocalPreferences(JSON.stringify({ theme: "Automático", accent: "#00d3b7" })),
    ).toEqual({
      ...defaultPreferences,
      theme: "Automático",
      accent: "#00d3b7",
    });
  });
});
