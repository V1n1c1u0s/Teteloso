/**
 * WebKit/WKWebView-safe date and time helpers.
 *
 * Safari / WKWebView (used by Tauri on macOS) returns `Invalid Date` for
 * space-separated timestamps like `"2026-12-25 18:00:00"`, and blindly
 * appending `"Z"` to local naive timestamps shifts them by the local UTC
 * offset. These helpers parse naive timestamps as local time and only apply
 * UTC/offset conversion when an explicit timezone suffix is present.
 */

const NAIVE_DATETIME_RE = /^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2})(?:\.\d+)?)?)?$/;
const HAS_TIMEZONE_RE = /(?:[zZ]|[+-]\d{2}:?\d{2})$/;

function pad(value: number): string {
  return String(value).padStart(2, "0");
}

export function parseAppDateTime(value: string | null | undefined): Date | null {
  if (!value) return null;
  const trimmed = value.trim();
  if (!trimmed) return null;

  if (HAS_TIMEZONE_RE.test(trimmed)) {
    const normalized = trimmed.includes("T") ? trimmed : trimmed.replace(" ", "T");
    const parsed = new Date(normalized);
    return Number.isNaN(parsed.getTime()) ? null : parsed;
  }

  const match = NAIVE_DATETIME_RE.exec(trimmed);
  if (match) {
    const year = Number(match[1]);
    const month = Number(match[2]);
    const day = Number(match[3]);
    const hour = match[4] ? Number(match[4]) : 0;
    const minute = match[5] ? Number(match[5]) : 0;
    const second = match[6] ? Number(match[6]) : 0;
    const parsed = new Date(year, month - 1, day, hour, minute, second, 0);
    if (
      parsed.getFullYear() !== year
      || parsed.getMonth() !== month - 1
      || parsed.getDate() !== day
      || parsed.getHours() !== hour
      || parsed.getMinutes() !== minute
      || parsed.getSeconds() !== second
    ) {
      return null;
    }
    return parsed;
  }

  const fallback = new Date(trimmed);
  return Number.isNaN(fallback.getTime()) ? null : fallback;
}

export function toDateTimeLocalValue(value: string | null | undefined): string {
  const parsed = parseAppDateTime(value);
  if (!parsed) return "";
  return `${parsed.getFullYear()}-${pad(parsed.getMonth() + 1)}-${pad(parsed.getDate())}T${pad(parsed.getHours())}:${pad(parsed.getMinutes())}`;
}

export function splitDateTimeLocal(value: string | null | undefined): { date: string; time: string } {
  const normalized = toDateTimeLocalValue(value);
  if (!normalized) return { date: "", time: "" };
  const [date = "", time = ""] = normalized.split("T");
  return { date, time };
}

export function localDateInputValue(date = new Date()): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/**
 * Combines separate `date` (YYYY-MM-DD) and `time` (HH:MM) inputs into a valid
 * `YYYY-MM-DDTHH:MM` value. If the user edits only the time while the date is
 * still empty, automatically fills today's date; if the user edits only the
 * date while the time is empty, defaults to a sensible local time (`18:00`, or
 * next hour if today is already past 17:00).
 */
export function mergeDateAndTime(
  nextDate: string,
  nextTime: string,
  now = new Date(),
): { value: string; date: string; time: string } {
  const cleanDate = nextDate.trim();
  const cleanTime = nextTime.trim();
  if (!cleanDate && !cleanTime) {
    return { value: "", date: "", time: "" };
  }
  const today = localDateInputValue(now);
  const resolvedDate = cleanDate || today;
  let resolvedTime = cleanTime;
  if (!resolvedTime) {
    if (resolvedDate === today && now.getHours() >= 18) {
      const nextHour = Math.min(23, now.getHours() + 1);
      resolvedTime = nextHour === now.getHours() ? "23:59" : `${pad(nextHour)}:00`;
    } else {
      resolvedTime = "18:00";
    }
  }
  const combined = `${resolvedDate}T${resolvedTime}`;
  if (!parseAppDateTime(combined)) {
    return { value: "", date: cleanDate, time: cleanTime };
  }
  return { value: combined, date: resolvedDate, time: resolvedTime };
}

export function formatLocalIsoDateTime(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;
}

