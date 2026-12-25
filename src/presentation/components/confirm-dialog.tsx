"use client";

import { useEffect } from "react";
import { AlertTriangle, Trash2, X } from "lucide-react";

interface ConfirmDialogProps {
  title: string;
  description: string;
  confirmLabel?: string;
  busy?: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}

export function ConfirmDialog({
  title,
  description,
  confirmLabel = "Excluir",
  busy = false,
  onCancel,
  onConfirm,
}: ConfirmDialogProps) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !busy) onCancel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [busy, onCancel]);

  return (
    <div
      className="task-dialog-overlay"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !busy) onCancel();
      }}
    >
      <section className="confirm-dialog panel" role="alertdialog" aria-modal="true" aria-labelledby="confirm-dialog-title" aria-describedby="confirm-dialog-desc">
        <div className="confirm-dialog-header">
          <span className="confirm-dialog-icon" aria-hidden="true"><AlertTriangle size={20} /></span>
          <div className="confirm-dialog-copy">
            <h2 id="confirm-dialog-title">{title}</h2>
            <p id="confirm-dialog-desc">{description}</p>
          </div>
          <button className="confirm-dialog-close" aria-label="Cancelar" disabled={busy} onClick={onCancel} type="button">
            <X size={17} />
          </button>
        </div>
        <div className="task-dialog-actions">
          <button className="secondary-action" disabled={busy} onClick={onCancel} type="button">Cancelar</button>
          <button className="danger-action confirm-danger-solid" disabled={busy} onClick={onConfirm} type="button">
            <Trash2 size={14} /> {busy ? "Excluindo…" : confirmLabel}
          </button>
        </div>
      </section>
    </div>
  );
}
