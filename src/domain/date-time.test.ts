import { describe, expect, it } from "vitest";
import {
  addHoursToLocalInput,
  computeAgendaHourBounds,
  defaultEventSlot,
  formatCompactTaskDue,
  formatNotificationDateTime,
  mergeDateAndTime,
  parseAppDateTime,
  splitDateTimeLocal,
  toDateTimeLocalValue,
} from "@/domain/date-time";

describe("date-time helpers (WebKit/WKWebView safe)", () => {
  it("parses space-separated and T-separated naive timestamps as local time without UTC shift", () => {
    const withSpace = parseAppDateTime("2026-12-25 17:30:00");
    const withT = parseAppDateTime("2026-12-25T17:30");

    expect(withSpace).not.toBeNull();
    expect(withT).not.toBeNull();
    expect(withSpace?.getFullYear()).toBe(2026);
    expect(withSpace?.getMonth()).toBe(11);
    expect(withSpace?.getDate()).toBe(25);
    expect(withSpace?.getHours()).toBe(17);
    expect(withSpace?.getMinutes()).toBe(30);
    expect(withSpace?.getTime()).toBe(withT?.getTime());
  });

  it("rejects impossible calendar dates and malformed strings", () => {
    expect(parseAppDateTime("2026-02-30T10:00")).toBeNull();
    expect(parseAppDateTime("not-a-date")).toBeNull();
    expect(parseAppDateTime("")).toBeNull();
  });

  it("normalizes space-separated timestamps into datetime-local input format", () => {
    expect(toDateTimeLocalValue("2026-12-25 08:05:00")).toBe("2026-12-25T08:05");
    expect(toDateTimeLocalValue("2026-12-25T14:45:30")).toBe("2026-12-25T14:45");
    expect(toDateTimeLocalValue(null)).toBe("");
  });

  it("preserves exact configured time in compact task due labels including overdue tasks", () => {
    const now = new Date(2025, 4, 24, 14, 32, 0);
    expect(formatCompactTaskDue("2025-05-24T17:00:00", "Hoje 17:00", now)).toBe("Hoje 17:00");
    expect(formatCompactTaskDue("2025-05-25T09:15:00", "Amanhã 09:15", now)).toBe("Amanhã 09:15");
    expect(formatCompactTaskDue("2025-05-23T11:30:00", "Atrasada", now)).toBe("Ontem 11:30");
    expect(formatCompactTaskDue("2025-05-20T16:45:00", "Atrasada", now)).toBe("20/05 16:45");
    expect(formatCompactTaskDue("", "Sem prazo", now)).toBe("Sem prazo");
  });

  it("formats local notification timestamps without shifting by local timezone offset", () => {
    const now = new Date(2025, 4, 24, 17, 40, 0);
    expect(formatNotificationDateTime("2025-05-24 17:24:00", now, false)).toBe("Hoje, 17:24");
    expect(formatNotificationDateTime("2025-05-24T17:24:00", now, true)).toBe("17:24");
  });

  it("computes default event slots and shifts end time cleanly", () => {
    const now = new Date(2025, 4, 24, 14, 32, 0);
    const slot = defaultEventSlot(new Date(2025, 4, 24), now);
    expect(slot).toEqual({ startsAt: "2025-05-24T15:00", endsAt: "2025-05-24T16:00" });
    expect(addHoursToLocalInput("2025-05-24T23:30", 1)).toBe("2025-05-25T00:30");
  });

  it("keeps default 08:00–20:00 bounds and expands dynamically for early or late events", () => {
    expect(computeAgendaHourBounds([
      { startsAt: "2025-05-24T09:00", endsAt: "2025-05-24T15:00" },
    ])).toEqual({ startHour: 8, endHour: 20, hours: [8, 10, 12, 14, 16, 18, 20] });

    expect(computeAgendaHourBounds([
      { startsAt: "2025-05-24T06:30", endsAt: "2025-05-24T07:30" },
      { startsAt: "2025-05-24T21:00", endsAt: "2025-05-24T22:30" },
    ])).toEqual({ startHour: 6, endHour: 24, hours: [6, 8, 10, 12, 14, 16, 18, 20, 22, 24] });
  });

  it("auto-fills today when only time is changed and auto-fills default time when only date is changed", () => {
    const now = new Date(2025, 4, 24, 14, 32, 0);
    expect(mergeDateAndTime("", "19:45", now)).toEqual({
      value: "2025-05-24T19:45",
      date: "2025-05-24",
      time: "19:45",
    });
    expect(mergeDateAndTime("2025-05-26", "", now)).toEqual({
      value: "2025-05-26T18:00",
      date: "2025-05-26",
      time: "18:00",
    });
    const lateNow = new Date(2025, 4, 24, 23, 15, 0);
    expect(mergeDateAndTime("2025-05-24", "", lateNow)).toEqual({
      value: "2025-05-24T23:59",
      date: "2025-05-24",
      time: "23:59",
    });
    expect(mergeDateAndTime("", "", now)).toEqual({ value: "", date: "", time: "" });
    expect(splitDateTimeLocal("2025-05-24 19:45:00")).toEqual({ date: "2025-05-24", time: "19:45" });
  });
});