export function defaultEventSlot(baseDate: Date, now = new Date()): { startsAt: string; endsAt: string } {
  const start = new Date(baseDate.getFullYear(), baseDate.getMonth(), baseDate.getDate(), 9, 0, 0, 0);
  if (sameCalendarDay(baseDate, now)) {
    const nextHour = now.getHours() + 1;
    if (nextHour <= 22) {
      start.setHours(nextHour, 0, 0, 0);
    } else {
      start.setDate(start.getDate() + 1);
      start.setHours(9, 0, 0, 0);
    }
  }
  const end = new Date(start.getTime() + 60 * 60_000);
  return {
    startsAt: toDateTimeLocalValue(formatLocalIsoDateTime(start)),
    endsAt: toDateTimeLocalValue(formatLocalIsoDateTime(end)),
  };
}

export function addHoursToLocalInput(value: string, hours = 1): string {
  const parsed = parseAppDateTime(value);
  if (!parsed) return "";
  return toDateTimeLocalValue(formatLocalIsoDateTime(new Date(parsed.getTime() + hours * 60 * 60_000)));
}

export function sameCalendarDay(left: Date, right: Date): boolean {
  return (
    left.getFullYear() === right.getFullYear()
    && left.getMonth() === right.getMonth()
    && left.getDate() === right.getDate()
  );
}

export function formatTimeHm(date: Date): string {
  return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function formatDayMonth(date: Date): string {
  return `${pad(date.getDate())}/${pad(date.getMonth() + 1)}`;
}

export function formatCompactTaskDue(dueAt: string | null | undefined, fallbackLabel: string, now = new Date()): string {
  const parsed = parseAppDateTime(dueAt);
  if (!parsed) {
    if (/^\d{2}\/\d{2}\/\d{4}/.test(fallbackLabel)) {
      const timePart = fallbackLabel.slice(11, 16);
      return timePart ? `${fallbackLabel.slice(0, 5)} ${timePart}` : fallbackLabel.slice(0, 5);
    }
    return fallbackLabel || "Sem prazo";
  }

  const time = formatTimeHm(parsed);
  if (sameCalendarDay(parsed, now)) return `Hoje ${time}`;
  const tomorrow = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  if (sameCalendarDay(parsed, tomorrow)) return `Amanhã ${time}`;
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
  if (sameCalendarDay(parsed, yesterday)) return `Ontem ${time}`;
  return `${formatDayMonth(parsed)} ${time}`;
}

export function formatNotificationDateTime(value: string | null | undefined, now = new Date(), compact = false): string {
  const parsed = parseAppDateTime(value);
  if (!parsed) return value ?? "";
  const time = formatTimeHm(parsed);
  if (sameCalendarDay(parsed, now)) return compact ? time : `Hoje, ${time}`;
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
  if (sameCalendarDay(parsed, yesterday)) return compact ? formatDayMonth(parsed) : `Ontem, ${time}`;
  return compact ? formatDayMonth(parsed) : `${formatDayMonth(parsed)}, ${time}`;
}

export function formatFullDateTimePtBr(value: string | null | undefined): string {
  const parsed = parseAppDateTime(value);
  if (!parsed) return value ?? "Data indisponível";
  return `${pad(parsed.getDate())}/${pad(parsed.getMonth() + 1)}/${parsed.getFullYear()}, ${formatTimeHm(parsed)}`;
}

/**
 * Compute an aligned hour axis range [startHour, endHour] (inclusive, 2h steps)
 * covering the default 08:00–20:00 business window and automatically expanding
 * when any event falls earlier or later.
 */
export function computeAgendaHourBounds(events: ReadonlyArray<{ startsAt: string; endsAt: string }>): { startHour: number; endHour: number; hours: number[] } {
  let minHour = 8;
  let maxHour = 20;

  for (const event of events) {
    const start = parseAppDateTime(event.startsAt);
    const end = parseAppDateTime(event.endsAt);
    if (start) {
      minHour = Math.min(minHour, start.getHours());
    }
    if (end) {
      const endCeil = end.getMinutes() > 0 || end.getSeconds() > 0 ? end.getHours() + 1 : end.getHours();
      maxHour = Math.max(maxHour, Math.min(24, endCeil));
    }
  }

  // Round to even boundaries so 2-hour gridlines stay clean and evenly spaced
  const startHour = Math.max(0, Math.floor(minHour / 2) * 2);
  const endHour = Math.min(24, Math.max(startHour + 2, Math.ceil(maxHour / 2) * 2));
  const hours: number[] = [];
  for (let hour = startHour; hour <= endHour; hour += 2) {
    hours.push(hour);
  }
  return { startHour, endHour, hours };
}
