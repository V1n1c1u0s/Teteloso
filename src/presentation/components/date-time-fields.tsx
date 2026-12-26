"use client";

import { CalendarDays, Clock3, X } from "lucide-react";
import { mergeDateAndTime, splitDateTimeLocal } from "@/domain/date-time";

interface DateTimeFieldsProps {
  idPrefix: string;
  label: string;
  value: string;
  required?: boolean;
  optionalHint?: boolean;
  allowClear?: boolean;
  onChange: (nextValue: string) => void;
}

/**
 * Separate Date + Time inputs that avoid WebKit/WKWebView's `<input type="datetime-local">`
 * bug where changing only the time without manually re-selecting the date leaves the input
 * in a `badInput` invalid state with an empty value.
 */
export function DateTimeFields({
  idPrefix,
  label,
  value,
  required = false,
  optionalHint = false,
  allowClear = false,
  onChange,
}: DateTimeFieldsProps) {
  const { date, time } = splitDateTimeLocal(value);

  const handleDateChange = (nextDate: string) => {
    if (!nextDate) {
      onChange("");
      return;
    }
    const merged = mergeDateAndTime(nextDate, time);
    onChange(merged.value);
  };

  const handleTimeChange = (nextTime: string) => {
    if (!nextTime && !date) {
      onChange("");
      return;
    }
    const merged = mergeDateAndTime(date, nextTime);
    onChange(merged.value);
  };

  return (
    <div className="field-block">
      <div className="field-label-row">
        <label htmlFor={`${idPrefix}-date`}>{label}</label>
        {optionalHint && <small aria-hidden="true">(opcional)</small>}
        {allowClear && value && (
          <button
            className="field-clear-btn"
            aria-label={`Limpar ${label.toLocaleLowerCase("pt-BR")}`}
            onClick={() => onChange("")}
            type="button"
          >
            <X size={12} /> Limpar
          </button>
        )}
      </div>
      <div className="datetime-split">
        <div className="input-with-icon">
          <CalendarDays size={14} />
          <input
            id={`${idPrefix}-date`}
            aria-label={`Data de ${label.toLocaleLowerCase("pt-BR")}`}
            type="date"
            required={required}
            value={date}
            onChange={(event) => handleDateChange(event.target.value)}
          />
        </div>
        <div className="input-with-icon">
          <Clock3 size={14} />
          <input
            id={`${idPrefix}-time`}
            aria-label={`Horário de ${label.toLocaleLowerCase("pt-BR")}`}
            type="time"
            required={required}
            value={time}
            onChange={(event) => handleTimeChange(event.target.value)}
          />
        </div>
      </div>
    </div>
  );
}
