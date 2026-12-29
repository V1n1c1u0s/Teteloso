export type ThemePreference = "Claro" | "Escuro" | "Automático";
export type IconStylePreference = "Modernos" | "Clássicos";

export interface LocalPreferences {
  launchAtLogin: boolean;
  minimizeToTray: boolean;
  reminders: boolean;
  theme: ThemePreference;
  accent: string;
  iconStyle: IconStylePreference;
}

export const allowedThemes: readonly ThemePreference[] = ["Claro", "Escuro", "Automático"];
export const allowedIconStyles: readonly IconStylePreference[] = ["Modernos", "Clássicos"];
export const accentColors: readonly string[] = [
  "#078ef4",
  "#00d3b7",
  "#8c64ff",
  "#ff435d",
  "#f6bd49",
  "#11c99b",
];

export const defaultPreferences: LocalPreferences = {
  launchAtLogin: false,
  minimizeToTray: true,
  reminders: true,
  theme: "Escuro",
  accent: "#078ef4",
  iconStyle: "Modernos",
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isAllowedTheme(value: unknown): value is ThemePreference {
  return typeof value === "string" && (allowedThemes as readonly string[]).includes(value);
}

function isAllowedIconStyle(value: unknown): value is IconStylePreference {
  return typeof value === "string" && (allowedIconStyles as readonly string[]).includes(value);
}

function isAllowedAccent(value: unknown): value is string {
  return typeof value === "string" && accentColors.includes(value);
}

/**
 * Strictly validates device-local preferences loaded from `localStorage`.
 * Any malformed JSON, unexpected type, or disallowed CSS accent falls back per-field
 * to `defaultPreferences` so untrusted storage values can never inject CSS or crash rendering.
 */
export function parseLocalPreferences(raw: string | null): LocalPreferences {
  if (!raw) {
    return { ...defaultPreferences };
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return { ...defaultPreferences };
  }

  if (!isRecord(parsed)) {
    return { ...defaultPreferences };
  }

  return {
    launchAtLogin:
      typeof parsed.launchAtLogin === "boolean"
        ? parsed.launchAtLogin
        : defaultPreferences.launchAtLogin,
    minimizeToTray:
      typeof parsed.minimizeToTray === "boolean"
        ? parsed.minimizeToTray
        : defaultPreferences.minimizeToTray,
    reminders:
      typeof parsed.reminders === "boolean" ? parsed.reminders : defaultPreferences.reminders,
    theme: isAllowedTheme(parsed.theme) ? parsed.theme : defaultPreferences.theme,
    accent: isAllowedAccent(parsed.accent) ? parsed.accent : defaultPreferences.accent,
    iconStyle: isAllowedIconStyle(parsed.iconStyle)
      ? parsed.iconStyle
      : defaultPreferences.iconStyle,
  };
}
