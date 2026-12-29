import { useEffect } from 'react';

interface ConfirmDialogProps {
  title: string;
  detail: string;
  preview?: string;
  verb?: string;
  destructive?: boolean;
  onConfirm?: () => void;
  onClose: () => void;
}

export function ConfirmDialog({
  title,
  detail,
  preview,
  verb,
  destructive = true,
  onConfirm,
  onClose,
}: ConfirmDialogProps) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <div className="modal-backdrop" onMouseDown={onClose}>
      <div
        className="confirm-dialog"
        role="dialog"
        aria-modal="true"
        onMouseDown={(e) => e.stopPropagation()}
      >
        <h2 className="confirm-title">{title}</h2>
        <p className="confirm-detail">{detail}</p>
        {preview !== undefined && <pre className="confirm-detail mono">{preview}</pre>}
        <div className="confirm-actions">
          {onConfirm && verb ? (
            <>
              <button type="button" className="confirm-cancel" onClick={onClose}>
                Cancel
              </button>
              <button
                type="button"
                className={destructive ? 'confirm-destructive' : 'confirm-primary'}
                onClick={() => {
                  onClose();
                  onConfirm();
                }}
              >
                {verb}
              </button>
            </>
          ) : (
            <button type="button" className="confirm-primary" onClick={onClose}>
              OK
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
