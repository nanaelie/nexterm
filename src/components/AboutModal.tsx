import { useEffect } from 'react';
import { X } from 'lucide-react';

interface AboutModalProps {
  onClose: () => void;
}

export function AboutModal({ onClose }: AboutModalProps) {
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
        className="dialog-window about-window"
        role="dialog"
        aria-modal="true"
        onMouseDown={(e) => e.stopPropagation()}
      >
        <div className="dialog-header">
          <div />
          <div className="header-title">About</div>
          <button
            type="button"
            className="flat window-close"
            title="Close"
            onClick={onClose}
          >
            <X size={15} />
          </button>
        </div>
        <div className="about-body">
          <img src="/nexterm.svg" alt="Nexterm logo" width={88} height={88} />
          <div className="brand" style={{ marginTop: 8, fontSize: 16 }}>
            Nexterm
          </div>
          <div className="hint">Version 0.1.0</div>
          <div style={{ marginTop: 6, lineHeight: 1.5, fontSize: 12.5 }}>
            A terminal for developers and security work.
            <br />
            Originally built with Rust, GTK4 and VTE; ported to the web with React and xterm.js.
          </div>
          <a
            href="https://github.com/nanaelie/nexterm"
            target="_blank"
            rel="noreferrer"
            style={{ fontSize: 12.5 }}
          >
            Source code
          </a>
          <div className="hint" style={{ marginTop: 10 }}>
            Created by Nana Elie and the Nexterm contributors.
            <br />
            Report any issue or suggestion to{' '}
            <a
              href="https://github.com/nanaelie/nexterm/issues"
              target="_blank"
              rel="noreferrer"
            >
              github.com/nanaelie/nexterm/issues
            </a>
          </div>
        </div>
      </div>
    </div>
  );
}
